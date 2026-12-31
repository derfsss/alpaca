#include "journal.h"
#include "actions.h"
#include <proto/dos.h>
#include <proto/wb.h>
#include <proto/exec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FIRST "ALPACA-JOURNAL 1"
static const char TESTED[] = "A test made this step fail.";

static void put(Journal *j, Kind kind, uint32_t protection, const char *path, const char *backup)
{
    if (j->n == j->room) {
        uint32_t room = j->room ? j->room * 2 : 64;
        Change *l = realloc(j->list, room * sizeof *l);
        if (!l) { j->bad = 1; return; }
        j->list = l; j->room = room;
    }
    Change c = {kind, protection, strdup(path), backup ? strdup(backup) : NULL, 0};
    if (!c.path || (backup && !c.backup)) { free(c.path); free(c.backup); j->bad = 1; return; }
    j->list[j->n++] = c;
}

void journal_add(Journal *j, Kind kind, const char *path)
{
    char backup[PATHLEN];
    uint32_t protection = 0;
    if (kind != MOVE_AWAY && kind != EDIT_FILE) { put(j, kind, 0, path, NULL); return; }
    look(path, &protection);
    for (int tries = 0; tries < 10000; tries++) {                /* a short name of its own in the same drawer */
        strlcpy(backup, path, sizeof backup);
        *IDOS->PathPart(backup) = 0;
        char name[24];
        snprintf(name, sizeof name, "alpaca-old-%lu", (unsigned long)++j->names);
        if (!IDOS->AddPart(backup, name, sizeof backup)) break;
        if (!look(backup, NULL)) { put(j, kind, protection, path, backup); return; }
    }
    j->bad = 1;
}

void journal_keep(Journal *j, Kind kind, const char *path, const char *suffix)
{
    char backup[PATHLEN], end[40];
    uint32_t protection = 0;
    look(path, &protection);
    for (int n = 1; n < 1000; n++) {
        if (n == 1) strlcpy(end, suffix, sizeof end); else snprintf(end, sizeof end, "%s-%d", suffix, n);
        if (strlcpy(backup, path, sizeof backup) >= sizeof backup) break;
        char *name = IDOS->FilePart(backup);
        if (strlen(name) + strlen(end) > 107) name[107 - strlen(end)] = 0;       /* no file system has longer names */
        if (strlcat(backup, end, sizeof backup) >= sizeof backup) break;
        int taken = look(backup, NULL) != NOTHING;
        for (uint32_t i = 0; i < j->n && !taken; i++) taken = j->list[i].backup && same_name(j->list[i].backup, backup);
        if (!taken) { put(j, kind, protection, path, backup); return; }
    }
    j->bad = 1;
}
/* Only names of our own are deleted at the end. */
static int is_ours(const char *backup) { return !strncmp(IDOS->FilePart(backup), "alpaca-old-", 11); }

/* Every volume that the changes touch, once each. */
static int flush_volumes(const Journal *j)
{
    int ok = 1;
    for (uint32_t i = 0; i < j->n; i++) {
        const char *p = j->list[i].path;
        size_t k = strcspn(p, ":") + 1;
        uint32_t seen = 0;
        while (seen < i && strncmp(j->list[seen].path, p, k)) seen++;
        if (seen < i) continue;
        char v[256];
        if (k >= sizeof v) return 0;
        memcpy(v, p, k); v[k] = 0;
        ok = flush_volume(v) && ok;
    }
    return ok;
}

const char *journal_begin(Journal *j)
{
    Text t = {0};
    if (j->bad) return NO_MEMORY;
    if (!make_drawer(JOURNALS)) return fail("Could not make the drawer", JOURNALS);
    char done[64];
    int n = 0;
    do {
        n++;
        snprintf(j->file, sizeof j->file, JOURNALS "/%d.undo", n);
        snprintf(done, sizeof done, JOURNALS "/%d.done", n);
    } while (look(j->file, NULL) || look(done, NULL));
    text_add(&t, FIRST "\n");
    for (uint32_t i = 0; i < j->n; i++) {
        Change *c = &j->list[i];
        text_add(&t, "%c %08lx %s\t%s\n", c->kind, (unsigned long)c->protection, c->path, c->backup ? c->backup : "");
    }
    const char *err = sealed_write(j->file, &t);
    text_free(&t);
    if (!err && !flush_volume("SYS:")) err = fail("Could not save", j->file);
    if (err) { IDOS->Delete(j->file); j->file[0] = 0; return err; }
    return step("plan written") ? TESTED : NULL;
}

static void log_change(const char *what, const char *path, const char *to)
{
    char line[2 * PATHLEN + 40];
    snprintf(line, sizeof line, "%s %s%s%s", what, path, to ? " -> " : "", to ? to : "");
    log_line(line);
}

