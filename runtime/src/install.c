#include "install.h"
#include "download.h"
#include "earlier.h"
#include "restart.h"
#include "entries.h"
#include "choices.h"
#include "names.h"
#include "form.h"
#include "fit.h"
#include "language.h"
#include "machine.h"
#include "script.h"
#include "sha256.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/utility.h>
#include <utility/date.h>
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

static const char TESTED[] = "A test made this step fail.";
static const char LONG_NAME[] = "A file name is too long.";
const char IS_OLDER[] = "A newer version is installed. Add OLDER to replace it.";
const char NO_PLACE[] = "Say where to install, for example: TO Work:MyDrawer";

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
int place(char *out, const char *drawer, const char *name)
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

void write_start(uint64_t bytes) { written = 0; to_write = bytes; }
const char *write_file(Stream *s, const File *f, uint64_t at, const char *path)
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
    static const char mark[] = "VER: Alpaca runtime ";        /* without its $, or AmigaOS would find this one */
    strlcpy(out, "0.0", 16);
    for (size_t i = 0; i + sizeof mark + 17 < n; i++)
        if (b[i] == '$' && !memcmp(b + i + 1, mark, sizeof mark - 1) && isdigit(b[i + sizeof mark])) {
            strlcpy(out, (const char *)b + i + sizeof mark, 16);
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
    for (size_t i = 0; i + VERSION_ROOM < p->start; i++) {       /* the shared copy belongs to no package */
        if ((*runtime)[i] != (uint8_t)package_version[0] || memcmp(*runtime + i, package_version, VERSION_ROOM)) continue;
        memset(*runtime + i, 0, VERSION_ROOM);
        memcpy(*runtime + i, NO_VERSION, sizeof NO_VERSION);
        break;
    }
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

const char *check_space(const char *drawer, uint64_t need)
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

static int script_says(const Package *p, int kind, const char *path)
{
    char full[PATHLEN];
    for (uint32_t i = 0; i < p->nactions; i++)
        if (p->actions[i].kind == kind && full_path(p->actions[i].a, full, sizeof full) && same_name(full, path)) return 1;
    return 0;
}
static int wants_backup(const Package *p, const char *path) { return p && (p->flags & BACKUPS) && !script_says(p, DO_NO_BACKUP, path); }

/* The user gets the old file as a backup, if the package wants that. Otherwise it is there only until the end. */
static struct ClockData today(void)
{
    struct DateStamp now;
    struct ClockData c = {0};
    IUtility->Amiga2Date(IDOS->DateStampToSeconds(IDOS->DateStamp(&now)), &c);
    return c;
}
/* A copy in the drawer that the user chose, in a new drawer there each time. The volume becomes a drawer too, so that equal names don't meet. */
static void put_in_drawer(Job *o, Kind kind, const char *path, const char *day)
{
    char to[PATHLEN], name[200];
    const char *colon = strchr(path, ':');
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, path, TAG_DONE);
    uint32_t from = o->j.n;
    journal_add(&o->j, kind, path);
    for (int n = 1; !*o->keep_in && n < 1000; n++) {
        if (n == 1) snprintf(name, sizeof name, "%.100s-%s", o->p->drawer, day); else snprintf(name, sizeof name, "%.100s-%s-%d", o->p->drawer, day, n);
        if (strlcpy(to, o->p->keep_in, sizeof to) >= sizeof to || !IDOS->AddPart(to, name, sizeof to)) break;
        if (!look(to, NULL)) strcpy(o->keep_in, to);
    }
    snprintf(name, sizeof name, "%.*s", (int)(colon - path), path);
    Copy *l = realloc(o->copies, (o->ncopies + 1) * sizeof *l);
    if (l) o->copies = l;
    if (!l || !x || !*o->keep_in || strlcpy(to, o->keep_in, sizeof to) >= sizeof to || !IDOS->AddPart(to, name, sizeof to) || !IDOS->AddPart(to, colon + 1, sizeof to)) o->j.bad = 1;
    else {
        plan_drawers(&o->j, to);
        l[o->ncopies++] = (Copy){from, o->j.n, (uint64_t)x->FileSize};
        o->settings_size += (uint64_t)x->FileSize;
        journal_add(&o->j, MAKE_FILE, to);
    }
    if (x) IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    IDOS->SetIoErr(0);
}
enum { OURS, THEIRS, KEEP_IT };                                  /* KEEP_IT: a copy stays even if the package doesn't ask for it */
static void put_away(Job *o, Kind kind, const char *path, int is_others)
{
    const int keep = o->p && (o->p->flags & ASK_BACKUPS) && look(path, NULL) == IS_FILE && !script_says(o->p, DO_BACKUP, path) ? o->p->keep : BESIDE;    /* a drawer always stays beside */
    if (!is_others || (is_others != KEEP_IT && !wants_backup(o->p, path)) || keep == NOT_KEPT) { journal_add(&o->j, kind, path); return; }
    struct ClockData c = today();
    char suffix[24];
    snprintf(suffix, sizeof suffix, ".bak-%04u%02u%02u", c.year, c.month, c.mday);
    if (keep == IN_DRAWER) { put_in_drawer(o, kind, path, suffix + 5); return; }
    journal_keep(&o->j, kind, path, suffix);
}

/* A name beside this file that nothing has yet. */
static void name_beside(const char *path, int first, char ready[PATHLEN])
{
    char name[24];
    int n = 0;
    do {
        strlcpy(ready, path, PATHLEN);
        *IDOS->PathPart(ready) = 0;
        snprintf(name, sizeof name, "alpaca-new-%d", ++n + first);
        IDOS->AddPart(ready, name, PATHLEN);
    } while (look(ready, NULL) && n < 10000);
}

/* Plans a new text for this file. It is written beside it first, so the old one is missing only for a moment. */
static void plan_text(Job *o, const char *path, Text *text, int is_others)
{
    Edit *l = realloc(o->edits, (o->nedits + 1) * sizeof *l);
    char ready[PATHLEN];
    if (!l || text->bad) { if (l) o->edits = l; text_free(text); o->j.bad = 1; return; }
    o->edits = l;
    plan_drawers(&o->j, path);
    name_beside(path, (int)o->nedits, ready);
    Edit *e = &l[o->nedits++];
    *e = (Edit){strdup(path), strdup(ready), *text, -1, 0};
    memset(text, 0, sizeof *text);
    if (!e->path || !e->ready) { o->j.bad = 1; return; }
    if (look(path, NULL)) { journal_add(&o->j, MAKE_FILE, ready); e->swap = (int)o->j.n; put_away(o, EDIT_FILE, path, is_others); }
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
    size_t n = 0;
    char *is = read_bytes(to, &n);
    ok = is && n == e->text.len && !memcmp(is, e->text.s, n);
    free(is);
    if (!ok) return fail("This file was not written correctly", to);
    if (step("text written")) return TESTED;
    if (e->swap >= 0) {                                          /* the new text is on the disk before it takes the old one's place */
        char volume[256];
        snprintf(volume, sizeof volume, "%.*s", (int)strcspn(to, ":") + 1, to);
        if (!flush_volume(volume)) return fail("Could not save", to);
    }
    return e->swap < 0 ? NULL : journal_swap(&o->j.list[e->swap], e->ready, o->j.list[e->swap].protection);
}

static int has_old_startup(const Package *p) { for (uint32_t i = 0; p && i < p->nactions; i++) if (p->actions[i].kind == DO_OLD_STARTUP) return 1; return 0; }
/* The block in S:User-Startup. lines NULL takes it out. Those of an older installer go when its drawer is taken over. */
static const char *plan_startup(Job *o, const char *name, const char *lines)
{
    static char path[PATHLEN];
    int problem;
    if (!full_path("S:User-Startup", path, sizeof path)) return fail("This file can't be used", "S:User-Startup");
    char *old = read_text(path, &problem);
    if (problem) { IDOS->SetIoErr(0); return fail("This file can't be read as a text", path); }
    Text t = {0}, less = {0};
    text_add(&less, "%s", old ? old : "");
    for (uint32_t i = 0; o->takes && !less.bad && i < o->p->nactions; i++) {
        const Action *a = &o->p->actions[i];
        if (a->kind != DO_OLD_STARTUP) continue;
        Text n = {0};
        block_edit(&n, less.s, a->a, NULL);
        if (!n.bad && strcmp(n.s, less.s)) tell("The startup lines of an older installer are taken out: %s", a->a);
        text_free(&less);
        less = n;
    }
    if (less.bad) t.bad = 1; else block_edit(&t, less.s, name, lines);
    text_free(&less);
    if (!t.bad && (old || lines) && strcmp(t.s, old ? old : "")) plan_text(o, path, &t, 0);
    if (t.bad) o->j.bad = 1;
    text_free(&t);
    free(old);
    return NULL;
}

/* S:Network-Startup and S:Startup-Sequence: a changed copy takes the place of the old file, which stays as "...before-alpaca". */
static const char *plan_start_file(Job *o, int file, const char *path, const char *old, Text *text)
{
    static char keep[PATHLEN];
    if (text->bad) return NO_MEMORY;
    if (!strcmp(text->s, old ? old : "")) return NULL;
    if (old) {
        Text was = {0};
        if (snprintf(keep, sizeof keep, "%s.before-alpaca", path) >= (int)sizeof keep) return LONG_NAME;
        text_add(&was, "%s", old);
        plan_text(o, keep, &was, 0);
        if (o->j.bad) return NO_MEMORY;
        o->edits[o->nedits - 1].starts = 1;
        tell("The old %s is kept as %s", start_files[file], keep);
    }
    plan_text(o, path, text, 0);
    if (o->j.bad) return NO_MEMORY;
    o->edits[o->nedits - 1].starts = 1;
    return NULL;
}

static int wanted(const Job *o, const Action *a);
static int has_line(const char *lines, const char *line);
/* The lines of the package for one of these files. Without their place, or if the user doesn't agree, the file stays as it is. */
static const char *plan_lines(Job *o, int file, int had, int how)
{
    static char path[PATHLEN];
    const char mine = file == START_NET ? 'n' : 's', *id = o->p->id, *err = NULL;
    int problem, any = 0, found = 1, there = 1;
    Text less = {0}, now = {0}, all = {0};
    if (!full_path(start_files[file], path, sizeof path)) return fail("This file can't be used", start_files[file]);
    char *old = read_text(path, &problem);
    if (problem) { IDOS->SetIoErr(0); return fail("This file can't be read as a text", path); }
    block_edit(&less, old ? old : "", id, NULL);
    text_add(&now, "%s", file == START_NET && old ? old : less.bad ? "" : less.s);
    o->needs[file] = 0;
    for (uint32_t i = 0; i < o->p->nactions && !now.bad; i++) {
        const Action *a = &o->p->actions[i];
        if (a->kind != DO_LINE || *a->a != mine || !wanted(o, a)) continue;
        uint32_t k = 0;
        while (k < i && !(o->p->actions[k].kind == DO_LINE && *o->p->actions[k].a == mine && !strcmp(o->p->actions[k].a + 2, a->a + 2) && wanted(o, &o->p->actions[k]))) k++;
        if (k < i) continue;                                     /* done with the first one for this place */
        Text lines = {0}, next = {0};
        if (file == START_SEQ) text_add(&all, translate(a->a[2] == 'b' ? "Before the line \"%s\":" : "After the line \"%s\":"), a->a + 3), text_add(&all, "\n");
        for (k = i; k < o->p->nactions; k++) {
            const Action *b = &o->p->actions[k];
            if (b->kind != DO_LINE || *b->a != mine || strcmp(b->a + 2, a->a + 2) || !wanted(o, b)) continue;
            Text one = {0};
            fill_in(&one, b, &o->fill);
            if (one.bad || !one.s) { text_free(&one); lines.bad = 1; break; }
            if (!has_line(old, one.s)) there = 0;
            text_add(&lines, "%s\n", one.s);
            text_add(&all, "%s\n", one.s);
            text_free(&one);
            o->needs[file] |= b->a[1] == '!';
            any++;
        }
        if (lines.bad) now.bad = 1;
        else if (file == START_NET) block_edit(&next, now.s, id, lines.s);
        else if (!old || !block_place(&next, now.s, id, a->a + 3, a->a[2] == 'a', lines.s)) found = 0;
        text_free(&lines);
        if (!found) { text_free(&next); continue; }
        text_free(&now);
        now = next;
    }
    if (less.bad || now.bad || all.bad) err = NO_MEMORY;
    const int block = !err && old && strcmp(less.s, old);        /* there are lines of an older version */
    if (err) ;
    else if (!any) { if (had && o->old.starts[file]) err = plan_start_file(o, file, path, old, &less); }
    else if (found && !strcmp(now.s, old ? old : "")) text_add(&o->record, "%s %s\n", file == START_NET ? "startnet" : "startseq", id);
    else if (found && (o->needs[file] || !(how & NO_LINES))) {
        text_add(&o->record, "%s %s\n", file == START_NET ? "startnet" : "startseq", id);
        o->lines[file] = all;
        memset(&all, 0, sizeof all);
        err = plan_start_file(o, file, path, old, &now);
    } else {
        if (block) text_add(&o->record, "%s %s\n", file == START_NET ? "startnet" : "startseq", id);
        if (!there) {                                            /* the user may have added them already */
            tell(found ? "These lines were not added to %s, because you didn't agree:" : "%s was not changed, because it doesn't have the place where these lines belong:", start_files[file]);
            for (char *s = all.s, *e; s && *s; s = e + 1) { e = s + strcspn(s, "\n"); *e = 0; tell("%s", s); }
            tell("The program may need them. You can add them with a text editor.");
        }
    }
    text_free(&less); text_free(&now); text_free(&all);
    free(old);
    return err;
}

