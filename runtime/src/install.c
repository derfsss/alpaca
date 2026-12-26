#include "install.h"
#include "sha256.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char TESTED[] = "A test made this step fail.";
static const char LONG_NAME[] = "A file name is too long.";
const char IS_OLDER[] = "A newer version is installed. Add OLDER to replace it.";

static int join(char *out, const char *drawer, const char *name)
{
    return strlcpy(out, drawer, PATHLEN) < PATHLEN && IDOS->AddPart(out, name, PATHLEN);
}

/* Plans every drawer on the way to this file that doesn't exist yet. */
static void plan_drawers(Journal *j, const char *path)
{
    char part[PATHLEN];
    for (const char *s = strchr(path, ':'); s && (s = strchr(s + 1, '/'));) {
        size_t n = (size_t)(s - path);
        memcpy(part, path, n); part[n] = 0;
        int known = 0;
        for (uint32_t i = j->n; i-- > 0 && !known;) known = j->list[i].kind == MAKE_DRAWER && same_name(j->list[i].path, part);
        if (!known && !look(part, NULL)) journal_add(j, MAKE_DRAWER, part);
    }
}

/* Reads the file again and compares it, then sets its details. The bits come last, because they may forbid the rest. */
static const char *complete(const char *path, const File *f)
{
    uint8_t got[32];
    struct DateStamp ds;
    uint32_t bits = 0;
    if (!hash_file(path, got) || memcmp(got, f->sha, 32)) return fail("This file was not written correctly", path);
    IDOS->SecondsToDateStamp(f->date, &ds);
    if (*f->comment && !IDOS->SetComment(path, f->comment)) tell("Warning: this disk did not keep the comment of %s", path);
    if (!IDOS->SetDate(path, &ds)) tell("Warning: this disk did not keep the date of %s", path);
    int kept = IDOS->SetProtection(path, f->protection) != 0;
    look(path, &bits);
    if (!kept || (bits & 0xff) != f->protection) tell("Warning: this disk did not keep the protection bits of %s", path);
    IDOS->SetIoErr(0);
    return NULL;
}

static uint64_t written, to_write;                               /* bytes, for the progress bar */

