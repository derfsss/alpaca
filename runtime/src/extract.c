#include "extract.h"
#include "install.h"
#include "language.h"
#include "machine.h"
#include <proto/dos.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char NOTES[] = "Manual installation.txt", SCRIPT[] = "Script.lua";

/* The program's drawer has its own name, so that it can be used as it is, unless that is one of ours. */
static const char *top(const Package *p) { return same_name(p->drawer, "System") || same_name(p->drawer, "Components") ? "Program" : p->drawer; }

int extract_has(const File *f) { return f->part != 0xffff || (strcmp(f->packed, "Uninstall") && strcmp(f->packed, "Uninstall.info")); }
int extract_name(const Package *p, const File *f, char *out, size_t size)
{
    const char *n = f->packed, *colon = strchr(n, ':'), *end = *n == '{' ? strstr(n, "}/") : NULL;
    int len, more = 0;
    if (f->only_on) {                                            /* the versions of a file have the same name */
        more = snprintf(out, size, "Only for %s/", machine_words(f->only_on));
        if (more < 0 || (size_t)more >= size) return 0;
        out += more; size -= (size_t)more;
    }
    if (!strcmp(n, "{drawer}.info")) len = snprintf(out, size, "%s.info", top(p));
    else if (colon) len = snprintf(out, size, "System/%.*s/%s", (int)(colon - n), n, colon + 1);
    else if (end && f->part < p->ncomponents && *p->components[f->part].own) len = snprintf(out, size, "Components/%.*s/%s", (int)(end - n - 1), n + 1, end + 2);
    else len = snprintf(out, size, "%s/%s", top(p), n);
    return len > 0 && (size_t)len < size;
}

int extract_match(const Package *p, const char *pattern, uint8_t *chosen)
{
    static char name[PATHLEN];
    size_t room = strlen(pattern) * 2 + 2;
    char *parsed = malloc(room);
    int n = 0;
    if (!parsed || IDOS->ParsePatternNoCase(pattern, parsed, (int32)room) < 0) n = -1;
    for (uint32_t i = 0; n >= 0 && i < p->nfiles; i++) {
        if (!extract_has(&p->files[i]) || !extract_name(p, &p->files[i], name, sizeof name)) continue;
        chosen[i] = IDOS->MatchPatternNoCase(parsed, name) || IDOS->MatchPatternNoCase(parsed, IDOS->FilePart(name)) || IDOS->MatchPatternNoCase(parsed, p->files[i].packed);
        n += chosen[i];
    }
    free(parsed);
    IDOS->SetIoErr(0);
    return n;
}

/* ---- what copying the files by hand doesn't do ---- */

