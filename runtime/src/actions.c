#include "actions.h"
#include "download.h"
#include "language.h"
#include "record.h"
#include <exec/memory.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

void fill_in(Text *t, const Action *a, const Fill *f)
{
    const char *s = a->b;
    if (a->script) { text_add(t, "%s", s); return; }
    while (*s) {
        const char *e = *s == '{' ? strchr(s, '}') : NULL;
        if (!e) { text_add(t, "%c", *s++); continue; }
        char id[64];
        snprintf(id, sizeof id, "%.*s", (int)(e - s - 1), s + 1);
        const char *v = !strcmp(id, "drawer") ? f->drawer : f->value ? f->value(id) : NULL;
        for (; v && *v; v++) if ((unsigned char)*v >= 32) text_add(t, "%c", *v); /* never a second line */
        s = e + 1;
    }
}

/* Is this line ;BEGIN name or ;END name? AmigaOS's own Installer marks its blocks in the same way. */
static int mark(const char *line, const char *which, const char *name)
{
    size_t k = strlen(which), n = strlen(name);
    return !strncmp(line, which, k) && line[k] == ' ' && !strncmp(line + k + 1, name, n) && (!line[k + 1 + n] || line[k + 1 + n] == '\n');
}

void block_edit(Text *out, const char *old, const char *name, const char *lines)
{
    int done = 0;
    for (const char *l = old; *l;) {
        size_t n = strcspn(l, "\n");
        const char *next = l + n + (l[n] != 0);
        if (mark(l, ";BEGIN", name)) {
            const char *e = next;
            while (*e && !mark(e, ";END", name)) { e += strcspn(e, "\n"); if (*e) e++; }
            if (*e) {                                            /* without an end it isn't a block, so it stays */
                if (lines && !done) text_add(out, ";BEGIN %s\n%s;END %s\n", name, lines, name);
                done = 1;
                l = e + strcspn(e, "\n");
                if (*l) l++;
                continue;
            }
        }
        text_add(out, "%.*s", (int)(next - l), l);
        l = next;
    }
    if (lines && !done) {
        if (out->len && out->s[out->len - 1] != '\n') text_add(out, "\n");
        text_add(out, ";BEGIN %s\n%s;END %s\n", name, lines, name);
    }
    text_add(out, "%s", "");
}

typedef struct { const char *s; size_t n; } Line;
static Line *split(const char *t, uint32_t *n)
{
    uint32_t k = 1;
    *n = 0;
    for (const char *s = t; *s; s++) k += *s == '\n';
    Line *l = calloc(k + 1, sizeof *l);
    for (const char *s = t; l && *s; s += l[*n - 1].n, s += *s != 0) l[(*n)++] = (Line){s, strcspn(s, "\n")};
    return l;
}
static int same_line(Line a, Line b) { return a.n == b.n && !memcmp(a.s, b.s, a.n); }

void lines_added(Text *record, const char *path, const char *old, const char *now)
{
    uint32_t n, m, first = 0;
    Line *a = split(old, &n), *b = split(now, &m), *x = a, *y = b;
    uint16_t *most = NULL;
    if (!a || !b) { record->bad = 1; free(a); free(b); return; }
    while (first < n && first < m && same_line(a[first], b[first])) first++;
    x += first; y += first; n -= first; m -= first;
    while (n && m && same_line(x[n - 1], y[m - 1])) { n--; m--; }
    int changed = 0, other = n && (n > 2000 || m > 2000);
    if (n && m && !other) {                                      /* most[i, k]: how many lines x from i and y from k have in common */
        const uint32_t w = m + 1;
        most = calloc((size_t)(n + 1) * w, sizeof *most);
        if (!most) other = 1;
        for (uint32_t i = n; most && i-- > 0;) for (uint32_t k = m; k-- > 0;) {
            const uint16_t down = most[(i + 1) * w + k], right = most[i * w + k + 1];
            most[i * w + k] = same_line(x[i], y[k]) ? most[(i + 1) * w + k + 1] + 1 : down > right ? down : right;
        }
    }
    if (n && !m) other = 1;
    for (uint32_t i = 0, k = 0; !other && k < m;) {
        const uint32_t from = k, gone = i;
        while (i < n || k < m) {
            if (i < n && k < m && same_line(x[i], y[k])) break;
            if (k < m && (i == n || most[i * (m + 1) + k + 1] >= most[(i + 1) * (m + 1) + k])) k++; else i++;
        }
        int any = 0;
        for (uint32_t j = from; j < k; j++) any |= y[j].n && strspn(y[j].s, " \t\r") < y[j].n;
        if (i > gone) changed = 1;                                 /* a line in place of another one isn't just taken out */
        for (uint32_t j = from; any && i == gone && j < k; j++) {
            if (j == from) text_add(record, "added %s\t%.*s\n", path, (int)y[j].n, y[j].s);
            else text_add(record, "also %.*s\n", (int)y[j].n, y[j].s);
        }
        i += i < n; k += k < m;
        if (k >= m && i < n) changed = 1;
    }
    if (other || changed) text_add(record, "edited %s\n", path);
    free(most); free(a); free(b);
}