static int wanted(const Job *o, const Action *a) { return is_chosen(o->selected, a->component); }

/* The name in the record of a file that Alpaca writes itself, or NULL. */
static const char *written_name(const Action *a)
{
    static char name[80];
    if (a->kind == DO_FILE || a->kind == DO_CONVERT) return a->a;
    if (a->kind != DO_VARIABLE) return NULL;
    snprintf(name, sizeof name, "ENVARC:%s", a->a);
    return name;
}

/* An empty drawer that the package asks for, and that has to stay when updating. */
static int is_wanted_drawer(const Job *o, const char *path)
{
    static char p[PATHLEN];
    for (uint32_t i = 0; i < o->p->nactions; i++) {
        const Action *a = &o->p->actions[i];
        if (a->kind == DO_DRAWER && is_chosen(o->selected, a->component) && place(p, o->drawer, a->a) && same_name(p, path)) return 1;
    }
    return 0;
}

static int is_converted(const Package *p, const char *name)
{
    for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_CONVERT && same_name(p->actions[i].a, name)) return 1;
    return 0;
}

/* Has the script converted this file? Then its record has no real sum, see plan_convert(). */
static int was_converted(const Had *f)
{
    for (int i = 0; i < 32; i++) if (f->sha[i]) return 0;
    return f->written;
}
/* Is this what a converted file was before, such as game.cfg.1.1? */
static int is_before(const Record *r, const char *name)
{
    char part[PATHLEN];
    for (uint32_t i = 0; i < r->nfiles; i++) {
        size_t n = strlen(r->files[i].name);
        if (!was_converted(&r->files[i]) || strlen(name) <= n || name[n] != '.') continue;
        strlcpy(part, name, n + 1);
        if (same_name(part, r->files[i].name)) return 1;
    }
    return 0;
}

/* Settings that this package doesn't have, and that stay in the record. Installing the same version again isn't an update
   yet, so what was before the conversion stays too. */
static int stays_ours(const Job *o, const Had *f)
{
    return was_converted(f) || (!strcmp(o->old.version, o->p->version) && is_before(&o->old, f->name));
}

/* The user's settings in a new form. The old file stays beside it until the next update, in case something got lost. */
static const char *plan_convert(Job *o, const Action *a)
{
    static const char never[] = "0000000000000000000000000000000000000000000000000000000000000000";
    static char path[PATHLEN], old_path[PATHLEN];
    char name[PATHLEN], h[65];
    uint8_t sha[32];
    int problem;
    if (!place(path, o->drawer, a->a)) return LONG_NAME;
    if (look(path, NULL) != IS_FILE) return fail("The script converts a file that isn't there", path);
    char *was = read_text(path, &problem);
    if (!was) return fail("This file can't be read as a text", path);
    /* It has the user's settings, so it must never count as unchanged: then an update could replace it with the usual ones. */
    text_add(&o->record, "written %s %s\n", never, a->a);
    if (strcmp(was, a->b)) {
        snprintf(name, sizeof name, "%s.%s", a->a, o->old.version ? o->old.version : "old");
        if (!place(old_path, o->drawer, name)) { free(was); return LONG_NAME; }
        Text t = {0}, v = {0};
        text_add(&t, "%s", a->b);
        plan_text(o, path, &t, 0);
        if (!look(old_path, NULL) && hash_file(path, sha)) {
            text_add(&v, "%s", was);
            plan_text(o, old_path, &v, 0);
            hex(sha, h);
            text_add(&o->record, "written %s %s\n", h, name);
        }
        tell("Your settings are converted for this version: %s", path);
    }
    free(was);
    IDOS->SetIoErr(0);
    return NULL;
}

static void kept(const char *path) { tell("You changed this file, so it is kept: %s", path); }

/* Is this name the same as settings, or in the drawer settings? */
static int covers(const char *settings, const char *name)
{
    char part[PATHLEN];
    size_t n = strlen(settings);
    if (n >= sizeof part || strlen(name) < n || (name[n] && name[n] != '/' && (!n || settings[n - 1] != ':'))) return 0;
    memcpy(part, name, n); part[n] = 0;
    return same_name(part, settings);
}
static int is_settings(const Package *p, const char *name)
{
    for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_SETTINGS && covers(p->actions[i].a, name)) return 1;
    return 0;
}

/* The script says that this file is written whatever is there. */
static char new_choice(const Job *o, const char *thing);
static int is_forced(const Package *p, const char *name)
{
    for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_REPLACE && same_name(p->actions[i].a, name)) return 1;
    return 0;
}

/* Assigns, startup lines, variables and small files. */
static const char *plan_actions(Job *o, int had, int how)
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
        } else if (a->kind == DO_SETTINGS) {
            text_add(&o->record, "settings %s\n", a->a);
        } else if (a->kind == DO_DRAWER) {
            if (!place(path, o->drawer, a->a) || strlen(path) + 3 > sizeof path) { err = LONG_NAME; continue; }
            if (look(path, NULL) == IS_FILE) { IDOS->SetIoErr(0); err = fail("There is a file with the name of a drawer", path); continue; }
            strlcat(path, "/x", sizeof path);                    /* all drawers around a file that isn't made */
            plan_drawers(&o->j, path);
        } else if (a->kind == DO_CONVERT) {
            err = plan_convert(o, a);
        } else if (written_name(a) && !is_converted(o->p, written_name(a))) {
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
            int own = !strchr(name, ':') || is_settings(o->p, name);      /* in our drawer it's from an earlier installation */
            if (!place(path, o->drawer, name)) err = LONG_NAME;
            else if (!look(path, NULL)) plan_text(o, path, &v, 0);
            else if (!hash_file(path, sha)) err = fail("Could not read", path);
            else if (!memcmp(sha, new_sha, 32)) { if (!was && !own && new_choice(o, name) != 'a') { text_free(&v); continue; } }
            else if (was && !memcmp(sha, was->sha, 32)) plan_text(o, path, &v, 0);
            else if (is_forced(o->p, name)) plan_text(o, path, &v, 1);
            else {
                kept(path);
                if (was) hex(was->sha, h);
                else if (!own && new_choice(o, name) != 'a') { text_free(&v); continue; }   /* there before us, and perhaps not ours */
            }
            text_free(&v);
            text_add(&o->record, "written %s %s\n", h, name);
        }
    }
    for (uint32_t i = 0; had && i < o->old.nfiles; i++) {        /* here, so that a record has the same order each time */
        const Had *f = &o->old.files[i];
        char h[65];
        uint32_t k = 0;
        while (k < o->p->nactions && !(written_name(&o->p->actions[k]) && wanted(o, &o->p->actions[k]) && same_name(written_name(&o->p->actions[k]), f->name))) k++;
        if (k < o->p->nactions || !stays_ours(o, f) || !place(path, o->drawer, f->name) || look(path, NULL) != IS_FILE) continue;
        for (k = 0; k < o->p->nfiles && !(is_chosen(o->selected, o->p->files[k].component) && same_name(o->p->files[k].name, f->name)); k++) ;
        if (k < o->p->nfiles) continue;
        hex(f->sha, h);
        text_add(&o->record, "written %s %s\n", h, f->name);
    }
    for (uint32_t i = 0; had && i < o->old.nsettings; i++)       /* where an older version kept them */
        if (!is_settings(o->p, o->old.settings[i])) text_add(&o->record, "settings %s\n", o->old.settings[i]);
    if (!err && had && o->old.starts[START_USER] && !lines.len) err = plan_startup(o, o->old.starts[START_USER], NULL);
    if (!err && lines.len) {
        text_add(&o->record, "startup %s\n", o->p->id);           /* names aren't unique, ids are */
        err = plan_startup(o, o->p->id, lines.s);
    }
    else if (!err && !had && o->takes && has_old_startup(o->p)) err = plan_startup(o, o->p->id, NULL);
    for (int i = START_NET; !err && i < START_FILES; i++) err = plan_lines(o, i, had, how);
    if (lines.bad) err = NO_MEMORY;
    text_free(&lines);
    return err;
}

/* What an older installation had and this one doesn't. A copy stays, because perhaps the user needs something of it. */
static const char *plan_old_files(Job *o)
{
    static char path[PATHLEN];
    for (uint32_t i = 0; i < o->p->nactions; i++) {
        const char *name = o->p->actions[i].a;
        if (o->p->actions[i].kind != DO_OLD_FILE) continue;
        if (!place(path, o->drawer, name)) return LONG_NAME;
        if (!look(path, NULL) || record_find(&o->old, name)) { IDOS->SetIoErr(0); continue; }     /* what is in the record goes anyway */
        tell("From an older version, and no longer needed: %s", path);
        put_away(o, MOVE_AWAY, path, KEEP_IT);
        o->removed++;
    }
    return NULL;
}

int job_running(const Job *o, Text *names)
{
    Paths all = {calloc(o->j.n + 1, sizeof *all.paths), 0};
    for (uint32_t i = 0; all.paths && i < o->j.n; i++)
        if ((o->j.list[i].kind == MOVE_AWAY || o->j.list[i].kind == EDIT_FILE) && o->j.list[i].path) all.paths[all.n++] = o->j.list[i].path;
    int n = all.n ? running(&all, names) : 0;
    free(all.paths);
    return n;
}

/* A shared file is replaced only by a newer version, if the package or its script doesn't say otherwise. Returns 1 if ours
   has to be written. */
