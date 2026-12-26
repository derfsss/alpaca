#include "install.h"
#include "form.h"
#include "language.h"
#include "script.h"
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

/* The drawer's own icon lies beside it. A whole disk has none. */
static const char OWN_ICON[] = "{drawer}.info";
static int is_icon(const char *name)                             /* Workbench writes in icons too, when the user moves them */
{
    size_t n = strlen(name);
    return n > 5 && same_name(name + n - 5, ".info");
}

static int join(char *out, const char *drawer, const char *name)
{
    if (!strcmp(name, OWN_ICON)) return strlcpy(out, drawer, PATHLEN) < PATHLEN && strlcat(out, ".info", PATHLEN) < PATHLEN;
    return strlcpy(out, drawer, PATHLEN) < PATHLEN && IDOS->AddPart(out, name, PATHLEN);
}

/* Where a file goes: in the drawer, or its real place if it has a colon, since LIBS: can stand for several drawers. */
static int place(char *out, const char *drawer, const char *name)
{
    char full[PATHLEN];
    if (!join(out, drawer, name)) return 0;
    if (!strchr(name, ':')) return 1;
    if (!full_path(out, full, sizeof full)) return 0;
    IDOS->SetIoErr(0);
    return strlcpy(out, full, PATHLEN) < PATHLEN;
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

/* The shared copy that uninstalls. Planned if there is none, an older one, or a different one of the same version. */
static const char *plan_shared(Package *p, Journal *j, uint8_t **runtime)
{
    char ours[16], theirs[16] = "";
    if (!(*runtime = load(p->fh, (uint32_t)p->start))) return NO_MEMORY;
    runtime_version(*runtime, p->start, ours);
    int there = look(SHARED, NULL), same = 0;
    if (there) {
        BPTR fh = IDOS->Open(SHARED, MODE_OLDFILE);
        int64 n = fh ? IDOS->GetFileSize(fh) : 0;
        uint8_t *b = n > 0 && n < (16 << 20) ? load(fh, (uint32_t)n) : NULL;
        if (b) { runtime_version(b, (size_t)n, theirs); same = n == (int64)p->start && !memcmp(b, *runtime, (size_t)n); }
        free(b);
        if (fh) IDOS->Close(fh);
    }
    if (there && (same || version_compare(theirs, ours) > 0)) { free(*runtime); *runtime = NULL; return NULL; }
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
    const char *err = NULL;
    if (id && volume_of(drawer, v, sizeof v) && IDOS->GetDiskInfoTags(GDI_StringNameInput, v, GDI_InfoData, id, TAG_DONE)) {
        uint64_t free_ = (uint64_t)(uint32)(id->id_NumBlocks - id->id_NumBlocksUsed) * (uint32)id->id_BytesPerBlock;
        IDOS->SetIoErr(0);
        if (free_ && free_ < need) err = fail("There is not enough free space on", v); /* RAM: always says 0 */
    }
    if (id) IDOS->FreeDosObject(DOS_INFODATA, id);
    return err;
}

/* Plans a new text for this file. It is written beside it first, so the old one is missing only for a moment. */
static void plan_text(Job *o, const char *path, Text *text)
{
    Edit *l = realloc(o->edits, (o->nedits + 1) * sizeof *l);
    char ready[PATHLEN], name[24];
    if (!l || text->bad) { if (l) o->edits = l; text_free(text); o->j.bad = 1; return; }
    o->edits = l;
    plan_drawers(&o->j, path);
    int n = 0;
    do {
        strlcpy(ready, path, sizeof ready);
        *IDOS->PathPart(ready) = 0;
        snprintf(name, sizeof name, "alpaca-new-%d", ++n + (int)o->nedits);
        IDOS->AddPart(ready, name, sizeof ready);
    } while (look(ready, NULL) && n < 10000);
    Edit *e = &l[o->nedits++];
    *e = (Edit){strdup(path), strdup(ready), *text, -1};
    memset(text, 0, sizeof *text);
    if (!e->path || !e->ready) { o->j.bad = 1; return; }
    if (look(path, NULL)) { journal_add(&o->j, MAKE_FILE, ready); e->swap = (int)o->j.n; journal_add(&o->j, EDIT_FILE, path); }
    else journal_add(&o->j, MAKE_FILE, path);
}

static const char *write_text(Job *o, const Edit *e)
{
    const char *to = e->swap < 0 ? e->path : e->ready;
    BPTR fh = IDOS->Open(to, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", to);
    int ok = IDOS->Write(fh, e->text.s, (int32)e->text.len) == (int32)e->text.len;
    ok = IDOS->Close(fh) && ok;
    if (!ok) return fail("Could not write", to);
    if (step("text written")) return TESTED;
    return e->swap < 0 ? NULL : journal_swap(&o->j.list[e->swap], e->ready);
}

/* The block in S:User-Startup. lines NULL takes it out. */
static const char *plan_startup(Job *o, const char *name, const char *lines)
{
    static char path[PATHLEN];
    int problem;
    if (!full_path("S:User-Startup", path, sizeof path)) return fail("This file can't be used", "S:User-Startup");
    char *old = read_text(path, &problem);
    if (problem) { IDOS->SetIoErr(0); return fail("This file can't be read as a text", path); }
    Text t = {0};
    block_edit(&t, old ? old : "", name, lines);
    if (!t.bad && (old || lines) && strcmp(t.s, old ? old : "")) plan_text(o, path, &t);
    if (t.bad) o->j.bad = 1;
    text_free(&t);
    free(old);
    return NULL;
}

static int wanted(const Job *o, const Action *a) { return is_chosen(o->selected, a->component); }

/* The name in the record of a file that Alpaca writes itself, or NULL. */
static const char *written_name(const Action *a)
{
    static char name[80];
    if (a->kind == DO_FILE) return a->a;
    if (a->kind != DO_VARIABLE) return NULL;
    snprintf(name, sizeof name, "ENVARC:%s", a->a);
    return name;
}

static void kept(const char *path) { tell("You changed this file, so it is kept: %s", path); }

/* Assigns, startup lines, variables and small files. */
static const char *plan_actions(Job *o, int had)
{
    static char path[PATHLEN];
    Text lines = {0};
    const char *err = NULL;
    for (uint32_t i = 0; !err && i < o->p->nactions; i++) {
        const Action *a = &o->p->actions[i];
        if (!wanted(o, a)) continue;
        if (a->kind == DO_ASSIGN) {
            text_add(&lines, "Assign >NIL: %s: \"", a->a);
            fill_in(&lines, a, &o->fill);
            text_add(&lines, "\"\n");
            text_add(&o->record, "assign %s\n", a->a);
        } else if (a->kind == DO_STARTUP) {
            fill_in(&lines, a, &o->fill);
            text_add(&lines, "\n");
        } else if (written_name(a)) {
            Text v = {0};
            uint8_t sha[32], new_sha[32];
            const char *name = written_name(a);
            char h[65];
            Sha256 s;
            text_add(&v, "%s", "");
            fill_in(&v, a, &o->fill);
            if (v.bad) { err = NO_MEMORY; break; }
            sha256_init(&s); sha256_add(&s, v.s, v.len); sha256_end(&s, new_sha);
            hex(new_sha, h);
            const Had *was = had ? record_find(&o->old, name) : NULL;
            if (!place(path, o->drawer, name)) err = LONG_NAME;
            else if (!look(path, NULL)) plan_text(o, path, &v);
            else if (!hash_file(path, sha)) err = fail("Could not read", path);
            else if (!memcmp(sha, new_sha, 32)) { if (!was) { text_free(&v); continue; } }
            else if (was && !memcmp(sha, was->sha, 32)) plan_text(o, path, &v);
            else { kept(path); if (was) hex(was->sha, h); else { text_free(&v); continue; } }
            text_free(&v);
            text_add(&o->record, "written %s %s\n", h, name);
        }
    }
    if (!err && had && o->old.startup && !lines.len) err = plan_startup(o, o->old.startup, NULL);
    if (!err && lines.len) {
        text_add(&o->record, "startup %s\n", o->p->id);           /* names aren't unique, ids are */
        err = plan_startup(o, o->p->id, lines.s);
    }
    if (lines.bad) err = NO_MEMORY;
    text_free(&lines);
    return err;
}

/* A shared file is replaced only by a newer version. Returns 1 if ours has to be written. */
static int plan_shared_file(Job *o, const File *f, const char *path, const uint8_t sha[32])
{
    char theirs[16];
    for (uint32_t i = 0; i < o->old.nshared; i++) {              /* the one we installed, unchanged */
        uint8_t was[32];
        if (same_name(o->old.shared[i] + 65, f->name) && unhex(o->old.shared[i], was) && !memcmp(was, sha, 32) && !*f->version) return 1;
    }
    if (!file_version(path, theirs) || !*f->version) { tell("Another file is there already, so it stays: %s", path); return 0; }
    if (version_compare(theirs, f->version) >= 0) { tell("%s stays, because version %s is not older than %s.", path, theirs, f->version); return 0; }
    tell("%s %s is replaced by version %s. Restart the Amiga after the installation if it is in use.", path, theirs, f->version);
    return 1;
}

static int inside(const char *path, const char *drawer)
{
    size_t n = strlen(drawer);
    return n && !strncmp(path, drawer, n) && (!path[n] || path[n] == '/' || drawer[n - 1] == ':');
}

/* A variable in ENV:, which has to have the drawer of a name like "app/mode". value NULL deletes it, and its drawer if
   that is empty and isn't in ENVARC: either. */
static void set_variable(const char *name, const char *value)
{
    char d[80], saved[96];
    snprintf(d, sizeof d, "ENV:%s", name);
    *IDOS->PathPart(d) = 0;
    if (!value) {
        IDOS->DeleteVar(name, GVF_GLOBAL_ONLY);
        snprintf(saved, sizeof saved, "ENVARC:%s", d + 4);
        if (strchr(name, '/') && !look(saved, NULL)) IDOS->Delete(d);
        return;
    }
    if (strchr(name, '/') && !look(d, NULL)) { BPTR l = IDOS->CreateDirTree(d); if (l) IDOS->UnLock(l); }
    IDOS->SetVar(name, value, (LONG)strlen(value), GVF_GLOBAL_ONLY);
}

/* What isn't on a disk, once everything is certain. */
static void set_now(Job *o)
{
    for (uint32_t i = 0; i < o->old.nfiles; i++)                 /* variables that went away */
        if (!strncmp(o->old.files[i].name, "ENVARC:", 7) && !look(o->old.files[i].name, NULL)) set_variable(o->old.files[i].name + 7, NULL);
    for (uint32_t i = 0; o->p && i < o->p->nactions; i++) {
        const Action *a = &o->p->actions[i];
        if (!wanted(o, a) || a->kind > DO_RUN) continue;
        Text t = {0};
        text_add(&t, "%s", "");
        fill_in(&t, a, &o->fill);
        if (!t.bad && a->kind == DO_ASSIGN) assign_now(a->a, t.s);
        if (!t.bad && a->kind == DO_VARIABLE) {              /* what is saved, which may be the user's own value */
            char name[80];
            int problem;
            snprintf(name, sizeof name, "ENVARC:%s", a->a);
            char *v = read_text(name, &problem);
            if (v) set_variable(a->a, v);
            free(v);
        }
        if (!t.bad && a->kind == DO_RUN) {
            progress(t.s, 1, 1);
            BPTR in = IDOS->Open("NIL:", MODE_OLDFILE), out = IDOS->Open("NIL:", MODE_NEWFILE);
            int rc = IDOS->SystemTags(t.s, SYS_Input, in, SYS_Output, out, TAG_DONE);
            if (in) IDOS->Close(in);
            if (out) IDOS->Close(out);
            if (rc) tell("This command did not work (%d): %s", rc, t.s);
        }
        text_free(&t);
    }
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
            if (!place(path, o->drawer, p->files[i].name)) { err = LONG_NAME; break; }
            progress(p->files[i].name, written, to_write);
            log_line(path);
            err = write_file(&s, &p->files[i], at, path);
        }
        stream_close(&s);
        if (!err && o->runtime) err = write_shared(o->runtime, (uint32_t)p->start);
        for (uint32_t i = 0; !err && i < o->nedits; i++) err = write_text(o, &o->edits[i]);
        if (!err) err = sealed_write(o->record_file, &o->record);
    }
    for (uint32_t i = 0; !err && !p && i < o->nedits; i++) err = write_text(o, &o->edits[i]);
    if (!err && step("record written")) err = TESTED;
    if (!err && stopped()) err = STOPPED;
    return err;
}