int lines_cut(Text *out, const char *text, const char *lines)
{
    const size_t n = strlen(lines), all = strlen(text);
    const char *at = NULL;
    int found = 0;
    for (const char *s = text; *s && n; s += strcspn(s, "\n"), s += *s != 0) {
        const size_t left = all - (size_t)(s - text);
        if (!strncmp(s, lines, n) || (left == n - 1 && !strncmp(s, lines, n - 1))) { found++; at = s; }      /* the last one can be without its end */
    }
    if (found == 1) text_add(out, "%.*s%s", (int)(at - text), text, (size_t)(at - text) + n > all ? "" : at + n);
    return found;
}

/* Does this line begin with that word? */
static int begins(const char *line, const char *word)
{
    const size_t n = strlen(word);
    line += strspn(line, " \t");
    return !strncasecmp(line, word, n) && (!line[n] || strchr(" \t\r\n", line[n]));
}
/* C:LoadWB is the same command as LoadWB. */
static const char *command(const char *line)
{
    line += strspn(line, " \t");
    return !strncasecmp(line, "C:", 2) ? line + 2 : !strncasecmp(line, "SYS:C/", 6) ? line + 6 : line;
}

int block_place(Text *out, const char *old, const char *name, const char *anchor, int after, const char *lines)
{
    const char *at = NULL;
    int depth = 0, in = 0, found = 0;
    anchor = command(anchor);
    for (const char *l = old, *next; *l; l = next) {
        const size_t n = strcspn(l, "\n");
        next = l + n + (l[n] != 0);
        if (!strncmp(l, ";BEGIN ", 7)) in = 1;
        const int inside = depth || in;
        if (!strncmp(l, ";END ", 5)) in = 0;
        if (begins(l, "If")) depth++;
        if (begins(l, "EndIf") && depth) depth--;
        if (!begins(command(l), anchor)) continue;
        if (++found > 1 || (after ? depth || in : inside)) return 0;
        at = after ? next : l;
    }
    if (!at) return 0;
    text_add(out, "%.*s", (int)(at - old), old);
    if (out->len && out->s[out->len - 1] != '\n') text_add(out, "\n");
    text_add(out, ";BEGIN %s\n%s;END %s\n%s", name, lines, name, at);
    return 1;
}

void block_filter(Text *out, const char *old, const char *name, int (*keep)(const char *line, const void *of), const void *of)
{
    text_add(out, "%s", "");
    for (const char *l = old, *next; *l; l = next) {
        const char *e;
        next = l + strcspn(l, "\n");
        next += *next != 0;
        if (mark(l, ";BEGIN", name)) {
            for (e = next; *e && !mark(e, ";END", name);) { e += strcspn(e, "\n"); e += *e != 0; }
            if (*e) {                                            /* without an end it isn't a block */
                int any = 0;
                for (const char *s = next; s < e; s += strcspn(s, "\n") + 1) {
                    char line[PATHLEN];
                    snprintf(line, sizeof line, "%.*s", (int)strcspn(s, "\n"), s);
                    if (!keep(line, of)) continue;
                    if (!any++) text_add(out, ";BEGIN %s\n", name);
                    text_add(out, "%.*s\n", (int)strcspn(s, "\n"), s);
                }
                if (any) text_add(out, ";END %s\n", name);
                next = e + strcspn(e, "\n");
                next += *next != 0;
                continue;
            }
        }
        text_add(out, "%.*s", (int)(next - l), l);
    }
}

void block_lines(Text *out, const char *old, const char *name)
{
    int in = 0;
    text_add(out, "%s", "");
    for (const char *l = old, *next; *l; l = next) {
        size_t n = strcspn(l, "\n");
        next = l + n + (l[n] != 0);
        if (mark(l, ";BEGIN", name)) in = 1;
        else if (mark(l, ";END", name)) in = 0;
        else if (in) text_add(out, "%.*s\n", (int)n, l);
    }
}