static int plan_shared_file(Job *o, const File *f, const char *path, const uint8_t sha[32])
{
    char theirs[16];
    int rule = is_forced(o->p, f->name) ? REPLACE_ALWAYS : f->replace;
    /* A library for the A1222 and one for all others can have the same version. */
    if (f->code && !is_forced(o->p, f->name) && machine_is("spe") > 0) {
        const int code = file_code(path);
        if (f->code == 'f' && code == 's') { before_only = 1; tell("%s stays, because it is made for the processor of this Amiga, and the one in this package isn't.", path); before_only = 0; return 0; }
        if (f->code == 's' && code == 'f' && rule != REPLACE_NEVER && *f->version && file_version(path, theirs) && !version_compare(theirs, f->version)) {
            tell("%s is replaced by the one for the processor of this Amiga, with the same version.", path);
            return 1;
        }
    }
    if (rule == REPLACE_ALWAYS) return 1;
    if (rule == REPLACE_NEVER) { before_only = 1; tell("This file is already there and is not replaced: %s", path); before_only = 0; return 0; }
    for (uint32_t i = 0; i < o->old.nshared; i++) {              /* the one we installed, unchanged */
        uint8_t was[32];
        if (same_name(o->old.shared[i] + 65, f->name) && unhex(o->old.shared[i], was) && !memcmp(was, sha, 32) && !*f->version) return 1;
    }
    if (!file_version(path, theirs) || !*f->version) { before_only = 1; tell("This file is already there and is not replaced: %s", path); before_only = 0; return 0; }
    if (version_compare(theirs, f->version) >= 0) { before_only = 1; tell("%s stays, because version %s is not older than %s.", path, theirs, f->version); before_only = 0; return 0; }
    tell("%s %s is replaced by version %s.", path, theirs, f->version);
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

/* What isn't on a disk, and what needs no undoing, once everything is certain. */
static void set_now(Job *o)
{
    for (uint32_t i = 0; o->p && i < o->p->nfiles; i++) {
        char path[PATHLEN];
        if (o->mend_bits[i] && place(path, o->drawer, o->p->files[i].name)) IDOS->SetProtection(path, o->p->files[i].protection);
    }
    for (uint32_t i = 0; i < o->old.nfiles; i++)                 /* variables that went away */
        if (!strncmp(o->old.files[i].name, "ENVARC:", 7) && !look(o->old.files[i].name, NULL)) set_variable(o->old.files[i].name + 7, NULL);
    for (char *s = o->variables.s, *e; s && *s; s = e + 1) { e = s + strcspn(s, "\n"); *e = 0; set_variable(s, NULL); }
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

/* ---- entries in the settings of other programs, see entries.h ---- */

/* What the new package says about this thing: a, k or r, or 0. */
static char new_choice(const Job *o, const char *thing)
{
    char what = 0;
    for (uint32_t i = 0; o->p && i < o->p->nactions && !what; i++) {
        const Action *a = &o->p->actions[i];
        Text key = {0};
        if (a->kind != DO_CHOICE || *a->b == 'x' || !wanted(o, a)) continue;
        fill_in(&key, a, &o->fill);
        if (!key.bad && same_key(key.s + 1, thing)) what = *key.s;
        text_free(&key);
    }
    return what;
}
static void keep_choice(Job *o, int i)                           /* from the old record in the new one */
{
    const Choice *c = &o->old.choices[i];
    Text t = {0};
    text_add(&t, "\nchoice %c\t%s\t%s\n", c->what, c->reason, c->key);
    if (t.bad || !o->record.s) o->j.bad = 1;
    else if (!strstr(o->record.s, t.s)) text_add(&o->record, "%s", t.s + 1);     /* a link has several lines, and one choice */
    text_free(&t);
}
int job_question(const Record *r, uint32_t i)
{
    const Choice *c = &r->choices[i];
    return c->what == 'a' || c->what == 'x' || (c->what == 'r' && record_shared(r, c->key) >= 0);
}
static int goes(const Job *o, int i) { return o->old.choices[i].what != 'k' && (!job_question(&o->old, (uint32_t)i) || (o->picks && o->picks[i])); }
static int stays(const Job *o, const char *thing) { int i = record_choice(&o->old, thing); return i >= 0 && !goes(o, i); }

static const char *const entry_lines[] = {NULL, "menu ", "dock ", "link ", "auto "};
/* Where the entries are, in ENVARC: or ENV:. launch-handler has a file for each protocol. */
static void entry_file(char *path, size_t size, const char *in, int kind, const char *protocol)
{
    if (kind == IN_URL) snprintf(path, size, "%slaunch-handler/URL/%s.LH", in, protocol);
    else snprintf(path, size, "%s%s", in, kind == IN_MENU ? "contextmenus.cfg" : kind == IN_START ? "Sys/wbstartup.prefs" : "Sys/AmiDock.amiga.com.xml");
}
static char *read_entries(const char *path, int kind, int *problem)
{
    if (kind != IN_START) return read_text(path, problem);
    *problem = 0;
    size_t n = 0;
    char *data = read_bytes(path, &n), *text = data ? start_to_text(data, n) : NULL;
    IDOS->SetIoErr(0);
    free(data);
    return text;                                                 /* one that isn't understood is as if it weren't there */
}
static void go_live(Job *o, int kind, int remove, const Entry *e)
{
    Live *l = realloc(o->live, (o->nlive + 1) * sizeof *l);
    if (!l) { o->j.bad = 1; return; }
    o->live = l;
    l += o->nlive++;
    *l = (Live){kind, remove, strdup(e->name), strdup(e->program), strdup(e->submenu), strdup(e->before), strdup(e->path)};
    if (!l->name || !l->program || !l->submenu || !l->before || !l->path) o->j.bad = 1;
}
/* Changes text if the entry can be added or removed. */
static int change_entry(char **text, int kind, int remove, const Entry *e)
{
    Text t = {0};
    text_add(&t, "%s", "");
    int ok = (remove ? entry_remove : entry_add)(&t, kind, *text, e);
    if (!ok || t.bad) { text_free(&t); return 0; }
    free(*text);
    *text = t.s;
    return 1;
}
/* One of the lines "menu program\tname" of a record. protocol NULL: any. */
static int old_entry(const char *line, int kind, const char *protocol, char *room, size_t size, Entry *e)
{
    if (strncmp(line, entry_lines[kind], 5) || strlcpy(room, line + 5, size) >= size) return 0;
    char *name = strchr(room, '\t');
    if (!name) return 0;
    *name++ = 0;
    char *of = kind == IN_URL ? strchr(name, '\t') : NULL;
    if (of) *of++ = 0;
    *e = (Entry){name, room, of ? of : "", "", ""};
    return !protocol || !strcmp(e->submenu, protocol);
}
/* The entry of the package. room holds its lines: program, submenu, before, path. */
static int entry_kind(int kind) { return kind == IN_MENU ? DO_MENU : kind == IN_DOCK ? DO_DOCK : kind == IN_START ? DO_AUTOSTART : DO_URL; }
static int new_entry(Job *o, const Action *a, int kind, const char *protocol, Text *room, Entry *e)
{
    if (a->kind != entry_kind(kind) || !wanted(o, a)) return 0;
    text_free(room);
    fill_in(room, a, &o->fill);
    if (room->bad || !room->s) { o->j.bad = 1; return 0; }
    const char *part[4] = {"", "", "", ""};
    char *s = room->s;
    for (int i = 0; i < 4 && s; i++) { part[i] = s; if ((s = strchr(s, '\n'))) *s++ = 0; }
    *e = (Entry){a->a, part[0], part[1], part[2], part[3]};
    return !protocol || !strcmp(e->submenu, protocol);
}
static int is_blank(const char *s) { return !s[strspn(s, " \t\r\n")]; }
/* All entries in one file. protocol is NULL if it isn't one of launch-handler. */
static const char *plan_entry_file(Job *o, int kind, const char *protocol)
{
    static char path[PATHLEN], line[PATHLEN + 200];
    const uint32_t n = o->p ? o->p->nactions : 0;
    do {
        Text room = {0};
        Entry e, w;
        int problem, changed = 0, any = 0;
        for (uint32_t i = 0; i < n; i++) any |= new_entry(o, &o->p->actions[i], kind, protocol, &room, &e);
        for (uint32_t i = 0; i < o->old.nentries; i++) any |= old_entry(o->old.entries[i], kind, protocol, line, sizeof line, &w);
        if (!any) { text_free(&room); continue; }
        entry_file(line, sizeof line, "ENVARC:", kind, protocol);
        if (!full_path(line, path, sizeof path)) { text_free(&room); return LONG_NAME; }
        char *text = read_entries(path, kind, &problem);
        if (kind == IN_URL && !text && !problem) {               /* AmigaOS makes it from this one when it is needed, so we start with that too */
            snprintf(line, sizeof line, "ENVARC:launch-handler/URL/defaults/%s.LH", protocol);
            if (!(text = read_text(line, &problem)) && !problem) text = strdup("");
        }
        IDOS->SetIoErr(0);
        char state[9];                                           /* a program that the user switched off stays off, also in another drawer */
        char *first = kind == IN_START && text ? strdup(text) : NULL;
        uint32_t had = 0;
        for (uint32_t i = 0; i < o->old.nentries; i++) had += old_entry(o->old.entries[i], kind, protocol, line, sizeof line, &w);
        for (uint32_t i = 0; i < o->old.nentries; i++) {         /* what isn't wanted any more */
            if (!old_entry(o->old.entries[i], kind, protocol, line, sizeof line, &w)) continue;
            int still = 0, known = 0;
            const int said = record_choice(&o->old, o->old.entries[i]);
            if (!o->p && stays(o, o->old.entries[i])) continue;
            for (uint32_t k = 0; k < n; k++) known |= entry_kind(kind) == o->p->actions[k].kind && !strcmp(o->p->actions[k].a, w.name);
            if (o->p && said >= 0 && o->old.choices[said].what != 'r' && !known) {      /* a new version doesn't have it any more. Uninstalling still asks */
                text_add(&o->record, "%s\n", o->old.entries[i]);
                keep_choice(o, said);
                continue;
            }
            for (uint32_t k = 0; k < n && !still; k++) still = new_entry(o, &o->p->actions[k], kind, protocol, &room, &e) && same_name(e.program, w.program) && !strcmp(e.name, w.name);
            if (still || !text || !entry_there(kind, text, &w)) continue;
            if (change_entry(&text, kind, 1, &w)) { changed = 1; go_live(o, kind, 1, &w); }
            else tell("This entry was changed, so it stays: %s", w.name);
        }
        for (uint32_t i = 0; i < n; i++) {
            if (!new_entry(o, &o->p->actions[i], kind, protocol, &room, &e)) continue;
            int ours = 0;
            for (uint32_t k = 0; k < o->old.nentries && !ours; k++) ours = old_entry(o->old.entries[k], kind, protocol, line, sizeof line, &w) && same_name(e.program, w.program) && !strcmp(e.name, w.name);
            /* The user has moved the drawer, and has put the new path there already. */
            if (!ours && o->old.moved && text && entry_there(kind, text, &e))
                for (uint32_t k = 0; k < o->old.nentries && !ours; k++) ours = old_entry(o->old.entries[k], kind, protocol, line, sizeof line, &w) && same_name(IDOS->FilePart(w.program), IDOS->FilePart(e.program)) && !strcmp(e.name, w.name);
            if (!ours) {                                         /* one that was ours and is gone was taken out by the user */
                if (text && entry_there(kind, text, &e)) {       /* the user's own, or one that stayed when this was uninstalled before */
                    static char all[2 * PATHLEN];
                    snprintf(all, sizeof all, "%s%s\t%s%s%s", entry_lines[kind], e.program, e.name, protocol ? "\t" : "", protocol ? protocol : "");
                    Text without = {0};
                    const int same = entry_remove(&without, kind, text, &e);
                    text_free(&without);
                    if (same && new_choice(o, all) == 'a') text_add(&o->record, "%s\n", all);
                    continue;
                }
                for (uint32_t k = 0; first && k < o->old.nentries; k++)
                    if (old_entry(o->old.entries[k], kind, protocol, line, sizeof line, &w) && (had == 1 || same_name(IDOS->FilePart(w.program), IDOS->FilePart(e.program))) && start_state(first, &w, state)) e.before = state;
                if (!text || !change_entry(&text, kind, 0, &e)) {
                    if (kind == IN_START) tell("This can't be added to the programs that start with Workbench, because their list can't be read: %s", e.name);
                    else if (kind == IN_URL) tell("This can't be added to the URL settings, because they can't be read: %s", e.name);
                    else tell(kind == IN_MENU ? "This can't be added to the context menu, because there is no place for it: %s" : "This can't be added to AmiDock, because there is no place for it: %s", e.name);
                    continue;
                }
                changed = 1;
                go_live(o, kind, 0, &e);
                if (kind == IN_START) tell("Starts with Workbench: %s", e.program);
                else if (kind == IN_URL) tell("Entry in the URL settings for %s: %s", protocol, e.name);
                else tell(kind == IN_MENU ? "Entry in the context menu: %s" : "Entry in AmiDock: %s", e.name);
            }
            text_add(&o->record, "%s%s\t%s%s%s\n", entry_lines[kind], e.program, e.name, protocol ? "\t" : "", protocol ? protocol : "");
        }
        if (changed && kind == IN_URL && is_blank(text)) journal_add(&o->j, MOVE_AWAY, path);    /* a protocol that only we had */
        else if (changed) {
            Text t = {0};
            if (kind != IN_START) text_add(&t, "%s", text);
            else if (!(t.s = start_to_file(text, &t.len))) t.bad = 1;
            plan_text(o, path, &t, 1);
            text_free(&t);
        }
        free(text); free(first);
        text_free(&room);
    } while (0);
    return NULL;
}
static const char *plan_entries(Job *o)
{
    const char *err = plan_entry_file(o, IN_MENU, NULL);
    if (!err) err = plan_entry_file(o, IN_DOCK, NULL);
    if (!err) err = plan_entry_file(o, IN_START, NULL);
    Text done = {0}, room = {0};
    static char line[PATHLEN + 200];
    const uint32_t n = o->p ? o->p->nactions : 0;
    text_add(&done, " ");
    for (uint32_t i = 0; !err && i < n + o->old.nentries; i++) { /* each protocol once */
        Entry e;
        char word[80];
        if (!(i < n ? new_entry(o, &o->p->actions[i], IN_URL, NULL, &room, &e) : old_entry(o->old.entries[i - n], IN_URL, NULL, line, sizeof line, &e))) continue;
        snprintf(word, sizeof word, " %s ", e.submenu);
        if (done.bad || strstr(done.s, word)) continue;
        text_add(&done, "%s ", e.submenu);
        word[strlen(word) - 1] = 0;
        err = plan_entry_file(o, IN_URL, word + 1);
    }
    if (done.bad) o->j.bad = 1;
    text_free(&done); text_free(&room);
    return err;
}
/* The programs use the copy in ENV:, which isn't on a disk. So it is only changed once everything is certain. */
static void entries_now(Job *o)
{
    for (uint32_t first = 0; first < o->nlive; first++) {
        const int kind = o->live[first].kind;
        const char *protocol = kind == IN_URL ? o->live[first].submenu : "";
        char path[120];
        int problem, changed = 0, done = 0;
#define SAME_FILE(l) ((l)->kind == kind && (kind != IN_URL || !strcmp((l)->submenu, protocol)))
        for (uint32_t i = 0; i < first; i++) done |= SAME_FILE(&o->live[i]);
        if (done) continue;
        entry_file(path, sizeof path, "ENV:", kind, protocol);
        char *text = read_entries(path, kind, &problem);         /* launch-handler copies a file that isn't there from ENVARC: */
        for (uint32_t i = first; i < o->nlive; i++) {
            const Live *l = &o->live[i];
            const Entry e = {l->name, l->program, l->submenu, l->before, l->path};
            if (!SAME_FILE(l)) continue;
            if (text && entry_there(kind, text, &e) == l->remove) changed |= change_entry(&text, kind, l->remove, &e);
        }
#undef SAME_FILE
        const int gone = changed && kind == IN_URL && is_blank(text);
        if (gone) IDOS->Delete(path);
        BPTR fh = changed && !gone ? IDOS->Open(path, MODE_NEWFILE) : 0;
        size_t len = fh ? strlen(text) : 0;
        char *file = fh && kind == IN_START ? start_to_file(text, &len) : NULL;
        if (fh) { IDOS->Write(fh, file ? file : text, (int32)len); IDOS->Close(fh); }
        free(file);
        if (kind == IN_DOCK) dock_tell();                        /* the files are right now */
        free(text);
    }
    for (char *s = o->appdirs.s, *e; s && *s; s = e + 1) {
        char path[PATHLEN];
        e = s + strcspn(s, "\n");
        *e = 0;
        snprintf(path, sizeof path, "ENV:AppDir/%s", s);
        IDOS->Delete(path);
    }
    /* APPDIR: knows a program once it has been loaded, see appdir-handler.doc. It needn't run for that. */
    for (uint32_t i = 0; i < o->nlive; i++) {
        const Live *l = &o->live[i];
        int again = 0;
        for (uint32_t k = 0; k < i; k++) again |= o->live[k].kind == IN_URL && !strcmp(o->live[k].path, l->path);
        if (l->kind != IN_URL || l->remove || again) continue;
        APTR window = IDOS->SetProcWindow((APTR)-1);
        BPTR seg = IDOS->LoadSeg(l->path);
        if (seg) IDOS->UnLoadSeg(seg);
        IDOS->SetProcWindow(window);
    }
    IDOS->SetIoErr(0);
}

/* Copies a file with its details, and compares the copy with it. path is its usual name, for messages. */
static const char *copy_file(const char *from, const char *path, uint32_t protection, const char *to)
{
    enum { SIZE = 256 << 10 };
    const char *err = NULL;
    uint8_t a[32], b[32];
    int32 n = 0;
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, from, TAG_DONE);
    uint8_t *buf = malloc(SIZE);
    BPTR in = IDOS->Open(from, MODE_OLDFILE), out = in ? IDOS->Open(to, MODE_NEWFILE) : 0;
    if (!buf || !x) err = NO_MEMORY;
    else if (!in) err = fail("Could not read", path);
    else if (!out) err = fail("Could not make the file", to);
    while (!err && (n = IDOS->Read(in, buf, SIZE)) > 0) {
        if (stopped()) err = STOPPED;
        else if (IDOS->Write(out, buf, n) != n) err = fail("Could not write", to);
    }
    if (!err && n < 0) err = fail("Could not read", path);
    if (in) IDOS->Close(in);
    if (out && !IDOS->Close(out) && !err) err = fail("Could not write", to);
    free(buf);
    if (!err && step("settings copied")) err = TESTED;
    if (!err && (!hash_file(from, a) || !hash_file(to, b) || memcmp(a, b, 32))) err = fail("This file was not written correctly", to);
    if (!err) {
        if (x->Comment && *x->Comment) IDOS->SetComment(to, x->Comment);
        IDOS->SetDate(to, &x->Date);
        IDOS->SetProtection(to, protection);
        IDOS->SetIoErr(0);
    }
    if (x) IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    return err;
}

/* Does the work once the plan is on the disk. */
static const char *carry_out(Job *o)
{
    char path[PATHLEN], why[PATHLEN + 10];
    Package *p = o->p;
    const char *err = NULL;
    for (uint32_t i = 0; !err && i < o->j.n; i++) if (!o->j.list[i].late) err = journal_apply(&o->j.list[i]);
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
            snprintf(why, sizeof why, "write %s", path);
            log_line(why);
            err = write_file(&s, &p->files[i], at, o->ready[i] ? o->ready[i] : path);
        }
        stream_close(&s);
        for (uint32_t i = 0; !err && i < o->ntransfers; i++) {
            uint32_t bits = 0;
            progress(o->transfers[i].to, written, to_write);
            look(o->transfers[i].from, &bits);
            err = copy_file(o->transfers[i].from, o->transfers[i].from, bits, o->transfers[i].to);
            written += o->transfers[i].size;
        }
        if (!err && o->runtime) err = write_shared(o->runtime, (uint32_t)p->start);
        /* Everything new is on the disk now, so what starts the Amiga can change: first its files, then the texts that name them,
           and only then what nothing names any more goes away. */
        for (uint32_t i = 0; !err && i < p->nfiles; i++) if (o->ready[i]) err = journal_swap(&o->j.list[o->swap[i]], o->ready[i], p->files[i].protection);
        for (uint32_t i = 0; !err && i < o->nedits; i++) err = write_text(o, &o->edits[i]);
        for (uint32_t i = 0; !err && i < o->j.n; i++) if (o->j.list[i].late) err = journal_apply(&o->j.list[i]);
        if (!err) err = sealed_write(o->record_file, &o->record);
    }
    written = 0;
    for (uint32_t i = 0; !err && i < o->ncopies; i++) {
        progress(p ? "Keeping the files that are replaced" : "Copying your settings", written, o->settings_size);
        const Change *from = &o->j.list[o->copies[i].from];
        if (from->protection & EXDF_NO_READ) IDOS->SetProtection(from->backup, 0);
        err = copy_file(from->backup, from->path, from->protection, o->j.list[o->copies[i].to].path);
        written += o->copies[i].size;
    }
    for (uint32_t i = 0; !err && !p && i < o->nedits; i++) err = write_text(o, &o->edits[i]);
    if (!err && step("record written")) err = TESTED;
    if (!err && stopped()) err = STOPPED;
    return err;
}

