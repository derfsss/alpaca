#include "install.h"
#include "journal.h"
#include "record.h"
#include "sha256.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char TESTED[] = "A test made this step fail.";
static const char LONG_NAME[] = "A file name is too long.";
enum { SKIP, WRITE };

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
    if (*f->comment && !IDOS->SetComment(path, f->comment)) printf("Warning: this disk did not keep the comment of %s\n", path);
    if (!IDOS->SetDate(path, &ds)) printf("Warning: this disk did not keep the date of %s\n", path);
    int kept = IDOS->SetProtection(path, f->protection) != 0;
    look(path, &bits);
    if (!kept || (bits & 0xff) != f->protection) printf("Warning: this disk did not keep the protection bits of %s\n", path);
    IDOS->SetIoErr(0);
    return NULL;
}

/* Walks through the package's data, unpacking only the blocks that are needed. */
typedef struct { Package *p; uint8_t *in, *out; uint32_t block; uint64_t begin; int ready; } Stream;
static const char *stream_get(Stream *s, uint64_t at, const uint8_t **data, uint32_t *n)
{
    while (at >= s->begin + s->p->blocks[s->block].size) { s->begin += s->p->blocks[s->block++].size; s->ready = 0; }
    if (!s->ready) {
        const char *err = package_block(s->p, s->block, s->in, s->out);
        if (err) return err;
        s->ready = 1;
    }
    uint32_t skip = (uint32_t)(at - s->begin);
    *data = s->out + skip;
    *n = s->p->blocks[s->block].size - skip;
    return NULL;
}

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

/* Does the work once the plan is complete. todo[i] says which files of the package to write. */
static const char *carry_out(Package *p, Journal *j, const char *drawer, const uint8_t *todo, Text *record, const char *record_file,
                             const uint8_t *runtime, int quiet)
{
    char path[PATHLEN];
    Stream s = {p, NULL, NULL, 0, 0, 0};
    uint64_t at = 0;
    const char *err = NULL;
    for (uint32_t i = 0; !err && i < j->n; i++) err = journal_apply(&j->list[i]);
    if (!err && p) {
        s.in = malloc(p->largest_packed + 1);
        s.out = malloc(p->largest_size + 1);
        if (!s.in || !s.out) err = NO_MEMORY;
        for (uint32_t i = 0; !err && i < p->nfiles; at += p->files[i++].size) {
            if (todo[i] == SKIP) continue;
            join(path, drawer, p->files[i].name);
            err = write_file(&s, &p->files[i], at, path);
            if (!err && !quiet) printf("%s\n", p->files[i].name);
        }
        free(s.in); free(s.out);
        if (!err && runtime) err = write_shared(runtime, (uint32_t)p->start);
    }
    if (!err && record) err = sealed_write(record_file, record);
    if (!err && step("record written")) err = TESTED;
    if (!err && stopped()) err = STOPPED;
    return err;
}

/* Runs the plan, and undoes it if anything goes wrong. */
static const char *run(Package *p, Journal *j, const char *drawer, const uint8_t *todo, Text *record, const char *record_file,
                       const uint8_t *runtime, int quiet)
{
    static char why[PATHLEN + 300];
    const char *err = journal_begin(j);
    if (!err) err = carry_out(p, j, drawer, todo, record, record_file, runtime, quiet);
    if (!err) err = journal_commit(j);
    if (err) {
        strlcpy(why, err, sizeof why);
        err = journal_undo(j);
        if (err) {
            printf("%s\n", why);
            snprintf(why, sizeof why, "Undoing it did not work completely: %.1500s\nStart any Alpaca installer to try again.", err);
        } else if (!quiet) puts("Everything was put back as it was.");
        err = why;
    }
    return err;
}

static void show(const Journal *j)
{
    for (uint32_t i = 0; i < j->n; i++) {
        const Change *c = &j->list[i];
        if (!strncmp(c->path, HOME, sizeof HOME - 1) && strchr("/", c->path[sizeof HOME - 1])) continue;
        printf("%s %s\n", c->kind == MAKE_DRAWER ? "make drawer    " : c->kind == MAKE_FILE ? "new            " :
               c->kind == MOVE_AWAY ? "replace/remove " : "drop if empty  ", c->path);
    }
}