const char *job_run(Job *o)
{
    static char why[PATHLEN + 400], points[16][256];
    o->started = 1;
    const char *err = journal_begin(&o->j);
    if (!err) err = carry_out(o);
    /* An assign keeps its drawer in use, so it has to go before the drawer can be deleted. */
    for (uint32_t i = 0; !err && i < o->old.nassigns && i < 16; i++) {
        assign_path(o->old.assigns[i], points[i], sizeof points[i]);
        if (!inside(points[i], o->drawer)) points[i][0] = 0;     /* somebody else's by now */
        else assign_now(o->old.assigns[i], NULL);
    }
    int unassigned = !err;
    if (!err) err = journal_commit(&o->j);
    if (!err) { set_now(o); return NULL; }
    for (uint32_t i = 0; unassigned && i < o->old.nassigns && i < 16; i++) if (points[i][0]) assign_now(o->old.assigns[i], points[i]);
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
             c->kind == EDIT_FILE ? "edit           " : c->kind == MOVE_AWAY ? "replace/remove " : "drop if empty  ", c->path);
    }
}

void job_free(Job *o)
{
    for (uint32_t i = 0; i < o->nedits; i++) { free(o->edits[i].path); free(o->edits[i].ready); text_free(&o->edits[i].text); }
    free(o->edits);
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

const char *job_install(Job *o, Package *p, const char *to, const uint8_t *selected, int how)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    char h[65];
    const char *err;
    int n;
    memset(o, 0, sizeof *o);
    o->p = p;
    o->selected = selected;
    o->fill = (Fill){o->drawer, form_value};
    if ((err = check_requirements(p))) return err;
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
        if (version_compare(o->old.version, p->version) > 0 && !(how & OLDER_TOO)) return IS_OLDER;
    }
    int same = had && !version_compare(o->old.version, p->version), mend = how & REPAIR_IT;
    if (mend && !same) return "Only the installer of the version that is installed can repair it.";
    package_drop_added(p);
    if ((err = script_call("plan", o->drawer))) return err;
    record_start(&o->record, p->name, p->version, o->drawer);
    for (uint32_t i = 0; i < p->ncomponents; i++) text_add(&o->record, "part %d %s\n", selected[i] != 0, p->components[i].id);
    form_record(&o->record);

    for (uint32_t i = 0; i < p->nfiles; i++) {
        const File *f = &p->files[i];
        if (!is_chosen(selected, f->component)) continue;
        if (stopped()) return STOPPED;
        if (!strcmp(f->name, OWN_ICON) && o->drawer[strlen(o->drawer) - 1] == ':') continue;
        if (!place(path, o->drawer, f->name)) return LONG_NAME;
        int shared = strchr(f->name, ':') != NULL, ours = 0;
        for (uint32_t k = 0; shared && k < o->old.nshared; k++) ours |= same_name(o->old.shared[k] + 65, f->name);
        const Had *was = had ? record_find(&o->old, f->name) : NULL;
        IDOS->SetIoErr(0);
        hex(f->sha, h);
        if ((n = look(path, NULL)) == NOTHING) {
            plan_drawers(&o->j, path);
            journal_add(&o->j, MAKE_FILE, path);
            o->todo[i] = 1; o->fresh++;
        } else if (n == IS_DRAWER) { IDOS->SetIoErr(0); return fail("There is a drawer with the name of a file", path); }
        else if (!hash_file(path, sha)) {                        /* a damaged disk, perhaps */
            o->unreadable = same && was && !shared;
            if (!mend || !o->unreadable) { o->changed += o->unreadable; return fail("Could not read", path); }
            journal_add(&o->j, MOVE_AWAY, path); o->todo[i] = 1; o->mended++;
            tell("Not as it was installed, so it is replaced: %s", path);
        }
        else if (!memcmp(sha, f->sha, 32)) { if (!was && !ours) continue; }  /* the same file; not ours if it was there first */
        else if (shared) {
            if (plan_shared_file(o, f, path, sha)) { journal_add(&o->j, MOVE_AWAY, path); o->todo[i] = 1; o->replaced++; }
            else if (!ours) continue;
        }
        else if (!was && is_icon(f->name)) continue;              /* it stays the user's */
        else if (!was) { IDOS->SetIoErr(0); return fail("This file exists and doesn't belong to an earlier version, so nothing was changed", path); }
        else if (!memcmp(sha, was->sha, 32)) { journal_add(&o->j, MOVE_AWAY, path); o->todo[i] = 1; o->replaced++; }
        else if (is_icon(f->name)) hex(was->sha, h);
        else if (mend) { journal_add(&o->j, MOVE_AWAY, path); o->todo[i] = 1; o->mended++; tell("Not as it was installed, so it is replaced: %s", path); }
        else { hex(was->sha, h); kept(path); o->changed += same; }
        if (o->todo[i]) o->bytes += f->size;
        text_add(&o->record, "%s %s %s\n", shared ? "shared" : "file", h, f->name);
    }
    if ((err = plan_actions(o, had))) return err;
    for (uint32_t i = 0; i < o->old.nfiles; i++) {               /* files that are no longer wanted */
        uint32_t k = 0;
        while (k < p->nfiles && !(is_chosen(selected, p->files[k].component) && same_name(p->files[k].name, o->old.files[i].name))) k++;
        uint32_t v = 0;                                          /* or Alpaca writes it itself? */
        while (v < p->nactions && !(written_name(&p->actions[v]) && wanted(o, &p->actions[v]) && same_name(written_name(&p->actions[v]), o->old.files[i].name))) v++;
        if (k < p->nfiles || v < p->nactions || !place(path, o->drawer, o->old.files[i].name) || look(path, NULL) != IS_FILE) continue;
        if (hash_file(path, sha) && (is_icon(path) || !memcmp(sha, o->old.files[i].sha, 32))) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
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
    return check_space(o->drawer, o->bytes + (o->fresh + o->replaced + o->mended) * 2048ULL + (64 << 10));
}