/* The plan, and then what happens. After uninstalling there is nothing left that the log could be about. */
static const char *run_it(Job *o);
const char *job_run(Job *o)
{
    const char *id = IDOS->FilePart(o->record_file);              /* a record is named after its package */
    char name[130], line[400];
    const struct ClockData c = today();
    snprintf(name, sizeof name, "%.100s.txt", id);
    log_start(name);
    snprintf(line, sizeof line, "---- Alpaca " VERSION ", %04u-%02u-%02u: %s %.100s %.40s", c.year, c.month, c.mday, o->p ? "installing" : "uninstalling",
             o->p ? o->p->name : o->old.name, o->p ? o->p->version : o->old.version);
    log_line(line);
    if (o->p && o->old.version) { snprintf(line, sizeof line, "installed before: %.40s", o->old.version); log_line(line); }
    for (uint32_t i = 0; o->p && i < o->p->ncomponents; i++) {
        snprintf(line, sizeof line, "component %.100s: %s", o->p->components[i].id, o->selected[i] ? "yes" : "no");
        log_line(line);
    }
    snprintf(line, sizeof line, "drawer: %.380s", o->drawer);
    log_line(line);
    const char *err = run_it(o);
    log_line(err ? err : "---- done");
    log_end();
    if (!o->p && !err) {
        snprintf(line, sizeof line, LOGS "/%s", name); IDOS->Delete(line);
        strlcat(line, ".old", sizeof line); IDOS->Delete(line);
        IDOS->SetIoErr(0);
    }
    return err;
}

static const char *run_it(Job *o)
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
    if (!err) { set_now(o); entries_now(o); return NULL; }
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
             c->kind == EDIT_FILE ? "edit           " : c->kind == MOVE_AWAY ? "replace/remove " : c->kind == DROP_LINK ? "remove link    " : "drop if empty  ", c->path);
    }
}

void job_free(Job *o)
{
    for (uint32_t i = 0; i < o->nedits; i++) { free(o->edits[i].path); free(o->edits[i].ready); text_free(&o->edits[i].text); }
    free(o->edits);
    for (uint32_t i = 0; o->ready && i < o->p->nfiles; i++) free(o->ready[i]);
    if (o->p) choices_unplace(o->p);
    free(o->ready); free(o->swap);
    for (uint32_t i = 0; i < o->ntransfers; i++) { free(o->transfers[i].from); free(o->transfers[i].to); }
    free(o->transfers);
    for (uint32_t i = 0; i < o->nlive; i++) { free(o->live[i].name); free(o->live[i].program); free(o->live[i].submenu); free(o->live[i].before); free(o->live[i].path); }
    free(o->live);
    journal_free(&o->j); record_free(&o->old); text_free(&o->record); free(o->todo); free(o->mend_bits); free(o->runtime); free(o->copies); text_free(&o->where); text_free(&o->extra); text_free(&o->variables); text_free(&o->appdirs); text_free(&o->in_use);
    for (int i = 0; i < START_FILES; i++) text_free(&o->lines[i]);
    memset(o, 0, sizeof *o);
}

void default_selection(const Package *p, const Record *old, uint8_t *selected)
{
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        const Component *c = &p->components[i];
        int before = old ? record_part(old, c->id) : -1;
        selected[i] = !c->unfit && (c->required || (before < 0 ? c->selected : before));
    }
}

int find_home(const Package *p, char *drawer)
{
    Record r;
    if (!*p->home_id || record_read(p->home_id, &r) != 1) return 0;
    strlcpy(drawer, r.drawer, PATHLEN);
    record_free(&r);
    return 1;
}

/* Everything that goes to the same volume needs its space together. */
static const char *check_volumes(const Job *o)
{
    const Package *p = o->p;
    const char *err = NULL;
    for (uint32_t k = 0; k <= p->ncomponents + 1 && !err; k++) {
        const char *at = !k ? o->drawer : k > p->ncomponents ? o->keep_in : *p->components[k - 1].own && o->selected[k - 1] ? p->components[k - 1].where : "";
        uint64_t need = 64 << 10;
        char v[256], w[256];
        if (!*at || !volume_of(at, v, sizeof v)) continue;
        for (uint32_t i = 0; i < p->nfiles; i++) {
            const File *f = &p->files[i];
            if (o->todo[i] && volume_of(f->placed ? p->components[f->component].where : o->drawer, w, sizeof w) && same_name(v, w)) need += f->size + 2048;
        }
        if (*o->keep_in && volume_of(o->keep_in, w, sizeof w) && same_name(v, w)) need += o->settings_size + o->ncopies * 2048ULL;
        err = check_space(at, need);
    }
    return err;
}

/* Replaces file i of the package. One that the Amiga loads when it starts is written beside the old one first. */
static void plan_replace(Job *o, uint32_t i, const char *path, int is_others)
{
    static const char kickstart[] = "SYS:Kickstart/";
    char ready[PATHLEN];
    o->todo[i] = REPLACES;
    if (strncasecmp(o->p->files[i].name, kickstart, sizeof kickstart - 1)) { put_away(o, MOVE_AWAY, path, is_others); return; }
    name_beside(path, 20000 + (int)i, ready);
    if (!(o->ready[i] = strdup(ready))) { o->j.bad = 1; return; }
    journal_add(&o->j, MAKE_FILE, ready);
    o->swap[i] = o->j.n;
    put_away(o, EDIT_FILE, path, is_others);
}

/* What the script does with files of this Amiga that aren't in the package. */
static int within_drawer(const Job *o, const char *path)
{
    const size_t n = strlen(o->drawer);
    return !strncasecmp(path, o->drawer, n) && (path[n] == '/' || (n && o->drawer[n - 1] == ':'));
}
/* What this file will have in it: a text that is planned already, or what it has now. NULL: it isn't there or no text. For free(). */
static char *coming_text(const Job *o, const char *path, Edit **edit)
{
    int problem;
    *edit = NULL;
    for (uint32_t i = 0; i < o->nedits; i++) if (same_name(o->edits[i].path, path)) { *edit = &o->edits[i]; return strdup(o->edits[i].text.s); }
    char *s = look(path, NULL) == IS_FILE ? read_text(path, &problem) : NULL;
    IDOS->SetIoErr(0);
    return s;
}
/* The lines that the script of an older version added, if they are still there. */
static const char *keep_added(Job *o)
{
    const Record *r = &o->old;
    for (uint32_t i = 0, next; i < r->nadded; i = next) {
        Edit *e;
        Text lines = {0}, rest = {0}, line = {0};
        next = i + 1;
        char *text = coming_text(o, r->added[i].path, &e);
        if (r->added[i].what == 'e') text_add(&line, "edited %s\n", r->added[i].path);
        else {
            next = record_lines(r, i, &lines);
            for (uint32_t k = i; k < next; k++) {
                if (k == i) text_add(&line, "added %s\t%s\n", r->added[k].path, r->added[k].line);
                else text_add(&line, "also %s\n", r->added[k].line);
            }
            if (!text || lines.bad || !lines_cut(&rest, text, lines.s)) text_free(&line);
        }
        if (text && line.s && !(o->record.s && strstr(o->record.s, line.s))) text_add(&o->record, "%s", line.s);
        const int bad = lines.bad || line.bad || rest.bad;
        text_free(&lines); text_free(&rest); text_free(&line);
        free(text);
        if (bad) return NO_MEMORY;
    }
    return NULL;
}
/* Takes the lines that a script added out again, unless somebody has changed them. */
static const char *drop_added(Job *o)
{
    const Record *r = &o->old;
    for (uint32_t i = 0, next; i < r->nadded; i = next) {
        const char *path = r->added[i].path;
        Edit *e;
        Text lines = {0}, rest = {0};
        next = i + 1;
        char *text = coming_text(o, path, &e);
        if (r->added[i].what != 'e') next = record_lines(r, i, &lines);
        if (!text) { text_free(&lines); continue; }
        if (r->added[i].what == 'e') tell("The installer changed other lines in %s too. Those stay as they are.", path);
        else if (lines_cut(&rest, text, lines.s) != 1) {
            tell("These lines stay in %s, because they have been changed since, or are there more than once:", path);
            for (uint32_t k = i; k < next; k++) if (*r->added[k].line) tell("%s", r->added[k].line);
        } else {
            text_add(&rest, "%s", "");
            if (e && !rest.bad) { text_free(&e->text); e->text = rest; memset(&rest, 0, sizeof rest); }
            else { tell("This file is changed: %s", path); plan_text(o, path, &rest, 0); }
        }
        const int bad = lines.bad || rest.bad || o->j.bad;
        text_free(&lines); text_free(&rest);
        free(text);
        if (bad) return NO_MEMORY;
    }
    return NULL;
}