static const char *write_file(Stream *s, const File *f, uint64_t at, const char *path)
{
    const char *err = NULL;
    BPTR fh = IDOS->Open(path, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", path);
    for (uint64_t left = f->size; left && !err;) {
        const uint8_t *data;
        uint32_t n;
        if (stopped()) { err = STOPPED; break; }
        if ((err = stream_get(s, at, &data, &n))) break;
        if (n > left) n = (uint32_t)left;
        if (IDOS->Write(fh, data, (int32)n) != (int32)n) err = fail("Could not write", path);
        at += n; left -= n;
        written += n;
        progress(f->name, written, to_write);
    }
    if (!IDOS->Close(fh) && !err) err = fail("Could not write", path);
    if (!err && step("file written")) err = TESTED;
    if (!err) err = complete(path, f);
    if (!err && step("file complete")) err = TESTED;
    return err;
}

/* The version in "$VER: Alpaca runtime 1.1 (...)", or "0.0". */
static void runtime_version(const uint8_t *b, size_t n, char out[16])
{
    static const char mark[] = "$VER: Alpaca" " runtime ";
    strlcpy(out, "0.0", 16);
    for (size_t i = 0; i + sizeof mark + 16 < n; i++)
        if (b[i] == '$' && !memcmp(b + i, mark, sizeof mark - 1) && isdigit(b[i + sizeof mark - 1])) { /* not mark itself */
            strlcpy(out, (const char *)b + i + sizeof mark - 1, 16);
            out[strcspn(out, " ")] = 0;
            return;
        }
}

static uint8_t *load(BPTR fh, uint32_t n)
{
    uint8_t *b = malloc(n);
    if (b && IDOS->ChangeFilePosition(fh, 0, OFFSET_BEGINNING) && IDOS->Read(fh, b, (int32)n) == (int32)n) return b;
    free(b);
    return NULL;
}

/* The shared copy that uninstalls. Planned if there is none, or an older one. */
static const char *plan_shared(Package *p, Journal *j, uint8_t **runtime)
{
    char ours[16], theirs[16] = "";
    if (!(*runtime = load(p->fh, (uint32_t)p->start))) return NO_MEMORY;
    runtime_version(*runtime, p->start, ours);
    int there = look(SHARED, NULL);
    if (there) {
        BPTR fh = IDOS->Open(SHARED, MODE_OLDFILE);
        int64 n = fh ? IDOS->GetFileSize(fh) : 0;
        uint8_t *b = n > 0 && n < (16 << 20) ? load(fh, (uint32_t)n) : NULL;
        if (b) runtime_version(b, (size_t)n, theirs);
        free(b);
        if (fh) IDOS->Close(fh);
    }
    if (there && version_compare(theirs, ours) >= 0) { free(*runtime); *runtime = NULL; return NULL; }
    journal_add(j, there ? MOVE_AWAY : MAKE_FILE, SHARED);
    return NULL;
}

static const char *write_shared(const uint8_t *b, uint32_t n)
{
    BPTR fh = IDOS->Open(SHARED, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", SHARED);
    int ok = IDOS->Write(fh, b, (int32)n) == (int32)n;
    ok = IDOS->Close(fh) && ok;
    if (!ok) return fail("Could not write", SHARED);
    IDOS->SetProtection(SHARED, 0);
    return step("shared runtime written") ? TESTED : NULL;
}

static const char *check_space(const char *drawer, uint64_t need)
{
    char v[256];
    struct InfoData *id = IDOS->AllocDosObject(DOS_INFODATA, NULL);
    strlcpy(v, drawer, sizeof v);
    v[strcspn(v, ":") + 1] = 0;
    const char *err = NULL;
    if (id && IDOS->GetDiskInfoTags(GDI_StringNameInput, v, GDI_InfoData, id, TAG_DONE)) {
        uint64_t free_ = (uint64_t)(uint32)(id->id_NumBlocks - id->id_NumBlocksUsed) * (uint32)id->id_BytesPerBlock;
        IDOS->SetIoErr(0);
        if (free_ && free_ < need) err = fail("There is not enough free space on", v); /* RAM: always says 0 */
    }
    if (id) IDOS->FreeDosObject(DOS_INFODATA, id);
    return err;
}

/* Does the work once the plan is on the disk. */
static const char *carry_out(Job *o)
{
    char path[PATHLEN];
    Package *p = o->p;
    const char *err = NULL;
    for (uint32_t i = 0; !err && i < o->j.n; i++) err = journal_apply(&o->j.list[i]);
    if (!err && p) {
        Stream s;
        uint64_t at = p->files_at;
        written = 0;
        to_write = o->bytes;
        err = stream_open(&s, p);
        for (uint32_t i = 0; !err && i < p->nfiles; at += p->files[i++].size) {
            if (!o->todo[i]) continue;
            join(path, o->drawer, p->files[i].name);
            progress(p->files[i].name, written, to_write);
            err = write_file(&s, &p->files[i], at, path);
        }
        stream_close(&s);
        if (!err && o->runtime) err = write_shared(o->runtime, (uint32_t)p->start);
        if (!err) err = sealed_write(o->record_file, &o->record);
    }
    if (!err && step("record written")) err = TESTED;
    if (!err && stopped()) err = STOPPED;
    return err;
}

const char *job_run(Job *o)
{
    static char why[PATHLEN + 400];
    const char *err = journal_begin(&o->j);
    if (!err) err = carry_out(o);
    if (!err) err = journal_commit(&o->j);
    if (!err) return NULL;
    strlcpy(why, err, sizeof why);
    err = journal_undo(&o->j);
    if (err) {
        tell("%s", why);
        snprintf(why, sizeof why, "Undoing it did not work completely: %.1500s\nStart any Alpaca installer to try again.", err);
    } else say("Everything was put back as it was.");
    return why;
}

void job_show(const Job *o)
{
    for (uint32_t i = 0; i < o->j.n; i++) {
        const Change *c = &o->j.list[i];
        if (!strncmp(c->path, HOME, sizeof HOME - 1) && strchr("/", c->path[sizeof HOME - 1])) continue;
        tell("%s %s", c->kind == MAKE_DRAWER ? "make drawer    " : c->kind == MAKE_FILE ? "new            " :
             c->kind == MOVE_AWAY ? "replace/remove " : "drop if empty  ", c->path);
    }
}

void job_free(Job *o)
{
    journal_free(&o->j); record_free(&o->old); text_free(&o->record); free(o->todo); free(o->runtime);
    memset(o, 0, sizeof *o);
}

void default_selection(const Package *p, const Record *old, uint8_t *selected)
{
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        const Component *c = &p->components[i];
        int before = old ? record_part(old, c->id) : -1;
        selected[i] = c->required || (before < 0 ? c->selected : before);
    }
}

static void kept(const char *path) { tell("You changed this file, so it is kept: %s", path); }

const char *job_install(Job *o, Package *p, const char *to, const uint8_t *selected, int older)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    char h[65];
    const char *err;
    int n;
    memset(o, 0, sizeof *o);
    o->p = p;
    if (!(o->todo = calloc(p->nfiles + 1, 1))) return NO_MEMORY;
    record_path(p->id, o->record_file, sizeof o->record_file);
    int had = record_read(p->id, &o->old);
    IDOS->SetIoErr(0);
    if (had < 0) return fail("The record of the installed version is damaged", o->record_file);
    if (!to && !had) return "Say where to install, for example: TO Work:MyDrawer";
    if (to && !full_path(to, o->drawer, sizeof o->drawer)) return fail("This drawer can't be used", to);
    for (const char *c = o->drawer; *c; c++)                     /* plans and records are lines of text */
        if ((unsigned char)*c < 32) return "The name of this drawer has a character that can't be used.";
    IDOS->SetIoErr(0);
    if (had) {
        if (to && !same_name(o->drawer, o->old.drawer))
            return fail("It is already installed somewhere else. Uninstall that first", o->old.drawer);
        strlcpy(o->drawer, o->old.drawer, sizeof o->drawer);
        if (version_compare(o->old.version, p->version) > 0 && !older) return IS_OLDER;
    }
    record_start(&o->record, p->name, p->version, o->drawer);
    for (uint32_t i = 0; i < p->ncomponents; i++) text_add(&o->record, "part %d %s\n", selected[i] != 0, p->components[i].id);

    for (uint32_t i = 0; i < p->nfiles; i++) {
        const File *f = &p->files[i];
        if (!selected[f->component]) continue;
        if (stopped()) return STOPPED;
        if (!join(path, o->drawer, f->name)) return LONG_NAME;
        const Had *was = had ? record_find(&o->old, f->name) : NULL;
        IDOS->SetIoErr(0);
        hex(f->sha, h);
        if ((n = look(path, NULL)) == NOTHING) {
            plan_drawers(&o->j, path);
            journal_add(&o->j, MAKE_FILE, path);
            o->todo[i] = 1; o->fresh++;
        } else if (n == IS_DRAWER) { IDOS->SetIoErr(0); return fail("There is a drawer with the name of a file", path); }
        else if (!hash_file(path, sha)) return fail("Could not read", path);
        else if (!memcmp(sha, f->sha, 32)) { if (!was) continue; }  /* the same file; not ours if it was there first */
        else if (!was) { IDOS->SetIoErr(0); return fail("This file exists and doesn't belong to an earlier version, so nothing was changed", path); }
        else if (!memcmp(sha, was->sha, 32)) { journal_add(&o->j, MOVE_AWAY, path); o->todo[i] = 1; o->replaced++; }
        else { hex(was->sha, h); kept(path); }
        if (o->todo[i]) o->bytes += f->size;
        text_add(&o->record, "file %s %s\n", h, f->name);
    }
    for (uint32_t i = 0; i < o->old.nfiles; i++) {               /* files that are no longer wanted */
        uint32_t k = 0;
        while (k < p->nfiles && !(selected[p->files[k].component] && same_name(p->files[k].name, o->old.files[i].name))) k++;
        if (k < p->nfiles || !join(path, o->drawer, o->old.files[i].name) || look(path, NULL) != IS_FILE) continue;
        if (hash_file(path, sha) && !memcmp(sha, o->old.files[i].sha, 32)) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
        else kept(path);
    }
    for (uint32_t i = o->old.ndrawers; i-- > 0;) journal_add(&o->j, DROP_DRAWER, o->old.drawers[i]); /* if they are empty now */
    for (uint32_t i = 0; i < o->old.ndrawers; i++) text_add(&o->record, "made %s\n", o->old.drawers[i]);
    for (uint32_t i = 0; i < o->j.n; i++)
        if (o->j.list[i].kind == MAKE_DRAWER) text_add(&o->record, "made %s\n", o->j.list[i].path);
    plan_drawers(&o->j, SHARED);
    plan_drawers(&o->j, o->record_file);
    if ((err = plan_shared(p, &o->j, &o->runtime))) return err;
    journal_add(&o->j, look(o->record_file, NULL) ? MOVE_AWAY : MAKE_FILE, o->record_file);
    if (o->j.bad || o->record.bad) return NO_MEMORY;
    IDOS->SetIoErr(0);
    return check_space(o->drawer, o->bytes + (o->fresh + o->replaced) * 2048ULL + (64 << 10));
}