const char *journal_apply(Change *c)
{
    if (c->kind == MAKE_DRAWER) log_change("drawer", c->path, NULL);
    if (c->kind == MOVE_AWAY) log_change("rename", c->path, c->backup);
    if (c->kind == MAKE_DRAWER) {
        BPTR l = IDOS->CreateDir(c->path);
        if (!l) return fail("Could not make the drawer", c->path);
        IDOS->UnLock(l);
    } else if (c->kind == MOVE_AWAY) {
        if (c->protection & (EXDF_NO_DELETE | EXDF_NO_WRITE)) IDOS->SetProtection(c->path, 0);
        if (step("protection cleared")) return TESTED;
        if (!IDOS->Rename(c->path, c->backup)) return fail("Could not replace", c->path);
    }
    return step("change made") ? TESTED : NULL;
}

/* The file is missing only between the two renames. Nothing else happens there, because without S:Startup-Sequence an Amiga
   starts with a black screen. The new file has to be on the disk already. */
const char *journal_swap(const Change *c, const char *ready, uint32_t protection)
{
    log_change("replace", c->path, c->backup);
    if (c->protection & (EXDF_NO_DELETE | EXDF_NO_WRITE)) IDOS->SetProtection(c->path, 0);
    if (step("edit: protection cleared")) return TESTED;
    if (!IDOS->Rename(c->path, c->backup)) return fail("Could not replace", c->path);
    if (step("edit: old file moved")) return TESTED;
    if (!IDOS->Rename(ready, c->path)) {
        const char *err = fail("Could not replace", c->path);
        if (IDOS->Rename(c->backup, c->path)) IDOS->SetProtection(c->path, c->protection);      /* at once, and not only when undoing */
        return err;
    }
    IDOS->SetProtection(c->path, protection);
    return step("edit: new file in place") ? TESTED : NULL;
}

static int is_empty(const char *path)
{
    APTR dir = IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    if (!dir) return 0;
    int empty = !IDOS->ExamineDir(dir) && IDOS->IoErr() == ERROR_NO_MORE_ENTRIES;
    IDOS->ReleaseDirContext(dir);
    return empty;
}

/* An empty drawer can still be in use. After a power cut, S:User-Startup has made the assigns of an unfinished installation,
   and Workbench keeps a drawer in use while its window is open. If it isn't empty, somebody put something in it, and it stays. */
static void drop_drawer(const char *path)
{
    if (look(path, NULL) != IS_DRAWER || IDOS->Delete(path) || IDOS->IoErr() != ERROR_OBJECT_IN_USE || !is_empty(path)) return;
    release_assigns(path);
    if (IDOS->Delete(path) || !IWorkbench->CloseWorkbenchObject(path, TAG_DONE)) return;
    for (int i = 0; i < 10 && !IDOS->Delete(path); i++) IDOS->Delay(10);   /* it closes a moment later */
}

/* Everything here can be repeated, because a crash may also happen while undoing or finishing. */
static const char *undo_one(const Change *c)
{
    if (c->kind != DROP_DRAWER && c->kind != DROP_LINK) log_change(c->backup ? "put back" : "take away", c->path, NULL);
    switch (c->kind) {
    case MAKE_FILE:
        if (!delete_it(c->path)) return fail("Could not remove", c->path);
        break;
    case MAKE_DRAWER:
        drop_drawer(c->path);
        break;
    case MOVE_AWAY:
    case EDIT_FILE:
        if (look(c->backup, NULL)) {
            if (!delete_it(c->path)) return fail("Could not remove", c->path);
            if (step("undo: new file removed")) return TESTED;
            if (!IDOS->Rename(c->backup, c->path)) return fail("Could not put back", c->path);
        }
        if (look(c->path, NULL)) IDOS->SetProtection(c->path, c->protection);
        break;
    case DROP_DRAWER:
    case DROP_LINK:
        break;
    }
    return step("undo: one change") ? TESTED : NULL;
}

static const char *finish(Journal *j)
{
    const char *err = NULL;
    for (uint32_t i = 0; i < j->n; i++) {
        Change *c = &j->list[i];
        if ((c->kind == MOVE_AWAY || c->kind == EDIT_FILE) && is_ours(c->backup) && !delete_it(c->backup)) err = fail("Could not remove the old file", c->backup);
        if (step("finish: old file removed")) return TESTED;
    }
    for (uint32_t i = 0; i < j->n; i++)
        if (j->list[i].kind == DROP_DRAWER) drop_drawer(j->list[i].path);
        else if (j->list[i].kind == DROP_LINK) IDOS->Delete(j->list[i].path);
    if (err) return err;                                         /* the next start tries again */
    if (!flush_volumes(j)) return fail("Could not save the changes", "");
    if (step("finish: before the plan is removed")) return TESTED;
    if (!IDOS->Delete(j->file)) return fail("Could not remove", j->file);
    j->file[0] = 0;
    return NULL;
}