static const char *plan_others(Job *o)
{
    static const int order[] = {DO_COPY, DO_EDIT, DO_REMOVE};    /* removed last, see carry_out() */
    static char path[PATHLEN];
    uint8_t a_sha[32], b_sha[32];
    for (uint32_t n = 0; n < 3 * o->p->nactions; n++) {
        const Action *a = &o->p->actions[n % o->p->nactions];
        if (a->kind != order[n / o->p->nactions]) continue;
        if (!full_path(a->a, path, sizeof path)) {
            IDOS->SetIoErr(0);
            if (a->kind == DO_REMOVE) continue;
            return fail("This file can't be used", a->a);
        }
        int there = look(path, NULL), twice = 0;
        IDOS->SetIoErr(0);
        if (a->kind == DO_REMOVE && !there) continue;
        for (uint32_t i = 0; i < o->j.n && !twice; i++) twice = o->j.list[i].kind != MAKE_DRAWER && o->j.list[i].kind != DROP_DRAWER && same_name(o->j.list[i].path, path);
        if (twice) return fail("The script changes a file that this installer changes already", path);
        if (a->kind == DO_REMOVE) {
            if (there == IS_DRAWER && !wants_backup(o->p, path)) return fail("The script can't remove a drawer without backups", path);
            uint32_t at = o->j.n;
            put_away(o, MOVE_AWAY, path, 1);
            if (!o->j.bad) o->j.list[at].late = 1;
            o->removed++;
        } else if (a->kind == DO_EDIT) {
            int problem;
            char *old = there == IS_FILE ? read_text(path, &problem) : NULL;
            Text t = {0};
            if (!old) return fail("This file can't be read as a text", path);
            text_add(&t, "%s", a->b);
            if (!t.bad && strcmp(old, t.s)) {
                tell("This file is changed: %s", path);
                if (!a->needed) lines_added(&o->record, path, old, t.s);
                plan_text(o, path, &t, 1);
            }
            if (t.bad) o->j.bad = 1;
            text_free(&t);
            free(old);
        } else {
            if (there == IS_DRAWER) return fail("There is a drawer with the name of a file", path);
            if (look(a->b, NULL) != IS_FILE || !hash_file(a->b, a_sha)) return fail("Could not read", a->b);
            if (is_download(a->b)) {                             /* so uninstalling can say that it stays */
                char h[65];
                hex(a_sha, h);
                text_add(&o->record, "shared %s %s\n", h, a->a);
            } else if (!within_drawer(o, path)) {                /* the user is asked about it, if it wasn't there before */
                int ours = !there;
                char h[65];
                for (uint32_t i = 0; i < o->old.ncopied && !ours; i++) ours = same_name(o->old.copied[i] + 65, path);
                hex(a_sha, h);
                if (ours) text_add(&o->record, "copied %s %s\n", h, path);
            }
            if (there && hash_file(path, b_sha) && !memcmp(a_sha, b_sha, 32)) continue;
            struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, a->b, TAG_DONE);
            uint64_t size = x ? (uint64_t)x->FileSize : 0;
            const char *full = x ? check_space(path, (uint64_t)x->FileSize + (64 << 10)) : NULL;
            if (x) IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
            if (full) return full;
            Transfer *l = realloc(o->transfers, (o->ntransfers + 1) * sizeof *l);
            if (!l) return NO_MEMORY;
            o->transfers = l;
            l[o->ntransfers] = (Transfer){strdup(a->b), strdup(path), there != 0, size};
            if (!l[o->ntransfers].from || !l[o->ntransfers].to) o->j.bad = 1;
            o->ntransfers++;
            o->bytes += size;
            plan_drawers(&o->j, path);
            if (there) { put_away(o, MOVE_AWAY, path, 1); o->replaced++; } else { journal_add(&o->j, MAKE_FILE, path); o->fresh++; }
        }
    }
    IDOS->SetIoErr(0);
    return NULL;
}

/* Does the package have this, in any component? */
static int names_it(const Package *p, const char *name)
{
    for (uint32_t i = 0; i < p->nfiles; i++) if (same_name(p->files[i].name, name)) return 1;
    for (uint32_t i = 0; i < p->nactions; i++) if (written_name(&p->actions[i]) && same_name(written_name(&p->actions[i]), name)) return 1;
    return 0;
}
/* Is this shared file in the new record already? */
static int in_record(const Job *o, const char *name)
{
    char line[PATHLEN];
    for (const char *s = o->record.s; s && *s; s += strcspn(s, "\n") + 1) {
        if (strncmp(s, "shared ", 7) && strncmp(s, "found ", 6) && strncmp(s, "copied ", 7)) continue;
        strlcpy(line, strchr(s, ' ') + 1, sizeof line);
        line[strcspn(line, "\n")] = 0;
        if (strlen(line) > 65 && same_name(line + 65, name)) return 1;
    }
    return 0;
}

const char *job_install(Job *o, Package *p, const char *to, const uint8_t *selected, int how)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    char h[65], there[65];
    const char *err;
    int n;
    memset(o, 0, sizeof *o);
    o->p = p;
    o->selected = selected;
    o->fill = (Fill){o->drawer, form_value};
    if ((err = check_requirements(p))) return err;
    o->todo = calloc(p->nfiles + 1, 1); o->ready = calloc(p->nfiles + 1, sizeof *o->ready); o->swap = calloc(p->nfiles + 1, sizeof *o->swap);
    o->mend_bits = calloc(p->nfiles + 1, 1);
    if (!o->todo || !o->mend_bits || !o->ready || !o->swap) return NO_MEMORY;
    record_path(p->id, o->record_file, sizeof o->record_file);
    int had = record_read(p->id, &o->old);
    IDOS->SetIoErr(0);
    if (had < 0) return record_bad(had, p->id);
    static char home[PATHLEN], why[PATHLEN + 400];
    int known = !had && find_home(p, home);
    if (*p->place && !had) {
        static char given[PATHLEN];
        if (strlcpy(home, p->place, sizeof home) >= sizeof home || !IDOS->AddPart(home, p->drawer, sizeof home)) return LONG_NAME;
        if (to && (!full_path(to, given, sizeof given) || !full_path(home, why, PATHLEN) || !same_name(given, why))) return fail("It can only be installed here", home);
        to = NULL;
        known = 1;
    }
    if (!to && known) to = home;
    int moved = had && !*p->place && !look(o->old.drawer, NULL);
    IDOS->SetIoErr(0);
    if (moved && !to && moved_find(&o->old, home)) return fail("Its drawer isn't where it was. To update it in its new place, add TO and this drawer", home);
    if (!to && !had) {
        static Found found[MOST_FOUND];
        const int n = earlier_find(p, found);
        if (n == 1 && how & ONLY_UPDATE) to = found[0].drawer;
        else if (n) return fail("An installation was found that may be an earlier version. To update it, add TO and this drawer", found[0].drawer);
    }
    static const char none[] = "Nothing was changed, because this program isn't installed yet, and UPDATE only updates.";
    if (!to && !had) return how & ONLY_UPDATE ? none : NO_PLACE;
    if (to && !full_path(to, o->drawer, sizeof o->drawer)) return fail("This drawer can't be used", to);
    for (const char *c = o->drawer; *c; c++)                     /* plans and records are lines of text */
        if ((unsigned char)*c < 32) return "The name of this drawer has a character that can't be used.";
    IDOS->SetIoErr(0);
    if (had) {
        char v[256];
        if (to && moved && !same_name(o->drawer, o->old.drawer) && (moved_in(&o->old, o->drawer) || (volume_of(o->old.drawer, v, sizeof v) && look(v, NULL)))) {
            tell("Its drawer isn't there any more: %s", o->old.drawer);
            if (!record_move(&o->old, o->drawer)) return NO_MEMORY;
        }
        IDOS->SetIoErr(0);
        if (to && !same_name(o->drawer, o->old.drawer))
            return fail(o->old.by_hand ? "It is already installed somewhere else. Delete that first" : "It is already installed somewhere else. Uninstall that first", o->old.drawer);
        strlcpy(o->drawer, o->old.drawer, sizeof o->drawer);
        if (version_compare(o->old.version, p->version) > 0 && !(how & OLDER_TOO)) return IS_OLDER;
    }
    if (!had && (o->takes = earlier_in(p, o->drawer, o->earlier))) {
        if (earlier_is_newer(p, o->earlier) && !(how & OLDER_TOO)) return IS_OLDER;
        before_only = 1;
        if (*o->earlier) tell("Version %s is in this drawer, and is updated.", o->earlier);
        else tell("An earlier version is in this drawer, and is updated.");
        before_only = 0;
        if (!(p->flags & ASK_BACKUPS)) tell("A copy of each file that is replaced stays beside it, with .bak and the date in its name.");
    }
    if (!had && !o->takes && how & ONLY_UPDATE) return none;
    if (*p->home_id && !had) {                                   /* it is of no use anywhere else */
        const char *is = known && !same_name(o->drawer, home) ? home : NULL;
        if (!is && (!place(path, o->drawer, p->home_file) || look(path, NULL) != IS_FILE)) is = "";
        IDOS->SetIoErr(0);
        if (is && *is) snprintf(why, sizeof why, translate("It has to be installed in the drawer of %.100s: %s"), p->home_name, is);
        else if (is) snprintf(why, sizeof why, translate("%.100s is not in this drawer: %s\nInstall it first, or choose the drawer that it is in."), p->home_name, o->drawer);
        if (is) return why;
    }
    int same = had && !version_compare(o->old.version, p->version), mend = how & REPAIR_IT;
    if (mend && !same) return "Only the installer of the version that is installed can repair it.";
    package_drop_added(p);
    if ((err = script_call("plan", o->drawer))) return err;
    if ((err = download_plan(p))) return err;
    for (uint32_t i = 0; i < p->nactions; i++) {                 /* new names for settings are a conversion too */
        const Action *a = &p->actions[i];
        int problem;
        if (a->kind != DO_NAMES || !is_chosen(selected, a->component) || is_converted(p, a->a)) continue;
        if (!place(path, o->drawer, a->a) || look(path, NULL) != IS_FILE) continue;
        char *was = read_text(path, &problem), *now = was ? names_convert(was, a->b) : NULL;
        int ok = !now || package_add(p, DO_CONVERT, a->a, now);
        free(was); free(now);
        if (!ok) return NO_MEMORY;
    }
    record_start(&o->record, p->name, p->version, o->drawer);
    for (uint32_t i = 0; i < p->ncomponents; i++) text_add(&o->record, "part %d %s\n", selected[i] != 0, p->components[i].id);
    if (*p->home_id) text_add(&o->record, "home %s\n", p->home_id);
    if (p->flags & PERMANENT) text_add(&o->record, "permanent yes\n");
    if (p->flags & BY_HAND) text_add(&o->record, "byhand yes\n");
    form_record(&o->record);
    if ((err = choices_place(p, selected, o->drawer))) return err;
    choices_record(p, selected, &o->record);

    for (uint32_t i = 0; i < p->nfiles; i++) {
        const File *f = &p->files[i];
        if (!is_chosen(selected, f->component)) {
            if (f->component != f->part && is_chosen(selected, f->part)) {      /* is there no version of it at all? */
                uint32_t k = 0, first = p->nfiles;
                for (; k < p->nfiles && !(same_name(p->files[k].packed, f->packed) && p->files[k].component == p->files[k].part); k++)
                    if (first == p->nfiles && same_name(p->files[k].packed, f->packed)) first = k;
                if (k == p->nfiles && first == i) tell("Not for this Amiga, so it is left out: %s", f->name);
            }
            continue;
        }
        if (stopped()) return STOPPED;
        if (is_converted(p, f->name)) continue;                  /* the script has the new contents */
        if (!strcmp(f->name, OWN_ICON) && o->drawer[strlen(o->drawer) - 1] == ':') continue;
        if (!place(path, o->drawer, f->name)) return LONG_NAME;
        int shared = !f->placed && strchr(f->name, ':') != NULL, ours = 0;
        const char *put = NULL;                                  /* the checksum of what this package put there last time */
        for (uint32_t k = 0; shared && k < o->old.nshared; k++) if (same_name(o->old.shared[k] + 65, f->name)) { ours = 1; put = o->old.shared[k]; }
        const Had *was = had ? record_find(&o->old, f->name) : NULL;
        int own = !shared && is_settings(p, f->name);            /* the user's from now on */
        IDOS->SetIoErr(0);
        hex(f->sha, h);
        if ((n = look(path, NULL)) == NOTHING) {
            plan_drawers(&o->j, path);
            journal_add(&o->j, MAKE_FILE, path);
            o->todo[i] = IS_NEW; o->fresh++;
        } else if (n == IS_DRAWER) { IDOS->SetIoErr(0); return fail("There is a drawer with the name of a file", path); }
        else if (!hash_file(path, sha)) {                        /* a damaged disk, perhaps */
            o->unreadable = same && was && !shared;
            if (!mend || own || !o->unreadable) { o->changed += o->unreadable; return fail("Could not read", path); }
            plan_replace(o, i, path, 0); o->mended++;
            tell("Not as it was installed, so it is replaced: %s", path);
        }
        else if (!memcmp(sha, f->sha, 32)) {                     /* the same file; not ours if it was there first, unless the package takes over */
            uint32_t bits = f->protection;
            look(path, &bits);
            o->mend_bits[i] = !own && (bits & 0xff) != f->protection;
            if (!was && !ours && !own && (shared || (f->replace != REPLACE_ALWAYS && !(o->takes && !f->placed && !is_icon(f->name))))) {
                if (shared) text_add(&o->record, "found %s %s\n", h, f->name);     /* only to ask about it when uninstalling */
                continue;
            }
        }
        else if (shared) {
            hex(sha, there);
            if (plan_shared_file(o, f, path, sha)) { plan_replace(o, i, path, !put || strncmp(put, there, 64)); o->replaced++; }
            else if (!ours) continue;
        }
        else if (!was && !own && o->takes && !f->placed && !is_icon(f->name)) { plan_replace(o, i, path, KEEP_IT); o->replaced++; }
        else if (!was && !own && f->replace == REPLACE_ALWAYS) { plan_replace(o, i, path, 1); o->replaced++; }
        else if (!was && !own && f->replace == REPLACE_NEVER) { kept(path); continue; }
        else if (!was && is_icon(f->name)) continue;              /* it stays the user's */
        else if (!was && own) kept(path);                         /* from an earlier installation */
        else if (!was) { IDOS->SetIoErr(0); return fail("This file exists and doesn't belong to an earlier version, so nothing was changed", path); }
        else if (!memcmp(sha, was->sha, 32)) { plan_replace(o, i, path, 0); o->replaced++; }
        else if (is_icon(f->name)) hex(was->sha, h);
        else if (mend && !own) { plan_replace(o, i, path, 0); o->mended++; tell("Not as it was installed, so it is replaced: %s", path); }
        else { hex(was->sha, h); kept(path); o->changed += same && !own; }
        if (o->todo[i]) o->bytes += f->size;
        text_add(&o->record, "%s %s %s\n", shared ? "shared" : own ? "written" : "file", h, f->name);
    }
    if ((err = plan_actions(o, had, how))) return err;
    for (uint32_t i = 0; i < o->old.nfiles; i++) {               /* files that are no longer wanted */
        uint32_t k = 0;
        while (k < p->nfiles && !(is_chosen(selected, p->files[k].component) && same_name(p->files[k].name, o->old.files[i].name))) k++;
        uint32_t v = 0;                                          /* or Alpaca writes it itself? */
        while (v < p->nactions && !(written_name(&p->actions[v]) && wanted(o, &p->actions[v]) && same_name(written_name(&p->actions[v]), o->old.files[i].name))) v++;
        if (k < p->nfiles || v < p->nactions || !place(path, o->drawer, o->old.files[i].name) || look(path, NULL) != IS_FILE) continue;
        if (stays_ours(o, &o->old.files[i])) continue;
        const int said = record_choice(&o->old, o->old.files[i].name);
        if (said >= 0 && o->old.choices[said].what != 'r' && !names_it(p, o->old.files[i].name)) {      /* a new version doesn't have it any more. Uninstalling still asks */
            hex(o->old.files[i].sha, h);
            text_add(&o->record, "%s %s %s\n", o->old.files[i].written ? "written" : "file", h, o->old.files[i].name);
            keep_choice(o, said);
            continue;
        }
        if (hash_file(path, sha) && (is_icon(path) || !memcmp(sha, o->old.files[i].sha, 32))) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
        else kept(path);
    }
    if ((had || o->takes) && (err = plan_old_files(o))) return err;
    if ((err = plan_entries(o))) return err;
    if ((err = plan_others(o))) return err;
    if ((err = keep_added(o))) return err;
    for (uint32_t i = 0; i < o->old.ncopied; i++)
        if (!in_record(o, o->old.copied[i] + 65) && look(o->old.copied[i] + 65, NULL) == IS_FILE) text_add(&o->record, "copied %s\n", o->old.copied[i]);
    for (uint32_t i = 0; i < o->old.nshared; i++) {              /* what an earlier installation downloaded */
        const char *name = o->old.shared[i] + 65;
        int is = 0, now = 0;
        for (uint32_t k = 0; k < p->nactions; k++) {
            const Action *a = &p->actions[k];
            if (a->kind == DO_FETCH && same_name(IDOS->FilePart(a->a), IDOS->FilePart(name))) is = 1;
            if (a->kind == DO_COPY && same_name(a->a, name)) now = 1;
        }
        if (is && !now && look(name, NULL) == IS_FILE) text_add(&o->record, "shared %s\n", o->old.shared[i]);
        IDOS->SetIoErr(0);
    }
    for (uint32_t i = 0; i < o->old.nchoices; i++) {             /* shared files that this version doesn't have stay, and so does the question */
        const char *name = o->old.choices[i].key;
        const int k = o->old.choices[i].what == 'x' ? -1 : record_shared(&o->old, name);
        if (k < 0 || in_record(o, name) || look(name, NULL) != IS_FILE) continue;
        if ((uint32_t)k < o->old.nshared) text_add(&o->record, "shared %s\n", o->old.shared[k]);
        else text_add(&o->record, "found %s\n", o->old.found[(uint32_t)k - o->old.nshared]);
        keep_choice(o, (int)i);
    }
    for (uint32_t i = 0; p->flags & BY_HAND && i < o->old.nshared; i++)     /* nobody will be asked about them, so the last page names them */
        if (!in_record(o, o->old.shared[i] + 65) && look(o->old.shared[i] + 65, NULL) == IS_FILE) text_add(&o->record, "shared %s\n", o->old.shared[i]);
    IDOS->SetIoErr(0);
    for (uint32_t i = 0; i < p->nactions; i++) {
        const Action *a = &p->actions[i];
        Text key = {0};
        if (a->kind != DO_CHOICE || !wanted(o, a)) continue;
        fill_in(&key, a, &o->fill);
        if (key.bad) o->j.bad = 1; else text_add(&o->record, "choice %c\t%s\t%s\n", *key.s, translate(a->a), key.s + 1);
        text_free(&key);
    }
    restart_plan(o);
    if (o->uninstall_restart) text_add(&o->record, "restart %s\n", o->uninstall_restart == RESTART_COLD ? "cold" : "warm");
    for (uint32_t i = o->old.ndrawers; i-- > 0;) if (!is_wanted_drawer(o, o->old.drawers[i])) journal_add(&o->j, DROP_DRAWER, o->old.drawers[i]); /* if they are empty now */
    for (uint32_t i = 0; i < o->old.ndrawers; i++) text_add(&o->record, "made %s\n", o->old.drawers[i]);
    for (uint32_t i = 0; i < o->j.n; i++)
        if (o->j.list[i].kind == MAKE_DRAWER) text_add(&o->record, "made %s\n", o->j.list[i].path);
    plan_drawers(&o->j, SHARED);
    plan_drawers(&o->j, o->record_file);
    if (!(p->flags & BY_HAND) && (err = plan_shared(p, &o->j, &o->runtime))) return err;
    if (p->flags & BY_HAND && had && !o->old.by_hand && record_count() == 1 && look(SHARED, NULL)) journal_add(&o->j, MOVE_AWAY, SHARED);   /* only the version before this one needed it */
    journal_add(&o->j, look(o->record_file, NULL) ? MOVE_AWAY : MAKE_FILE, o->record_file);
    if (o->j.bad || o->record.bad) return NO_MEMORY;
    IDOS->SetIoErr(0);
    if (o->ncopies) tell("The files that are replaced are kept in: %s", o->keep_in);
    return check_volumes(o);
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
    if (had < 0) return record_bad(had, id);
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