char *read_bytes(const char *path, size_t *size)
{
    BPTR fh = IDOS->Open(path, MODE_OLDFILE);
    int64 n = fh ? IDOS->GetFileSize(fh) : -1;
    char *s = n >= 0 && n < (4 << 20) ? malloc((size_t)n + 1) : NULL;
    if (s && IDOS->Read(fh, s, (int32)n) != (int32)n) { free(s); s = NULL; }
    if (fh) IDOS->Close(fh);
    if (s) { s[n] = 0; *size = (size_t)n; }
    return s;
}
char *read_text(const char *path, int *problem)
{
    size_t n = 0;
    *problem = 0;
    if (look(path, NULL) == NOTHING) { IDOS->SetIoErr(0); return NULL; }
    char *s = read_bytes(path, &n);
    if (!s || strlen(s) != n) { *problem = 1; free(s); return NULL; }
    return s;
}

const char *check_requirements(const Package *p)
{
    static char why[300];
    for (uint32_t i = 0; i < p->nactions; i++) {
        const Action *a = &p->actions[i];
        if (a->kind == DO_LIBRARY) {
            unsigned long major = strtoul(a->b, NULL, 10);
            char have[24] = "none";
            struct Library *l = IExec->OpenLibrary(a->a, 0);
            if (l) { snprintf(have, sizeof have, "%u.%u", l->lib_Version, l->lib_Revision); IExec->CloseLibrary(l); }
            if (l && version_compare(have, a->b) >= 0) continue;
            if (major || version_compare(a->b, "0.0")) snprintf(why, sizeof why, translate("%.60s %.20s or newer is needed. This Amiga has %s."), a->a, a->b, have);
            else snprintf(why, sizeof why, translate("%.60s is needed, and this Amiga doesn't have it."), a->a);
            return why;
        }
        if (a->kind == DO_MEMORY) {
            unsigned long need = strtoul(a->b, NULL, 10), have = IExec->AvailMem(MEMF_TOTAL) >> 20;
            if (have >= need) continue;
            snprintf(why, sizeof why, translate("%lu MB of memory are needed. This Amiga has %lu MB."), need, have);
            return why;
        }
    }
    return NULL;
}

static void library_in_memory(const char *path, char *out, size_t size)
{
    IExec->Forbid();
    struct Library *l = (struct Library *)IExec->FindName(&((struct ExecBase *)SysBase)->LibList, IDOS->FilePart(path));
    if (l) snprintf(out, size, "%u.%u", l->lib_Version, l->lib_Revision);
    IExec->Permit();
}

/* The file is only looked at. Opening a library can start a lot, for example a graphics driver. */
int missing_files(const Package *p, Text *t, int only_names)
{
    int missing = 0;
    for (uint32_t i = 0; i < p->nactions; i++) {
        const Action *a = &p->actions[i];
        if (a->kind != DO_LATER) continue;
        const char *places[] = {"", "LIBS:", "CLASSES:"};
        char path[300], v[16], need[16], have[24] = "", line[300];
        size_t n = strcspn(a->b, " ");
        strlcpy(need, a->b, n + 1 < sizeof need ? n + 1 : sizeof need);
        int library = !strchr(a->a, ':'), found = 0, any = !version_compare(need, "0.0");
        if (library) library_in_memory(a->a, have, sizeof have);
        found = a->needed ? a->needed < 0 : *have && version_compare(have, need) >= 0;
        for (int k = library; !a->needed && !found && k < (library ? 3 : 1); k++) {
            snprintf(path, sizeof path, "%s%s", places[k], a->a);
            if (look(path, NULL) != IS_FILE) continue;
            found = any || !file_version(path, v) || version_compare(v, need) >= 0;     /* a file that doesn't tell is good enough */
            if (!found) strlcpy(have, v, sizeof have);
        }
        IDOS->SetIoErr(0);
        if (found || downloaded(p, a->a)) continue;
        missing++;
        if (!t) continue;
        if (only_names) { text_add(t, "l%s\n", a->a); continue; }
        if (any) strlcpy(line, a->a, sizeof line);
        else if (*have) snprintf(line, sizeof line, tr("%.200s %.20s or newer (this Amiga has %.20s)"), a->a, need, have);
        else snprintf(line, sizeof line, tr("%.200s %.20s or newer"), a->a, need);
        text_add(t, "l%s%s%s\n", line, a->b[n] ? ": " : "", a->b[n] ? a->b + n + 1 : "");
    }
    return missing;
}

/* Is one of them missing that the program can't do without? */
int missing_needed(const Package *p)
{
    Text t = {0};
    int left = missing_files(p, &t, 1);
    for (uint32_t i = 0; t.s && i < p->nactions; i++) {
        char want[300];
        snprintf(want, sizeof want, "l%s\n", p->actions[i].a);
        const char *found = p->actions[i].kind == DO_OPTIONAL ? strstr(t.s, want) : NULL;
        if (found && (found == t.s || found[-1] == '\n')) left--;
    }
    text_free(&t);
    return left > 0;
}