static void section(Text *t, int *open, const char *title) { if (!*open) text_add(t, "\n%s\n", tr(title)); *open = 1; }
static void lines(Text *t, const char *s)                        /* each line further in */
{
    while (*s) {
        size_t n = strcspn(s, "\n");
        text_add(t, "    %.*s\n", (int)n, s);
        s += n + (s[n] != 0);
    }
}
static void actions(Text *t, const Package *p, int kind, const char *title)
{
    int open = 0;
    for (uint32_t i = 0; i < p->nactions; i++) {
        const Action *a = &p->actions[i];
        if (a->was != kind || a->script) continue;
        section(t, &open, title);
        switch (kind) {
        case DO_ASSIGN: text_add(t, "  %s: %s\n", a->a, a->b); break;
        case DO_VARIABLE: text_add(t, "  %s = %s\n", a->a, a->b); break;
        case DO_LINE: text_add(t, "  %s: %s\n", start_files[*a->a == 'n' ? START_NET : START_SEQ], a->b); break;
        case DO_MEMORY: text_add(t, "  %s MB\n", a->b); break;
        case DO_LIBRARY: text_add(t, "  %s %s\n", a->a, strcmp(a->b, "0.0") ? a->b : ""); break;
        case DO_LATER: text_add(t, "  %s %.*s\n", a->a, strncmp(a->b, "0.0", 3) ? (int)strcspn(a->b, " ") : 0, a->b); break;
        case DO_DRAWER: text_add(t, "  %s/%s\n", top(p), a->a); break;
        case DO_MENU: case DO_DOCK: text_add(t, "  %s: %.*s\n", a->a, (int)strcspn(a->b, "\n"), a->b); break;
        case DO_URL: { const char *protocol = a->b + strcspn(a->b, "\n"); protocol += *protocol != 0; text_add(t, "  %s: %.*s\n", a->a, (int)strcspn(protocol, "\n"), protocol); break; }
        case DO_FILE: text_add(t, "  %s%s\n", strchr(a->a, ':') ? "" : "{drawer}/", a->a); lines(t, a->b); break;
        default: text_add(t, "  %s\n", a->b);
        }
        if (a->only_on) { char s[300]; snprintf(s, sizeof s, tr("Only for: %.150s"), machine_words(a->only_on)); lines(t, s); }
    }
}
static void notes(Text *t, const Package *p)
{
    static char name[PATHLEN];
    char s[600];
    int open = 0, icon = 0, drawer = 0;
    text_add(t, "%s %s\n\n%s\n\n", p->name, p->version, tr("These are the files of the installer. They were only unpacked, not installed."));
    for (uint32_t i = 0; i < p->nfiles; i++) { icon |= !strcmp(p->files[i].packed, "{drawer}.info"); drawer |= !strpbrk(p->files[i].packed, "{:"); }
    text_add(t, "%s\n", tr("Where they belong:"));
    if (*p->place) snprintf(s, sizeof s, "%.500s", p->place);
    else if (*p->home_id) snprintf(s, sizeof s, tr("the drawer of %.200s"), p->home_name);
    else strlcpy(s, tr("any place you like, for example Work:"), sizeof s);
    if (drawer || icon) text_add(t, "  %s%s  ->  %s\n", top(p), icon ? " + .info" : "", s);
    for (uint32_t i = 0; i < p->ncomponents; i++) if (*p->components[i].own) text_add(t, "  Components/%s  ->  %s\n", p->components[i].id, p->components[i].own);
    for (uint32_t i = 0; i < p->nfiles; i++) {                   /* each system place once */
        const char *n = p->files[i].packed, *colon = strchr(n, ':');
        int twice = 0;
        for (uint32_t k = 0; colon && k < i && !twice; k++) twice = !strncmp(p->files[k].packed, n, (size_t)(colon - n) + 1);
        if (colon && !twice) { text_add(t, "  System/%.*s  ->  %.*s:\n", (int)(colon - n), n, (int)(colon - n), n); open = 1; }
    }
    if (open) text_add(t, "\n%s\n", tr("Don't replace a newer library or program in a system drawer by an older one."));
    open = 0;
    for (uint32_t i = 0; i < p->nfiles; i++) open |= p->files[i].only_on != NULL;
    if (open) text_add(t, "\n%s\n", tr("A drawer whose name begins with \"Only for\" has files for some Amigas. If yours is one of them, copy these over the others."));
    for (uint32_t c = 0; c < p->ncomponents; c++) {
        open = 0;
        if (p->components[c].required) continue;
        snprintf(s, sizeof s, tr("Only for \"%.200s\", which is optional:"), p->components[c].name);
        for (uint32_t i = 0; i < p->nfiles; i++) {
            if (p->files[i].part != c || !extract_name(p, &p->files[i], name, sizeof name)) continue;
            if (!open) text_add(t, "\n%s\n", s);
            open = 1;
            text_add(t, "  %s\n", name);
        }
    }
    const size_t before = t->len;
    actions(t, p, DO_LIBRARY, "It needs these libraries:");
    actions(t, p, DO_LATER, "It needs these files, which are not in the installer:");
    actions(t, p, DO_MEMORY, "It needs this much memory:");
    const size_t work = t->len;
    actions(t, p, DO_DRAWER, "The installer makes these drawers:");
    actions(t, p, DO_FILE, "It writes these text files:");
    actions(t, p, DO_ASSIGN, "It makes these assigns, in S:User-Startup:");
    actions(t, p, DO_STARTUP, "It adds these lines to S:User-Startup:");
    actions(t, p, DO_LINE, "It adds these lines to other files that start the Amiga:");
    actions(t, p, DO_VARIABLE, "It sets these variables, in ENV: and ENVARC:");
    actions(t, p, DO_MENU, "It adds this to the context menu:");
    actions(t, p, DO_DOCK, "It adds this to AmiDock:");
    actions(t, p, DO_AUTOSTART, "It adds this to the programs that start with Workbench (SYS:Prefs/WBStartup):");
    actions(t, p, DO_URL, "It adds this to the URL settings:");
    actions(t, p, DO_RUN, "It runs these commands at the end:");
    if (t->len != work) text_add(t, "\n%s\n", tr("{drawer} stands for the program's drawer, and any other word in { } for an answer to a question of the installer."));
    if (p->script) { snprintf(s, sizeof s, tr("The installer also has a script, which decides more while installing. It is in %s."), SCRIPT); text_add(t, "\n%s\n", s); }
    if (t->len == before) text_add(t, "\n%s\n", tr("The installer does nothing else, so copying the files is enough."));
}

/* ---- the work ---- */