enum { REMOVE_LEFTOVER = COPY_SETTINGS + 1 };                   /* for plan_settings(): without the lists for the user's own files */
/* One of the user's own files. In a copy it has the name it had in the drawer, or for example ENVARC/name. */
static const char *plan_settings_file(Job *o, int how, const char *path, const char *name)
{
    char to[PATHLEN], flat[PATHLEN];
    o->nsettings++;
    if (o->whole && how != REMOVE_LEFTOVER && !strchr(name, ':')) { o->ninside++; if (how == KEEP_SETTINGS) how = REMOVE_SETTINGS; }
    if (how == KEEP_SETTINGS) return NULL;
    if (how == REMOVE_LEFTOVER) for (uint32_t i = 0; i < o->j.n; i++) if (o->j.list[i].kind == MOVE_AWAY && same_name(o->j.list[i].path, path)) return NULL;
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, path, TAG_DONE);
    uint64_t size = x ? x->FileSize : 0;
    if (!x) return fail("Could not read", path);
    IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    o->settings_size += size;
    if (how == COPY_SETTINGS) {
        const char *colon = strchr(name, ':');
        if (snprintf(flat, sizeof flat, "%.*s%s%s", colon ? (int)(colon - name) : 0, name, colon ? "/" : "", colon ? colon + 1 : name) >= (int)sizeof flat) return LONG_NAME;
        if (strlcpy(to, o->copy_to, sizeof to) >= sizeof to || !IDOS->AddPart(to, flat, sizeof to)) return LONG_NAME;
        Copy *l = realloc(o->copies, (o->ncopies + 1) * sizeof *l);
        if (!l) return NO_MEMORY;
        o->copies = l;
        plan_drawers(&o->j, to);
        l[o->ncopies].to = o->j.n; journal_add(&o->j, MAKE_FILE, to);
        l[o->ncopies].from = o->j.n;
        l[o->ncopies++].size = size;
    }
    journal_add(&o->j, MOVE_AWAY, path);
    return o->j.bad ? NO_MEMORY : NULL;
}

/* A file, or a drawer with everything in it. Links are left alone, since they lead to something else. */
static const char *plan_settings(Job *o, int how, const char *path, const char *name, int depth)
{
    const char *err = NULL;
    int kind = look(path, NULL);
    if (kind == NOTHING) return NULL;
    if (kind == IS_FILE) return plan_settings_file(o, how, path, name);
    if (depth > 30) return LONG_NAME;
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    if (!d) return fail("Could not read", path);
    struct ExamineData *x;
    Text names = {0};                                            /* first all of them, so the drawer isn't kept open */
    while ((x = IDOS->ExamineDir(d))) {
        for (const char *c = x->Name; *c; c++) if ((unsigned char)*c < 32 && !err) err = fail("The name of this file has a character that can't be used", path);
        if (!EXD_IS_LINK(x)) text_add(&names, "%s\n", x->Name);
        else if (!o->whole || strchr(name, ':')) tell("This is a link, so it stays: %s/%s", path, x->Name);      /* or see sweep() */
    }
    if (!err && IDOS->IoErr() != ERROR_NO_MORE_ENTRIES) err = fail("Could not read", path);
    IDOS->ReleaseDirContext(d);
    if (names.bad) err = NO_MEMORY;
    for (char *s = names.s, *next; !err && s && *s; s = next) {
        char *p = malloc(PATHLEN), *n = malloc(PATHLEN);
        next = s + strcspn(s, "\n");
        *next++ = 0;
        if (stopped()) err = STOPPED;
        else if (!p || !n) err = NO_MEMORY;
        else if (strlcpy(p, path, PATHLEN) >= PATHLEN || !IDOS->AddPart(p, s, PATHLEN) || snprintf(n, PATHLEN, "%s/%s", name, s) >= PATHLEN) err = LONG_NAME;
        else err = plan_settings(o, how, p, n, depth + 1);
        free(p); free(n);
    }
    text_free(&names);
    if (!err && how != KEEP_SETTINGS) journal_add(&o->j, DROP_DRAWER, path);
    return err;
}

/* Does this name lead to another place? path is where it should be, and exists. */
static int leads_away(const char *drawer, const char *name, const char *path)
{
    char here[PATHLEN], real[PATHLEN];
    const char *rest = strchr(name, ':');
    if (!full_path(rest ? "ENVARC:" : drawer, here, sizeof here) || !IDOS->AddPart(here, rest ? rest + 1 : name, sizeof here) || !full_path(path, real, sizeof real)) return 1;
    return !same_name(here, real);
}

/* A new drawer that none of what is removed is around. */
static const char *check_copy(Job *o, const char *to)
{
    static char path[PATHLEN];
    if (!full_path(to, o->copy_to, sizeof o->copy_to)) return fail("This drawer can't be used", to);
    for (const char *c = o->copy_to; *c; c++) if ((unsigned char)*c < 32) return "The name of this drawer has a character that can't be used.";
    IDOS->SetIoErr(0);
    if (look(o->copy_to, NULL)) return fail("The copy needs a new drawer, and this exists already", o->copy_to);
    IDOS->SetIoErr(0);
    int bad = covers(o->drawer, o->copy_to);
    for (uint32_t i = 0; i < o->old.nsettings && !bad; i++) bad = place(path, o->drawer, o->old.settings[i]) && covers(path, o->copy_to);
    return bad ? fail("The copy can't be in the drawer that is uninstalled", o->copy_to) : NULL;
}

/* What an entry or a line is called, for the user. */
static void thing_name(Text *t, const char *key)
{
    if (start_key(key) >= 0) { text_add(t, translate("\"%s\" in %s"), key + 5, start_files[start_key(key)]); return; }
    const char *name = strchr(key, '\t');
    if (!name) { text_add(t, "%s", key); return; }
    char only[100];
    snprintf(only, sizeof only, "%.*s", (int)strcspn(name + 1, "\t"), name + 1);
    text_add(t, translate(*key == 'm' ? "\"%s\" in Workbench's context menu" : *key == 'd' ? "\"%s\" in AmiDock" : *key == 'a' ? "\"%s\" in SYS:Prefs/WBStartup" : "\"%s\" in SYS:Prefs/URL"), only);
}

/* What a program without an uninstaller has outside its drawer, for the user who deletes it by hand. A line for each. */
int by_hand_list(const Record *r, Text *t)
{
    int n = 0;
#define WHY(thing) do { int c = record_choice(r, thing); if (c >= 0 && *r->choices[c].reason) text_add(t, " (%s)", r->choices[c].reason); text_add(t, "\n"); } while (0)
    for (uint32_t i = 0; i < r->nshared; i++, n++) { text_add(t, "%s", r->shared[i] + 65); WHY(r->shared[i] + 65); }
    for (uint32_t i = 0; i < r->nfiles; i++) if (strchr(r->files[i].name, ':')) { text_add(t, "%s", r->files[i].name); WHY(r->files[i].name); n++; }
    for (uint32_t i = 0; i < r->nsettings; i++) if (strchr(r->settings[i], ':') && !record_find(r, r->settings[i])) { text_add(t, "%s\n", r->settings[i]); n++; }
    for (uint32_t i = 0; i < r->nowns; i++, n++) text_add(t, "%s\n", strchr(r->owns[i], ' ') + 1);
    for (uint32_t i = 0; i < r->nadded; i++) {
        uint32_t k = 0;
        while (k < i && strcmp(r->added[k].path, r->added[i].path)) k++;
        if (k < i) continue;
        text_add(t, translate("the installer's changes in %s"), r->added[i].path); text_add(t, "\n"); n++;
    }
    for (int i = 0; i < START_FILES; i++) if (r->starts[i]) { text_add(t, translate("the lines from ;BEGIN %s to ;END %s in %s"), r->starts[i], r->starts[i], start_files[i]); text_add(t, "\n"); n++; }
    for (uint32_t i = 0; i < r->nentries; i++, n++) {
        thing_name(t, r->entries[i]);
        WHY(r->entries[i]);
    }
    for (uint32_t i = 0; i < r->nchoices; i++) {
        const Choice *c = &r->choices[i];
        if (c->what != 'x' || !look(c->key, NULL)) continue;
        text_add(t, *c->reason ? "%s (%s)\n" : "%s\n", c->key, c->reason);
        n++;
    }
    IDOS->SetIoErr(0);
#undef WHY
    return n;
}
static const char *say_by_hand(const Record *r)
{
    static char why[PATHLEN + 3000];
    Text t = {0};
    int n = by_hand_list(r, &t);
    if (t.bad) { text_free(&t); return NO_MEMORY; }
    size_t k = snprintf(why, sizeof why, translate("This program has no uninstaller. To remove it, delete its drawer: %.1000s"), r->drawer);
    if (n) snprintf(why + k, sizeof why - k, "\n%s\n%.2500s", translate("It also has these outside its drawer. Other programs may use the files too:"), t.s);
    text_free(&t);
    return why;
}