const char *job_uninstall(Job *o, const char *id)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    memset(o, 0, sizeof *o);
    int had = record_read(id, &o->old);
    const Record *r = &o->old;
    record_path(id, o->record_file, sizeof o->record_file);
    IDOS->SetIoErr(0);
    if (!had) return fail("Alpaca has not installed this", id);
    if (had < 0) return fail("Its record is damaged", o->record_file);
    strlcpy(o->drawer, r->drawer, sizeof o->drawer);
    tell("Uninstalling %s %s", r->name, r->version);
    for (uint32_t i = 0; i < r->nfiles; i++) {
        if (stopped()) return STOPPED;
        if (!join(path, r->drawer, r->files[i].name)) return LONG_NAME;
        if (look(path, NULL) != IS_FILE) continue;
        if (hash_file(path, sha) && !memcmp(sha, r->files[i].sha, 32)) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
        else kept(path);
    }
    journal_add(&o->j, MOVE_AWAY, o->record_file);
    if (record_count() == 1 && look(SHARED, NULL)) journal_add(&o->j, MOVE_AWAY, SHARED);
    for (uint32_t i = r->ndrawers; i-- > 0;) journal_add(&o->j, DROP_DRAWER, r->drawers[i]);
    return o->j.bad ? NO_MEMORY : NULL;
}