const char *journal_commit(Journal *j)
{
    char done[64];
    if (!flush_volumes(j)) return fail("Could not save the changes", "");
    if (step("before the decision")) return TESTED;
    strlcpy(done, j->file, sizeof done);
    strlcpy(strrchr(done, '.'), ".done", 6);
    if (!IDOS->Rename(j->file, done)) return fail("Could not finish", j->file);
    strlcpy(j->file, done, sizeof j->file);
    flush_volume("SYS:");
    log_line("---- decided: from here on it isn't undone any more");
    if (step("after the decision")) return NULL;                 /* too late to undo: the next start finishes */
    finish(j);                                                   /* what fails here is tried again next time */
    return NULL;
}

const char *journal_undo(Journal *j)
{
    if (!j->file[0]) return NULL;                                /* nothing was changed */
    const char *err = NULL;
    for (uint32_t i = j->n; i-- > 0 && !err;) err = undo_one(&j->list[i]);
    if (!err && !flush_volumes(j)) err = fail("Could not save the changes", "");
    if (!err && step("undo: before the plan is removed")) err = TESTED;
    if (!err && !IDOS->Delete(j->file)) err = fail("Could not remove", j->file);
    if (!err) { j->file[0] = 0; flush_volume("SYS:"); }
    return err;
}

void journal_free(Journal *j)
{
    for (uint32_t i = 0; i < j->n; i++) { free(j->list[i].path); free(j->list[i].backup); }
    free(j->list);
    memset(j, 0, sizeof *j);
}

static const char *recover_one(const char *file)
{
    Journal j = {0};
    size_t k = strlen(file);
    int done = k > 5 && !strcmp(file + k - 5, ".done");
    if (!done && !(k > 5 && !strcmp(file + k - 5, ".undo"))) return NULL;
    snprintf(j.file, sizeof j.file, JOURNALS "/%s", file);
    int unfinished;
    char *s = sealed_read(j.file, FIRST, &unfinished);
    if (!s && unfinished != 1) return fail("Could not read the plan of an interrupted installation", j.file);
    if (!s) {                                                    /* it was never finished, so nothing was changed yet */
        IDOS->SetIoErr(0);
        return IDOS->Delete(j.file) ? NULL : fail("Could not remove", j.file);
    }
    for (char *line = s, *next; *line && !j.bad; line = next) {
        next = line + strcspn(line, "\n");
        if (*next) *next++ = 0;
        char *tab = strchr(line, '\t');
        if (strlen(line) < 12 || !tab) { j.bad = 1; break; }
        *tab = 0;
        put(&j, (Kind)line[0], strtoul(line + 2, NULL, 16), line + 11, tab[1] ? tab + 1 : NULL);
    }
    free(s);
    const char *err = j.bad ? NO_MEMORY : NULL;
    for (uint32_t i = 0; i < j.n && !err; i++) {                 /* a disk that isn't there must not look like an empty one */
        char v[256];
        if (!volume_of(j.list[i].path, v, sizeof v)) { err = "The plan of an interrupted installation can't be used."; break; }
        if (i && !strncmp(v, j.list[i - 1].path, strlen(v))) continue;
        if (!look(v, NULL)) err = fail("An unfinished installation can't be undone, because this disk is missing.\nInsert it, or add FORGET to give up undoing it. Missing", v);
    }
    if (!err) {
        if (!done) say("An earlier installation was interrupted, so it was undone first.");
        err = done ? finish(&j) : journal_undo(&j);
    }
    journal_free(&j);
    return err;
}

const char *journal_recover(int forget)
{
    const char *err = NULL;
    char name[32];
    if (!look(JOURNALS, NULL)) return NULL;
    do {                                                         /* one at a time, since the drawer changes */
        name[0] = 0;
        APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, JOURNALS, TAG_DONE);
        struct ExamineData *x = d ? IDOS->ExamineDir(d) : NULL;
        if (x) strlcpy(name, x->Name, sizeof name);
        if (d) IDOS->ReleaseDirContext(d);
        if (name[0]) {
            char p[64];
            err = recover_one(name);
            snprintf(p, sizeof p, JOURNALS "/%s", name);
            if (err && forget) {
                tell("%s\nGiven up. Files named alpaca-old-... may be left over.", err);
                err = IDOS->Delete(p) ? NULL : fail("Could not remove", p);
            }
            if (!err && look(p, NULL)) err = fail("This file doesn't belong here", p);
        }
    } while (name[0] && !err);
    return err;
}