/* AmigaOS writes a file with the name of each program that was started, and in it the drawer it was started from. It is only
   ours if both are right: another program can have the same name. Its drawer begins with a device, such as DH0:, and ours with
   a volume. full_path() gives the volume for both, as long as the drawer is there. */
static int names_drawer(const char *file, const char *drawer)
{
    char is[PATHLEN], want[PATHLEN];
    size_t n = 0;
    char *s = look(file, NULL) == IS_FILE ? read_bytes(file, &n) : NULL;
    int ours = 0;
    if (s && n && n < PATHLEN) {
        s[strcspn(s, "\r\n")] = 0;
        ours = look(s, NULL) == IS_DRAWER && full_path(s, is, sizeof is) && full_path(drawer, want, sizeof want) && same_name(is, want);
    }
    free(s);
    return ours;
}
static void plan_appdirs(Job *o)
{
    char drawer[PATHLEN], name[PATHLEN], path[PATHLEN];
    const uint32_t n = o->j.n;                                   /* only what is removed so far */
    for (uint32_t i = 0; i < n && !o->j.bad; i++) {
        if (o->j.list[i].kind != MOVE_AWAY || strlcpy(drawer, o->j.list[i].path, sizeof drawer) >= sizeof drawer) continue;
        strlcpy(name, IDOS->FilePart(drawer), sizeof name);
        if (!*name || is_icon(name)) continue;
        *IDOS->PathPart(drawer) = 0;
        snprintf(path, sizeof path, "ENVARC:AppDir/%.200s", name);
        if (names_drawer(path, drawer)) journal_add(&o->j, MOVE_AWAY, path);
        snprintf(path, sizeof path, "ENV:AppDir/%.200s", name);
        if (names_drawer(path, drawer)) text_add(&o->appdirs, "%s\n", name);
    }
    if (o->appdirs.bad) o->j.bad = 1;
    IDOS->SetIoErr(0);
}

/* Records of programs that the user has deleted by hand. */
static Job *forget_in;
static void forget_one(const char *id, const Record *r)
{
    char path[256];
    if (!r || !record_gone(r)) return;
    record_path(id, path, sizeof path);
    if (!same_name(path, forget_in->record_file)) journal_add(&forget_in->j, MOVE_AWAY, path);
}

/* The packages that are in the drawer of this one. */
static struct { const char *id; Text names; } home_of;
static void add_part(const char *id, const Record *r)
{
    (void)id;
    if (r && r->home && !r->by_hand && !strcmp(r->home, home_of.id)) text_add(&home_of.names, "%s%s", home_of.names.len ? ", " : "", r->name);
}

static struct { const char *id, *path; Text *names; int around; } user_of;    /* around: path may be a drawer that something of it is in */
static void add_user(const char *id, const Record *r)
{
    int uses = 0;
    if (!r || !strcmp(id, user_of.id)) return;
    for (uint32_t i = 0; i < r->nshared && !uses; i++) uses = same_name(r->shared[i] + 65, user_of.path);
    for (uint32_t i = 0; i < r->nfound && !uses; i++) uses = same_name(r->found[i] + 65, user_of.path);
    if (user_of.around && !uses) {
        char full[PATHLEN];
        uses = covers(user_of.path, r->drawer) || covers(r->drawer, user_of.path) || (full_path(user_of.path, full, sizeof full) && (covers(full, r->drawer) || covers(r->drawer, full)));
        for (uint32_t i = 0; i < r->nshared && !uses; i++) uses = covers(user_of.path, r->shared[i] + 65);
        for (uint32_t i = 0; i < r->nfiles && !uses; i++) uses = covers(user_of.path, r->files[i].name);
        for (uint32_t i = 0; i < r->nsettings && !uses; i++) uses = covers(user_of.path, r->settings[i]) || covers(r->settings[i], user_of.path);
    }
    if (uses) text_add(user_of.names, "%s%s", user_of.names->len ? ", " : "", r->name);
}

static int for_kickstart(const char *path)                       /* the Amiga may not start without it */
{
    char part[15];
    strlcpy(part, path, sizeof part);
    return same_name(part, "SYS:Kickstart/");
}

const uint8_t REMOVE_SHARED[1];
int job_shared(const Job *o, const char *id, uint32_t i, Shared *s)
{
    const Record *r = &o->old;
    uint8_t was[32], sha[32];
    const char *line = i < r->nshared ? r->shared[i] : r->found[i - r->nshared];
    memset(s, 0, sizeof *s);
    s->path = line + 65;
    int there = look(s->path, NULL) == IS_FILE;
    IDOS->SetIoErr(0);
    if (!there || for_kickstart(s->path)) return 0;
    s->before = i >= r->nshared;
    s->changed = !unhex(line, was) || !hash_file(s->path, sha) || memcmp(was, sha, 32) != 0;
    user_of.id = id; user_of.path = s->path; user_of.names = &s->others; user_of.around = 0;
    record_each(add_user);
    IDOS->SetIoErr(0);
    return 1;
}

/* How many files are in this drawer. */
static uint32_t count_files(const char *path, int depth)
{
    uint32_t n = 0;
    struct ExamineData *x;
    APTR d = depth > 30 ? NULL : IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    while (d && (x = IDOS->ExamineDir(d))) {
        char *in = EXD_IS_DIRECTORY(x) && !EXD_IS_LINK(x) ? malloc(PATHLEN) : NULL;
        if (in && strlcpy(in, path, PATHLEN) < PATHLEN && IDOS->AddPart(in, x->Name, PATHLEN)) n += count_files(in, depth + 1);
        else if (!EXD_IS_DIRECTORY(x)) n++;
        free(in);
    }
    if (d) IDOS->ReleaseDirContext(d);
    IDOS->SetIoErr(0);
    return n;
}
/* The file with this kind of entry, as a text. */
static int entry_is_there(const Record *r, const char *key)
{
    static char line[PATHLEN + 200], file[120];
    int found = 0;
    for (uint32_t i = 0; i < r->nentries && !found; i++) {
        if (!same_key(key, r->entries[i])) continue;
        for (int kind = IN_MENU; kind <= IN_START && !found; kind++) {
            Entry e;
            int problem;
            if (!old_entry(r->entries[i], kind, NULL, line, sizeof line, &e)) continue;
            entry_file(file, sizeof file, "ENVARC:", kind, e.submenu);
            char *text = read_entries(file, kind, &problem);
            found = text && entry_there(kind, text, &e);
            free(text);
        }
    }
    IDOS->SetIoErr(0);
    return found;
}
static void startup_block(const Record *r, int file, Text *lines)
{
    int problem;
    char *old = r->starts[file] ? read_text(start_files[file], &problem) : NULL;
    if (old) block_lines(lines, old, r->starts[file]);
    free(old);
    IDOS->SetIoErr(0);
}
static int has_line(const char *lines, const char *line)
{
    const size_t n = strlen(line);
    for (const char *s = lines; s && *s; s += strcspn(s, "\n") + 1) if (!strncmp(s, line, n) && s[n] == '\n') return 1;
    return 0;
}

int job_choice(const Job *o, const char *id, uint32_t i, Asked *a)
{
    const Record *r = &o->old;
    const Choice *c = &r->choices[i];
    const int shared = c->what == 'x' ? -1 : record_shared(r, c->key);
    memset(a, 0, sizeof *a);
    a->what = c->what; a->reason = c->reason; a->question = job_question(r, i);
    thing_name(&a->name, c->key);
    if (c->what == 'x') {
        const int is = look(c->key, NULL);
        IDOS->SetIoErr(0);
        if (!is || for_kickstart(c->key)) return 0;
        if (is == IS_DRAWER) text_add(&a->name, translate(" (files: %lu)"), (unsigned long)count_files(c->key, 0));
        user_of.id = id; user_of.path = c->key; user_of.names = &a->others; user_of.around = 1;
        record_each(add_user);
        IDOS->SetIoErr(0);
        return 1;
    }
    if (shared >= 0) {
        Shared s;
        if (!job_shared(o, id, (uint32_t)shared, &s)) return 0;
        a->before = s.before; a->changed = s.changed; a->others = s.others;
        return 1;
    }
    if (start_key(c->key) >= 0) {
        Text lines = {0};
        startup_block(r, start_key(c->key), &lines);
        const int is = !lines.bad && has_line(lines.s, c->key + 5);
        text_free(&lines);
        return is;
    }
    if (strchr(c->key, '\t')) return entry_is_there(r, c->key);
    const int is = record_find(r, c->key) && look(c->key, NULL) == IS_FILE;
    IDOS->SetIoErr(0);
    return is;
}

static int line_file;
static int line_stays(const char *line, const void *of)
{
    char key[PATHLEN + 8];
    snprintf(key, sizeof key, "%s%s", start_keys[line_file], line);
    return stays(of, key);
}

const char *job_picks(const char *id, const char *list, uint8_t **picks)
{
    static const char wrong[] = "REMOVE needs numbers with commas between them, or ALL. UNINSTALL with DRYRUN shows them.";
    Job o = {0};
    const char *err = NULL;
    if (record_read(id, &o.old) != 1) { IDOS->SetIoErr(0); return NULL; }      /* job_uninstall() says why */
    const int all = same_name(list, "ALL");
    uint32_t n = 0;
    if (!(*picks = calloc(o.old.nchoices + 1, 1))) err = NO_MEMORY;
    for (uint32_t i = 0; !err && all && i < o.old.nchoices; i++) {
        Asked a;
        (*picks)[i] = job_question(&o.old, i) && job_choice(&o, id, i, &a) && !a.before && !a.changed && !a.others.len;
        if (job_question(&o.old, i)) { text_free(&a.name); text_free(&a.others); }
    }
    for (const char *s = list; !err && !all && *s;) {
        char *end;
        const unsigned long want = strtoul(s, &end, 10);
        uint32_t i = 0;
        for (n = 0; i < o.old.nchoices && !(job_question(&o.old, i) && ++n == want); i++) ;
        if (end == s || !want || i == o.old.nchoices || (*end && *end != ',')) { err = wrong; break; }
        (*picks)[i] = 1;
        s = end + (*end == ',');
    }
    if (!err && !all && !*list) err = wrong;
    record_free(&o.old);
    IDOS->SetIoErr(0);
    return err;
}

/* Something that Alpaca didn't install, and that the user wants removed. */
static const char *plan_leftover(Job *o, const char *key)
{
    char path[PATHLEN], real[PATHLEN], icon[PATHLEN];
    const int is = look(key, NULL);
    if (!is || for_kickstart(key)) { IDOS->SetIoErr(0); return NULL; }
    if (!full_path(key, real, sizeof real)) return fail("Could not read", key);
    strlcpy(path, key, sizeof path);
    *IDOS->PathPart(path) = 0;
    if (!full_path(path, path, sizeof path) || !IDOS->AddPart(path, IDOS->FilePart(key), sizeof path)) return LONG_NAME;
    if (!same_name(path, real)) { tell("This is a link, so it stays: %s", key); return NULL; }
    const uint32_t first = o->j.n, before = o->nsettings;
    const uint64_t size = o->settings_size;
    const char *err = plan_settings(o, REMOVE_LEFTOVER, path, key, 0);
    if (!err && is == IS_DRAWER && snprintf(icon, sizeof icon, "%s.info", path) < (int)sizeof icon && look(icon, NULL) == IS_FILE) err = plan_settings_file(o, REMOVE_LEFTOVER, icon, key);
    o->removed += o->nsettings - before;
    o->nsettings = before; o->settings_size = size;
    for (uint32_t i = first; !err && !strncasecmp(key, "ENVARC:", 7) && i < o->j.n; i++)
        if (o->j.list[i].kind == MOVE_AWAY && covers(path, o->j.list[i].path)) text_add(&o->variables, "%s%s\n", key + 7, o->j.list[i].path + strlen(path));
    IDOS->SetIoErr(0);
    return err ? err : o->variables.bad ? NO_MEMORY : NULL;
}

/* Another program that was installed into the drawer that is uninstalled. Those with a home in it are in has_parts. */
static struct { const char *id, *path; Text names; } guests;
static void add_inside(const char *id, const Record *r)
{
    int is = 0;
    if (!r || !strcmp(id, guests.id)) return;
    is = covers(guests.path, r->drawer);
    for (uint32_t i = 0; i < r->nowns && !is; i++) is = covers(guests.path, strchr(r->owns[i], ' ') + 1);
    if (is) text_add(&guests.names, "%s%s", guests.names.len ? ", " : "", r->name);
}

/* Does the program's drawer go with everything in it? Only one that Alpaca made: another can have more in it than the program. */
static const char *check_whole(Job *o, const char *id)
{
    const Record *r = &o->old;
    char real[PATHLEN];
    int made = 0, in_it = 0;
    if (r->home || look(r->drawer, NULL) != IS_DRAWER) { IDOS->SetIoErr(0); return NULL; }
    for (uint32_t i = 0; i < r->ndrawers && !made; i++) made = same_name(r->drawers[i], r->drawer);
    for (uint32_t i = 0; i < r->nfiles && !in_it; i++) in_it = !strchr(r->files[i].name, ':');
    if (!full_path(r->drawer, real, sizeof real) || !same_name(real, r->drawer)) made = 0;
    IDOS->SetIoErr(0);
    if (!made) {
        if (in_it) tell("This drawer was there before the program, so only the program's own files are removed from it: %s", r->drawer);
        return NULL;
    }
    guests.id = id; guests.path = r->drawer; guests.names = (Text){0};
    record_each(add_inside);
    const int others = guests.names.len != 0, bad = guests.names.bad;
    if (others && !bad) tell("Other programs are in this drawer too, so only the program's own files are removed from it: %s (%s)", r->drawer, guests.names.s);
    text_free(&guests.names);
    o->whole = !others;
    return bad ? NO_MEMORY : NULL;
}