static Text made;                                                /* a line for each drawer and file, in this order */
static const char *make_all(const char *path)                    /* the drawers on the way to this file */
{
    static char part[PATHLEN];
    for (const char *s = strchr(path, ':'); s && (s = strchr(s + 1, '/'));) {
        size_t n = (size_t)(s - path);
        memcpy(part, path, n); part[n] = 0;
        if (look(part, NULL) == IS_DRAWER) continue;
        IDOS->SetIoErr(0);
        if (!make_drawer(part)) return fail("Could not make the drawer", part);
        text_add(&made, "%s\n", part);
    }
    return made.bad ? NO_MEMORY : NULL;
}
static const char *new_file(char *path, const char *to, const char *name)
{
    const char *err;
    if (strlcpy(path, to, PATHLEN) >= PATHLEN || !IDOS->AddPart(path, name, PATHLEN)) return "A file name is too long.";
    if ((err = make_all(path))) return err;
    if (look(path, NULL)) { IDOS->SetIoErr(0); return fail("This exists already, and unpacking never replaces anything", path); }
    IDOS->SetIoErr(0);
    text_add(&made, "%s\n", path);
    return made.bad ? NO_MEMORY : NULL;
}
static const char *write_all(const char *path, const void *data, size_t n)
{
    BPTR fh = IDOS->Open(path, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", path);
    int ok = IDOS->Write(fh, data, (int32)n) == (int32)n;
    ok = IDOS->Close(fh) && ok;
    IDOS->SetProtection(path, EXDF_NO_EXECUTE);                     /* it can't be started */
    return ok ? NULL : fail("Could not write", path);
}
static void take_back(void)
{
    while (made.s && made.len) {
        made.s[--made.len] = 0;
        char *line = strrchr(made.s, '\n');
        line = line ? line + 1 : made.s;
        delete_it(line);                                         /* a drawer with something else in it stays */
        made.len = (size_t)(line - made.s);
        *line = 0;
    }
    IDOS->SetIoErr(0);
}
static int is_empty_drawer(const char *path)
{
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    int empty = d && !IDOS->ExamineDir(d) && IDOS->IoErr() == ERROR_NO_MORE_ENTRIES;
    if (d) IDOS->ReleaseDirContext(d);
    IDOS->SetIoErr(0);
    return empty;
}

const char *extract(Package *p, const char *to, const uint8_t *chosen)
{
    static char drawer[PATHLEN], path[PATHLEN], name[PATHLEN];
    const char *err = NULL;
    uint64_t need = 64 << 10, bytes = 0, at = p->files_at;
    uint32_t count = 0;
    int there;
    if (!full_path(to, drawer, sizeof drawer)) return fail("This drawer can't be used", to);
    IDOS->SetIoErr(0);
    for (const char *c = drawer; *c; c++) if ((unsigned char)*c < 32) return "The name of this drawer has a character that can't be used.";
    if ((there = look(drawer, NULL)) == IS_FILE) return fail("This drawer can't be used", drawer);
    IDOS->SetIoErr(0);
    if (!chosen && there && !is_empty_drawer(drawer)) return fail("Everything together needs a new or empty drawer, and this has something in it", drawer);
    for (uint32_t i = 0; i < p->nfiles; i++) if (chosen ? chosen[i] : extract_has(&p->files[i])) { count++; bytes += p->files[i].size; need += p->files[i].size + 2048; }
    if (!count) return "No file of this installer fits that. LIST shows them all.";
    if ((err = check_space(drawer, need))) return err;
    Stream s;
    made = (Text){0};
    write_start(bytes);
    err = stream_open(&s, p);
    for (uint32_t i = 0; !err && i < p->nfiles; at += p->files[i++].size) {
        const File *f = &p->files[i];
        if (chosen ? !chosen[i] : !extract_has(f)) continue;
        if (!extract_name(p, f, name, sizeof name)) { err = "A file name is too long."; break; }
        if (!(err = new_file(path, drawer, chosen && count == 1 ? IDOS->FilePart(name) : name))) err = write_file(&s, f, at, path);
    }
    stream_close(&s);
    if (!err && !chosen) {
        Text t = {0};
        const char *manual = NULL;                               /* the author's, who knows best what each file is for */
        for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_MANUAL) manual = p->actions[i].b;
        if (manual) text_add(&t, "%s", manual); else notes(&t, p);
        if (t.bad) err = NO_MEMORY;
        if (!err && !(err = new_file(path, drawer, NOTES))) err = write_all(path, t.s, t.len);
        text_free(&t);
        uint8_t *lua = !err && !manual && p->script ? package_resource(p, p->script - 1) : NULL;
        if (!err && !manual && p->script) err = !lua ? NO_MEMORY : (err = new_file(path, drawer, SCRIPT)) ? err : write_all(path, lua, p->resources[p->script - 1].size);
        free(lua);
    }
    if (err) {
        static char why[PATHLEN + 300];
        strlcpy(why, err, sizeof why);
        take_back();
        err = err == STOPPED ? STOPPED : why;
    }
    text_free(&made);
    return err;
}