const char *verify(const char *id)
{
    static char path[PATHLEN];
    uint8_t sha[32], was[32];
    Record r;
    uint32_t bad = 0;
    int had = record_read(id, &r);
    const char *err = NULL;
    IDOS->SetIoErr(0);
    if (!had) return fail("Alpaca has not installed this", id);
    if (had < 0) { record_path(id, path, sizeof path); return fail("Its record is damaged", path); }
    for (uint32_t i = 0; !err && i < r.nfiles + r.nshared; i++) {
        int shared = i >= r.nfiles;
        const char *name = shared ? r.shared[i - r.nfiles] + 65 : r.files[i].name;
        progress("Checking the files", i, r.nfiles + r.nshared);
        if (stopped()) err = STOPPED;
        else if (!place(path, r.drawer, name)) err = LONG_NAME;
        else if (look(path, NULL) != IS_FILE) { tell("Missing: %s", path); bad++; }
        else if (is_icon(name)) continue;
        else if (!hash_file(path, sha)) { tell("Can't be read: %s", path); bad++; }
        else if (shared) { if (unhex(r.shared[i - r.nfiles], was) && memcmp(sha, was, 32)) tell("Another version, which is fine: %s", path); }
        else if (memcmp(sha, r.files[i].sha, 32) && r.files[i].written) tell("Changed, which is normal for settings: %s", path);
        else if (memcmp(sha, r.files[i].sha, 32)) { tell("Changed or damaged: %s", path); bad++; }
    }
    if (!err && bad) err = "Its installer can repair it: start it again, or use REPAIR in the Shell.";
    if (!err) tell("%s %s is complete, and as it was installed.", r.name, r.version);
    record_free(&r);
    IDOS->SetIoErr(0);
    return err;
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
        if (!place(path, r->drawer, r->files[i].name)) return LONG_NAME;
        if (look(path, NULL) != IS_FILE) continue;
        if (hash_file(path, sha) && (is_icon(path) || !memcmp(sha, r->files[i].sha, 32))) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
        else kept(path);
    }
    for (uint32_t i = 0; i < r->nshared; i++) tell("Stays, because other programs may use it: %s", r->shared[i] + 65);
    if (r->startup) {
        const char *err = plan_startup(o, r->startup, NULL);
        if (err) return err;
    }
    journal_add(&o->j, MOVE_AWAY, o->record_file);
    if (record_count() == 1 && look(SHARED, NULL)) journal_add(&o->j, MOVE_AWAY, SHARED);
    for (uint32_t i = r->ndrawers; i-- > 0;) journal_add(&o->j, DROP_DRAWER, r->drawers[i]);
    return o->j.bad ? NO_MEMORY : NULL;
}