const char *install(Package *p, const Options *o)
{
    static char drawer[PATHLEN], path[PATHLEN], record_file[256];
    Record old;
    Journal j = {0};
    Text record = {0};
    uint8_t sha[32], *runtime = NULL, *todo = calloc(p->nfiles + 1, 1);
    uint64_t need = 64 << 10;
    char h[65];
    const char *err = todo ? NULL : NO_MEMORY;
    int had = record_read(p->id, &old), n;
    record_path(p->id, record_file, sizeof record_file);
    if (!err && had < 0) err = fail("The record of the installed version is damaged", record_file);
    if (!err && !o->to && had < 1) err = "Say where to install, for example: TO Work:MyDrawer";
    if (!err && o->to && !full_path(o->to, drawer, sizeof drawer)) err = fail("This drawer can't be used", o->to);
    for (const char *c = drawer; !err && *c; c++)                /* plans and records are lines of text */
        if ((unsigned char)*c < 32) err = "The name of this drawer has a character that can't be used.";
    if (!err && had == 1) {
        if (o->to && !same_name(drawer, old.drawer)) err = fail("It is already installed somewhere else. Uninstall that first", old.drawer);
        strlcpy(drawer, old.drawer, sizeof drawer);
        if (!err && version_compare(old.version, p->version) > 0 && !o->older)
            err = fail("A newer version is installed. Add OLDER to replace it", old.version);
    }
    if (!err) {
        record_start(&record, p->name, p->version, drawer);
        for (uint32_t i = 0; i < old.ndrawers; i++) text_add(&record, "made %s\n", old.drawers[i]);
    }
    for (uint32_t i = 0; !err && i < p->nfiles; i++) {
        const File *f = &p->files[i];
        if (stopped()) { err = STOPPED; break; }
        if (!join(path, drawer, f->name)) { err = LONG_NAME; break; }
        const Had *was = had == 1 ? record_find(&old, f->name) : NULL;
        IDOS->SetIoErr(0);
        hex(f->sha, h);
        if ((n = look(path, NULL)) == NOTHING) {
            plan_drawers(&j, path);
            journal_add(&j, MAKE_FILE, path);
            todo[i] = WRITE;
        } else if (n == IS_DRAWER) { IDOS->SetIoErr(0); err = fail("There is a drawer with the name of a file", path); break; }
        else if (!hash_file(path, sha)) { err = fail("Could not read", path); break; }
        else if (!memcmp(sha, f->sha, 32)) { if (!was) continue; }           /* the same file; not ours if it was there first */
        else if (!was) { IDOS->SetIoErr(0); err = fail("This file exists and doesn't belong to an earlier version, so nothing was changed", path); break; }
        else if (!memcmp(sha, was->sha, 32)) { journal_add(&j, MOVE_AWAY, path); todo[i] = WRITE; }
        else { hex(was->sha, h); printf("You changed this file, so it is kept: %s\n", path); }
        if (todo[i]) need += f->size + 2048;
        text_add(&record, "file %s %s\n", h, f->name);
    }
    for (uint32_t i = 0; !err && had == 1 && i < old.nfiles; i++) {          /* files the new version no longer has */
        uint32_t k = 0;
        while (k < p->nfiles && !same_name(p->files[k].name, old.files[i].name)) k++;
        if (k < p->nfiles || !join(path, drawer, old.files[i].name) || look(path, NULL) != IS_FILE) continue;
        if (hash_file(path, sha) && !memcmp(sha, old.files[i].sha, 32)) journal_add(&j, MOVE_AWAY, path);
        else printf("You changed this file, so it is kept: %s\n", path);
    }
    for (uint32_t i = had == 1 ? old.ndrawers : 0; !err && i-- > 0;)         /* those the new version leaves empty */
        journal_add(&j, DROP_DRAWER, old.drawers[i]);
    if (!err) {
        for (uint32_t i = 0; i < j.n; i++)
            if (j.list[i].kind == MAKE_DRAWER) text_add(&record, "made %s\n", j.list[i].path);
        plan_drawers(&j, SHARED);
        plan_drawers(&j, record_file);
        err = plan_shared(p, &j, &runtime);
        journal_add(&j, look(record_file, NULL) ? MOVE_AWAY : MAKE_FILE, record_file);
    }
    if (!err && (j.bad || record.bad)) err = NO_MEMORY;
    if (!err) err = check_space(drawer, need);
    if (!err && o->dry) show(&j);
    else if (!err) err = run(p, &j, drawer, todo, &record, record_file, runtime, o->quiet);
    journal_free(&j); record_free(&old); text_free(&record); free(todo); free(runtime);
    return err;
}

const char *uninstall(const char *id, const Options *o)
{
    static char path[PATHLEN], record_file[256];
    Record r;
    Journal j = {0};
    uint8_t sha[32];
    const char *err = NULL;
    int had = record_read(id, &r);
    record_path(id, record_file, sizeof record_file);
    IDOS->SetIoErr(0);
    if (!had) return fail("Alpaca has not installed this", id);
    if (had < 0) return fail("Its record is damaged", record_file);
    if (!o->quiet) printf("Uninstalling %s %s\n", r.name, r.version);
    for (uint32_t i = 0; !err && i < r.nfiles; i++) {
        if (stopped()) err = STOPPED;
        else if (!join(path, r.drawer, r.files[i].name)) err = LONG_NAME;
        else if (look(path, NULL) != IS_FILE) continue;
        else if (hash_file(path, sha) && !memcmp(sha, r.files[i].sha, 32)) journal_add(&j, MOVE_AWAY, path);
        else printf("You changed this file, so it is kept: %s\n", path);
    }
    if (!err) {
        journal_add(&j, MOVE_AWAY, record_file);
        if (record_count() == 1 && look(SHARED, NULL)) journal_add(&j, MOVE_AWAY, SHARED);
        for (uint32_t i = r.ndrawers; i-- > 0;) journal_add(&j, DROP_DRAWER, r.drawers[i]);
        if (j.bad) err = NO_MEMORY;
    }
    if (!err && o->dry) show(&j);
    else if (!err) err = run(NULL, &j, NULL, NULL, NULL, NULL, NULL, o->quiet);
    journal_free(&j); record_free(&r);
    return err;
}