static void add_extra(Job *o, const char *path)
{
    if (++o->nextra <= 20) text_add(&o->extra, "%s\n", path);
}
/* Everything that is still in the drawer. first: how many changes were planned before, which can have some of it already.
   What a link leads to is somewhere else, so only the link goes. */
static const char *sweep(Job *o, const char *path, uint32_t first, int depth)
{
    const char *err = NULL;
    Text names = {0};
    if (stopped()) return STOPPED;
    APTR d = depth > 60 ? 0 : IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    if (!d) { tell("This can't be deleted, so it stays: %s", path); IDOS->SetIoErr(0); return NULL; }
    struct ExamineData *x;
    while ((x = IDOS->ExamineDir(d))) {
        int bad = 0;
        for (const char *c = x->Name; *c && !bad; c++) bad = (unsigned char)*c < 32;     /* it would break the plan's lines */
        if (bad) tell("This can't be deleted, so it stays: %s", path);
        else text_add(&names, "%c%s\n", EXD_IS_LINK(x) ? 'l' : EXD_IS_DIRECTORY(x) ? 'd' : 'f', x->Name);
    }
    if (IDOS->IoErr() != ERROR_NO_MORE_ENTRIES) err = fail("Could not read", path);
    IDOS->ReleaseDirContext(d);
    if (names.bad) err = NO_MEMORY;
    char *p = malloc(PATHLEN);
    if (!p) err = NO_MEMORY;
    for (char *s = names.s, *next; !err && s && *s; s = next) {
        next = s + strcspn(s, "\n");
        *next++ = 0;
        if (strlcpy(p, path, PATHLEN) >= PATHLEN || !IDOS->AddPart(p, s + 1, PATHLEN)) { tell("This can't be deleted, so it stays: %s", path); continue; }
        int planned = 0;
        if (*s == 'd') { err = sweep(o, p, first, depth + 1); continue; }
        if (*s == 'l') { journal_add(&o->j, DROP_LINK, p); continue; }
        for (uint32_t i = 0; i < first && !planned; i++) planned = o->j.list[i].kind == MOVE_AWAY && same_name(o->j.list[i].path, p);
        if (planned) continue;
        journal_add(&o->j, MOVE_AWAY, p);
        o->removed++;
        add_extra(o, p);
    }
    free(p);
    text_free(&names);
    IDOS->SetIoErr(0);
    if (!err) journal_add(&o->j, DROP_DRAWER, path);
    return err ? err : o->j.bad || o->extra.bad ? NO_MEMORY : NULL;
}
static const char *plan_whole(Job *o)
{
    char icon[PATHLEN];
    const uint32_t first = o->j.n;
    int planned = 0;
    const char *err = sweep(o, o->old.drawer, first, 0);
    if (err || snprintf(icon, sizeof icon, "%s.info", o->old.drawer) >= (int)sizeof icon || look(icon, NULL) != IS_FILE) { IDOS->SetIoErr(0); return err; }
    for (uint32_t i = 0; i < first && !planned; i++) planned = o->j.list[i].kind == MOVE_AWAY && same_name(o->j.list[i].path, icon);
    if (!planned) { journal_add(&o->j, MOVE_AWAY, icon); o->removed++; }
    return o->j.bad ? NO_MEMORY : NULL;
}

const char *job_uninstall(Job *o, const char *id, int settings, const char *copy_to, const uint8_t *remove, const uint8_t *picks)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    const char *err;
    memset(o, 0, sizeof *o);
    o->picks = picks;
    o->left = (settings & KEEP_DRAWER) != 0;
    settings &= ~KEEP_DRAWER;
    int had = record_read(id, &o->old);
    const Record *r = &o->old;
    record_path(id, o->record_file, sizeof o->record_file);
    IDOS->SetIoErr(0);
    if (!had) return fail("Alpaca has not installed this", id);
    if (had < 0) return record_bad(had, id);
    if (r->permanent) return "This can't be uninstalled, because this Amiga may need it to start.";
    strlcpy(o->drawer, r->drawer, sizeof o->drawer);
    if (r->by_hand && !record_gone(r)) return say_by_hand(r);
    if (r->by_hand) {                                            /* nothing is left but the record */
        journal_add(&o->j, MOVE_AWAY, o->record_file);
        return o->j.bad ? NO_MEMORY : NULL;
    }
    o->restart = restart_here(r->restart);
    home_of.id = id; home_of.names = (Text){0};
    record_each(add_part);
    o->has_parts = home_of.names.len != 0;
    if (!look(o->drawer, NULL) && moved_find(r, path)) tell("Its drawer isn't where it was. It seems to be here now, and stays: %s", path);
    if (o->has_parts) snprintf(path, sizeof path, translate("Uninstall this first, because it is in the same drawer: %.1500s"), home_of.names.s);
    int bad = home_of.names.bad;
    text_free(&home_of.names);
    if (bad || o->has_parts) return bad ? NO_MEMORY : path;
    IDOS->SetIoErr(0);
    if (o->left && look(r->drawer, NULL) == IS_DRAWER) tell("This drawer stays with everything in it, so that you can delete it yourself: %s", r->drawer);
    IDOS->SetIoErr(0);
    if (!o->left && (err = check_whole(o, id))) return err;
    if (settings == COPY_SETTINGS && (err = check_copy(o, copy_to))) return err;
    for (uint32_t i = 0; i < r->nfiles; i++) {
        const char *name = r->files[i].name;
        int own = 0;
        if (stopped()) return STOPPED;
        if (o->left && !strchr(name, ':')) continue;
        if (!place(path, r->drawer, name)) return LONG_NAME;
        if (look(path, NULL) != IS_FILE) continue;
        for (uint32_t k = 0; k < r->nsettings && !own; k++) own = covers(r->settings[k], name);
        const int said = strchr(name, ':') ? record_choice(r, name) : -1;
        if (said >= 0) {
            if (goes(o, said)) journal_add(&o->j, MOVE_AWAY, path);
            continue;
        }
        if (own) continue;                                       /* below, with what the program put beside it */
        if (r->files[i].written && o->whole && !strchr(name, ':') && settings != COPY_SETTINGS && hash_file(path, sha) && !memcmp(sha, r->files[i].sha, 32)) {
            journal_add(&o->j, MOVE_AWAY, path); o->removed++;   /* nobody has changed what the installer wrote */
            continue;
        }
        if (r->files[i].written) {
            if ((err = plan_settings_file(o, settings, path, name))) return err;
            text_add(&o->where, "%s\n", path);
        }
        else if (hash_file(path, sha) && (is_icon(path) || !memcmp(sha, r->files[i].sha, 32))) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; }
        else if (o->whole && !strchr(name, ':')) { journal_add(&o->j, MOVE_AWAY, path); o->removed++; add_extra(o, path); }
        else kept(path);
    }
    for (uint32_t i = 0; i < r->nsettings; i++) {
        uint32_t before = o->nsettings;
        int twice = 0;
        for (uint32_t k = 0; k < r->nsettings && !twice; k++) twice = k != i && covers(r->settings[k], r->settings[i]) && (k < i || !covers(r->settings[i], r->settings[k]));
        if (twice || (o->left && !strchr(r->settings[i], ':'))) continue;
        if (!place(path, r->drawer, r->settings[i])) return LONG_NAME;
        if (look(path, NULL) && leads_away(r->drawer, r->settings[i], path)) { if (!o->whole || strchr(r->settings[i], ':')) tell("This is a link, so it stays: %s/%s", r->drawer, r->settings[i]); continue; }
        char *root = strdup(path);
        int drawer = look(path, NULL) == IS_DRAWER;
        if (!root) return NO_MEMORY;
        if (!(err = plan_settings(o, settings, root, r->settings[i], 0)) && drawer && strlcat(path, ".info", sizeof path) < sizeof path && look(path, NULL) == IS_FILE) {
            char name[PATHLEN];                                  /* the drawer's icon, which counts as part of it */
            snprintf(name, sizeof name, "%s.info", r->settings[i]);
            if (!record_find(r, name)) err = plan_settings_file(o, settings, path, name);
        }
        if (o->nsettings > before) text_add(&o->where, "%s\n", root);
        free(root);
        if (err) return err;
    }
    for (char *s = o->where.s, *e; s && settings == KEEP_SETTINGS && *s; s = e + 1) {
        e = s + strcspn(s, "\n");
        *e = 0;
        if (!o->whole || !covers(r->drawer, s)) tell("Your settings are kept: %s", s);
        *e = '\n';
    }
    if (o->ncopies) {
        tell("Copy of your settings: %s", o->copy_to);
        if ((err = check_space(o->copy_to, o->settings_size + o->ncopies * 2048ULL + (64 << 10)))) return err;
    }
    for (uint32_t i = 0; i < r->nshared + r->nfound; i++) {
        const char *name = (i < r->nshared ? r->shared[i] : r->found[i - r->nshared]) + 65;
        const int said = record_choice(r, name);
        int go = said >= 0 ? goes(o, said) && !for_kickstart(name) : remove && remove != REMOVE_SHARED && remove[i] && !for_kickstart(name);
        if (look(name, NULL) != IS_FILE) { IDOS->SetIoErr(0); continue; }
        if (said >= 0) { if (go) { journal_add(&o->j, MOVE_AWAY, name); o->removed++; } continue; }     /* it is told below */
        if (remove == REMOVE_SHARED) {                           /* only then is the file read, which can take a while */
            Shared s;
            go = job_shared(o, id, i, &s) && !s.before && !s.changed && !s.others.len;
            int no_memory = s.others.bad;
            text_free(&s.others);
            if (no_memory) return NO_MEMORY;
        }
        before_only = 1;                                         /* the window has its own words for it afterwards */
        if (go) { journal_add(&o->j, MOVE_AWAY, name); o->removed++; tell("Also removed: %s", name); }
        else if (i < r->nshared) tell("Stays, because other programs may use it: %s", name);
        before_only = 0;
        IDOS->SetIoErr(0);
    }
    if (r->starts[START_USER]) {
        Text lines = {0}, left = {0};
        for (uint32_t i = 0; i < r->nchoices && !lines.s; i++) if (!strncmp(r->choices[i].key, "line ", 5)) startup_block(r, START_USER, &lines);
        for (char *s = lines.s, *e; s && *s; s = e + 1) {
            char key[PATHLEN];
            e = s + strcspn(s, "\n");
            *e = 0;
            if (snprintf(key, sizeof key, "line %s", s) < (int)sizeof key && stays(o, key)) text_add(&left, "%s\n", s);
        }
        err = lines.bad || left.bad ? NO_MEMORY : plan_startup(o, r->starts[START_USER], left.len ? left.s : NULL);
        text_free(&lines); text_free(&left);
        if (err) return err;
    }
    for (int i = START_NET; i < START_FILES; i++) {
        static char path[PATHLEN];
        int problem;
        if (!r->starts[i]) continue;
        if (!full_path(start_files[i], path, sizeof path)) return fail("This file can't be used", start_files[i]);
        char *old = read_text(path, &problem);
        if (problem) { IDOS->SetIoErr(0); return fail("This file can't be read as a text", path); }
        if (!old) continue;
        Text t = {0};
        line_file = i;
        block_filter(&t, old, r->starts[i], line_stays, o);
        err = plan_start_file(o, i, path, old, &t);
        text_free(&t);
        free(old);
        if (err) return err;
    }
    if ((err = plan_entries(o)) || (err = drop_added(o))) return err;
    before_only = 1;                                             /* the window has a list of its own */
    for (uint32_t i = 0, number = 0; i < r->nchoices && !err; i++) {
        Asked a;
        if (job_question(r, i)) number++;
        const int there = job_choice(o, id, i, &a);
        if (a.name.bad || a.others.bad) err = NO_MEMORY;
        else if (there) {
            const int go = goes(o, (int)i);
            Text why = {0};
            if (!go) {
                if (*a.reason) text_add(&why, "\n    %s", a.reason);
                if (a.others.len) { text_add(&why, "\n    "); text_add(&why, translate("These programs, also installed with Alpaca, use it: %.500s"), a.others.s); }
                if (a.before) text_add(&why, "\n    %s", translate("It was already there before this program was installed."));
                if (a.changed) text_add(&why, "\n    %s", translate("It has been changed since this program was installed, perhaps by another program."));
            }
            if (go) tell("Also removed: %s", a.name.s);
            else if (a.question) tell("Stays, unless you add REMOVE %lu: %s%s", (unsigned long)number, a.name.s, why.s ? why.s : "");
            else tell("Stays: %s%s", a.name.s, why.s ? why.s : "");
            if (go && a.what == 'x') err = plan_leftover(o, r->choices[i].key);
            text_free(&why);
        }
        text_free(&a.name); text_free(&a.others);
    }
    before_only = 0;
    if (err) return err;
    journal_add(&o->j, MOVE_AWAY, o->record_file);
    forget_in = o;
    record_each(forget_one);
    if (record_count() == 1 && look(SHARED, NULL)) journal_add(&o->j, MOVE_AWAY, SHARED);
    if (o->whole && (err = plan_whole(o))) return err;
    plan_appdirs(o);
    for (uint32_t i = r->ndrawers; i-- > 0;) if (!o->left || !covers(r->drawer, r->drawers[i])) journal_add(&o->j, DROP_DRAWER, r->drawers[i]);
    return o->j.bad || o->where.bad ? NO_MEMORY : NULL;
}