/* The version in "x.library 2.5 (1.1.2026)", which every library has for exec, for those without "$VER:". */
static int id_version(const char *s, const char *name, char out[16])
{
    size_t n = strlen(name), d1, d2;
    if (!n || strncasecmp(s, name, n) || s[n] != ' ') return 0;
    s += n + 1;
    d1 = strspn(s, "0123456789");
    if (!d1 || d1 > 5 || s[d1] != '.') return 0;
    d2 = strspn(s + d1 + 1, "0123456789");
    if (!d2 || d2 > 5 || strncmp(s + d1 + 1 + d2, " (", 2) || !isdigit((unsigned char)s[d1 + d2 + 3])) return 0;
    snprintf(out, 16, "%.*s", (int)(d1 + 1 + d2), s);
    return 1;
}

int file_version(const char *path, char out[16])
{
    const char *name = IDOS->FilePart(path);
    enum { SIZE = 64 << 10, OVER = 256 };
    char *b = malloc(SIZE + OVER + 1);
    BPTR fh = b ? IDOS->Open(path, MODE_OLDFILE) : 0;
    int found = 0, id = 0, first = strlen(name) < 100 ? tolower((unsigned char)*name) : 0;
    int32 keep = 0, n;
    out[0] = 0;
    while (fh && !found && (n = IDOS->Read(fh, b + keep, SIZE)) > 0) {
        int32 len = keep + n, last = n < SIZE;                   /* the text may cross the end of a piece */
        b[len] = 0;
        for (int32 i = 0; !found && i + 5 < (last ? len : len - OVER + 5); i++) {
            if (first && !id && tolower((unsigned char)b[i]) == first) id = id_version(b + i, name, out);
            if (b[i] != '$' || memcmp(b + i + 1, "VER:", 4)) continue;
            for (const char *s = b + i + 5, *end = s + 200; s < end && (unsigned char)*s >= 32 && !found;) {
                while (*s == ' ') s++;
                size_t k = strcspn(s, " \r\n\t"), d1 = strspn(s, "0123456789"), d2 = d1 && s[d1] == '.' ? strspn(s + d1 + 1, "0123456789") : 0;
                if (d1 < 6 && d2 && d2 < 6 && d1 + 1 + d2 == k) { snprintf(out, 16, "%.*s", (int)k, s); found = 1; }
                s += k;
            }
        }
        keep = len < OVER ? len : OVER;
        memmove(b, b + len - keep, (size_t)keep);
    }
    if (fh) IDOS->Close(fh);
    free(b);
    return found || id;
}

void assign_now(const char *name, const char *path)
{
    BPTR l = path ? IDOS->Lock(path, SHARED_LOCK) : 0;
    if (path && !l) return;
    if (!IDOS->AssignLock(name, l) && l) IDOS->UnLock(l);        /* otherwise the lock belongs to the assign */
}

void assign_path(const char *name, char *out, int size)
{
    char n[80];
    snprintf(n, sizeof n, "%.70s:", name);
    BPTR l = IDOS->Lock(n, SHARED_LOCK);
    if (!l || !IDOS->NameFromLock(l, out, size)) *out = 0;
    if (l) IDOS->UnLock(l);
}

void release_assigns(const char *drawer)
{
    static char path[PATHLEN], to[PATHLEN];
    Text names = {0};
    BPTR l = IDOS->Lock(drawer, SHARED_LOCK);
    if (!l) return;
    int ok = IDOS->NameFromLock(l, path, sizeof path);
    IDOS->UnLock(l);
    if (!ok) return;
    /* Only names are taken here: no file system may be asked anything while the list is locked. */
    struct DosList *d = IDOS->LockDosList(LDF_ASSIGNS | LDF_READ);
    while ((d = IDOS->NextDosEntry(d, LDF_ASSIGNS))) {
        char name[80];
        if (d->dol_Type != DLT_LOCK || !d->dol_misc.dol_assign.dol_Lock || d->dol_misc.dol_assign.dol_MultiAssignList) continue;
        if (IDOS->CopyStringBSTRToC(d->dol_Name, name, sizeof name) < (int32)sizeof name - 10) text_add(&names, "%s\n", name);
    }
    IDOS->UnLockDosList(LDF_ASSIGNS | LDF_READ);
    for (char *n = names.bad ? NULL : names.s, *end; n && (end = strchr(n, '\n')); n = end + 1) {
        *end = 0;
        assign_path(n, to, sizeof to);
        if (same_name(to, path)) assign_now(n, NULL);
    }
    text_free(&names);
}
