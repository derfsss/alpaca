#include "entries.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

/* A line without the white space around it. next is where the following one starts. */
typedef struct { const char *all, *s, *next; size_t n; } Line;
static int line_at(const char *p, Line *l)
{
    if (!*p) return 0;
    size_t n = strcspn(p, "\n");
    l->all = p;
    l->next = p + n + (p[n] == '\n');
    while (n && (*p == ' ' || *p == '\t')) { p++; n--; }
    while (n && (p[n - 1] == ' ' || p[n - 1] == '\t' || p[n - 1] == '\r')) n--;
    l->s = p; l->n = n;
    return 1;
}
static int is(const Line *l, const char *s) { return l->n == strlen(s) && !strncasecmp(l->s, s, l->n); }
static void put_in(Text *out, const char *text, const char *at, const char *entry)
{
    text_add(out, "%.*s", (int)(at - text), text);
    if (at > text && at[-1] != '\n') text_add(out, "\n");        /* the last line had no end */
    text_add(out, "%s%s", entry, at);
}

/* ---- the menu: a line ",Workbench,<name>,WB,<program>" for each entry. A submenu is between two lines ",Workbench,>Name" ---- */

static int menu_there(const char *text, const Entry *e)
{
    size_t n = strlen(e->program);
    Line l;
    for (; line_at(text, &l); text = l.next)
        if (l.n > n && l.s[l.n - n - 1] == ',' && !strncasecmp(l.s + l.n - n, e->program, n)) return 1;
    return 0;
}
static int menu_add(Text *out, const char *text, const Entry *e)
{
    char mark[200], before[200];
    const char *first = NULL, *last = NULL, *end = NULL;
    Line other = {0};                                            /* the start of a submenu that isn't ours */
    int inside = !*e->submenu;
    Line l;
    snprintf(mark, sizeof mark, ",Workbench,>%s", e->submenu);
    snprintf(before, sizeof before, ",Workbench,%s,", e->before);
    for (const char *p = text; line_at(p, &l); p = l.next) {
        if (l.n < 11 || strncasecmp(l.s, ",Workbench,", 11)) continue;
        if (!*e->submenu) end = l.next;
        if (other.n) {                                           /* nothing in there is for us, up to the same line again */
            if (l.n == other.n && !strncasecmp(l.s, other.s, l.n)) other.n = 0;
            continue;
        }
        if (*e->submenu && is(&l, mark)) { if (!inside++) continue; last = l.all; break; }
        if (l.n > 11 && l.s[11] == '>') { other = l; continue; }
        if (!inside) continue;
        if (*e->before && !first && l.n >= strlen(before) && !strncasecmp(l.s, before, strlen(before))) first = l.all;
    }
    if (!last && !other.n) last = end;                                       /* without a submenu: after the last entry */
    if (!last) return 0;
    Text t = {0};
    text_add(&t, ",Workbench,%s,WB,%s\n", e->name, e->program);
    if (t.bad) out->bad = 1; else put_in(out, text, first ? first : last, t.s);
    text_free(&t);
    return 1;
}
static int menu_remove(Text *out, const char *text, const Entry *e)
{
    char ours[1400];
    Line l;
    if ((size_t)snprintf(ours, sizeof ours, ",Workbench,%s,WB,%s", e->name, e->program) >= sizeof ours) return 0;
    for (const char *p = text; line_at(p, &l); p = l.next)
        if (is(&l, ours)) { text_add(out, "%.*s%s", (int)(l.all - text), text, l.next); return 1; }
    return 0;
}

/* ---- AmiDock: XML with one tag on each line. A dock has categories with "Icons", an array with a dict for each object ---- */

static int opens(const Line *l) { return is(l, "<dict>") || is(l, "<array>"); }
static int closes(const Line *l) { return is(l, "</dict>") || is(l, "</array>"); }
static int is_program(const Line *l, const char *program)
{
    size_t n = strlen(program);
    return l->n == n + 17 && !strncasecmp(l->s, "<string>", 8) && !strncasecmp(l->s + 8, program, n) && !strncasecmp(l->s + 8 + n, "</string>", 9);
}
/* The line that closes what is opened at p, or NULL. */
static int closing(const char *p, Line *l)
{
    for (int depth = 0; line_at(p, l); p = l->next) {
        if (opens(l)) depth++;
        else if (closes(l) && --depth <= 0) return depth == 0;
        else if (!depth) return 0;
    }
    return 0;
}
static int dock_there(const char *text, const Entry *e)
{
    Line l;
    for (; line_at(text, &l); text = l.next) if (is_program(&l, e->program)) return 1;
    return 0;
}
static int is_dock_file(const char *text)
{
    Line l;
    int head = 0, tail = 0;
    if (!line_at(text, &l) || l.n < 5 || strncasecmp(l.s, "<?xml", 5)) return 0;
    for (; line_at(text, &l); text = l.next) {
        if (l.n >= 9 && !strncasecmp(l.s, "<pobjects", 9)) head = 1;
        if (is(&l, "</pobjects>")) tail = head;
    }
    return tail;
}
static int dock_add(Text *out, const char *text, const Entry *e)
{
    Line l, end;
    const char *p = text;
    if (!is_dock_file(text)) return 0;
    do { if (!line_at(p, &l)) return 0; p = l.next; } while (!is(&l, "<key>Docks</key>"));
    if (!line_at(p, &l) || !is(&l, "<array>")) return 0;
    p = l.next;                                                  /* the first dock is the main one */
    if (!line_at(p, &l) || !is(&l, "<dict>") || !closing(p, &end)) return 0;
    do { if (p >= end.all || !line_at(p, &l)) return 0; p = l.next; } while (!is(&l, "<key>Icons</key>"));
    if (!line_at(p, &l) || !is(&l, "<array>") || !closing(p, &l) || !is(&l, "</array>")) return 0;
    int in = (int)(l.s - l.all);                                 /* one step deeper than the end of the array */
    Text t = {0};
#define TAG(deep, ...) (text_add(&t, "%.*s%s", in, l.all, deep), text_add(&t, __VA_ARGS__))
    TAG("\t", "<dict>\n");
    TAG("\t\t", "<key>Name</key>\n"); TAG("\t\t", "<string>%s</string>\n", e->name);
    TAG("\t\t", "<key>FileName</key>\n"); TAG("\t\t", "<string>%s</string>\n", e->program);
    TAG("\t\t", "<key>DndAtOnce</key>\n"); TAG("\t\t", "<bool>FALSE</bool>\n");
    TAG("\t", "</dict>\n");
#undef TAG
    if (t.bad) out->bad = 1; else put_in(out, text, l.all, t.s);
    text_free(&t);
    return 1;
}
/* AmiDock writes the file again itself and may add to our entry, so it is known by its program. */
static int dock_remove(Text *out, const char *text, const Entry *e)
{
    Line l, m, end;
    if (!is_dock_file(text)) return 0;
    for (const char *p = text; line_at(p, &l); p = l.next) {
        if (!is(&l, "<dict>") || !closing(p, &end)) continue;
        int found = 0, file = 0, depth = 0;
        for (const char *q = p; q < end.all && line_at(q, &m); q = m.next) {
            if (opens(&m)) depth++;
            else if (closes(&m)) depth--;
            if (depth == 1 && file && is_program(&m, e->program)) found = 1;
            file = depth == 1 && is(&m, "<key>FileName</key>");
        }
        if (found) { text_add(out, "%.*s%s", (int)(l.all - text), text, end.next); return 1; }
    }
    return 0;
}

/* ---- launch-handler: a line ClientName="..." ClientPath="..." CMDFORMAT="..." for each program. SYS:Prefs/URL puts a ; before
   one that the user switches off. The handler doesn't quote the path when it starts the program, so it has to be without spaces:
   "APPDIR:<program>", as in AmigaOS's own entries ---- */

/* The value of a keyword in a line, wherever it is. In quotes, * is before a character that is meant as it is. */
static int url_value(const Line *l, const char *keyword, char *out, size_t size)
{
    const char *p = l->s, *end = l->s + l->n;
    int found = 0;
    while (p < end && (*p == ';' || *p == ' ' || *p == '\t')) p++;
    while (p < end) {
        const char *word = p;
        size_t n = 0;
        while (p < end && !strchr(" \t=\"", *p)) p++;
        const size_t w = (size_t)(p - word);
        int here = w == strlen(keyword) && !strncasecmp(word, keyword, w);
        int known = here || (w == 10 && (!strncasecmp(word, "ClientName", w) || !strncasecmp(word, "ClientPath", w))) || (w == 9 && !strncasecmp(word, "CmdFormat", w));
        while (p < end && strchr(" \t", *p)) p++;
        if (p < end && *p == '=') p++; else if (p == end || (!known && *p != '"')) continue;   /* the = isn't needed */
        while (p < end && strchr(" \t", *p)) p++;
        int quoted = p < end && *p == '"';
        for (p += quoted; p < end && (quoted ? *p != '"' : *p != ' ' && *p != '\t'); p++) {
            if (quoted && *p == '*' && p + 1 < end) p++;
            if (here && n + 1 < size) out[n++] = *p;
        }
        p += p < end;
        if (here) { out[n] = 0; found = 1; }
    }
    return found;
}
static const char *file_of(const char *path) { const char *f = path; for (; *path; path++) if (*path == '/' || *path == ':') f = path + 1; return f; }
static int url_line(const Line *l, char *name, char *path, size_t size) { return url_value(l, "ClientName", name, size) && url_value(l, "ClientPath", path, size); }
/* One that is switched off counts too: the user doesn't want it. */
static int url_there(const char *text, const Entry *e)
{
    char name[300], path[300];
    Line l;
    for (; line_at(text, &l); text = l.next)
        if (url_line(&l, name, path, sizeof name) && (!strcasecmp(name, e->name) || !strcasecmp(file_of(path), file_of(e->program)))) return 1;
    return 0;
}
static int url_add(Text *out, const char *text, const Entry *e)
{
    Text t = {0};
    text_add(&t, "ClientName=\"%s\"   ClientPath=\"%s\"   CMDFORMAT=\"%s\"\n\n", e->name, e->program, e->before);
    if (t.bad) out->bad = 1; else put_in(out, text, text + strlen(text), t.s);
    text_free(&t);
    return 1;
}
static int url_remove(Text *out, const char *text, const Entry *e)
{
    char name[300], path[300];
    Line l, empty;
    for (const char *p = text; line_at(p, &l); p = l.next)
        if (url_line(&l, name, path, sizeof name) && !strcasecmp(name, e->name) && !strcasecmp(path, e->program)) {
            text_add(out, "%.*s%s", (int)(l.all - text), text, line_at(l.next, &empty) && !empty.n ? empty.next : l.next);
            return 1;
        }
    return 0;
}

/* ---- Workbench's start list, ENVARC:Sys/wbstartup.prefs, which SYS:Prefs/WBStartup writes. Seen on AmigaOS 4.1 Final Edition
   Update 3: 000c6fbd, 4 bytes for the progress window, and for each program 4 bytes (10000000, or 10000100 if it is switched off),
   the length of its path in 4 bytes, and the path. Everything we don't know stays as it is. ---- */

#define START_MARK "\0\x0c\x6f\xbd"
static uint32_t big(const char *p) { const uint8_t *b = (const uint8_t *)p; return (uint32_t)b[0] << 24 | b[1] << 16 | b[2] << 8 | b[3]; }
char *start_to_text(const char *data, size_t n)
{
    Text t = {0};
    if (n < 8 || memcmp(data, START_MARK, 4)) return NULL;
    text_add(&t, "%08lx\n", (unsigned long)big(data + 4));
    for (size_t i = 8; i < n;) {
        const uint32_t len = n - i >= 8 ? big(data + i + 4) : 0;
        if (!len || len > 2000 || len > n - i - 8) { text_free(&t); return NULL; }
        for (uint32_t k = 0; k < len; k++) if ((uint8_t)data[i + 8 + k] < 32) { text_free(&t); return NULL; }
        text_add(&t, "%08lx %.*s\n", (unsigned long)big(data + i), (int)len, data + i + 8);
        i += 8 + len;
    }
    if (t.bad) text_free(&t);
    return t.s;
}
char *start_to_file(const char *text, size_t *n)
{
    char *out = malloc(strlen(text) + 16), *p = out;
    Line l;
    if (!out) return NULL;
    memcpy(p, START_MARK, 4); p += 4;
    for (int first = 1; line_at(text, &l); text = l.next, first = 0) {
        const uint32_t bits = (uint32_t)strtoul(l.all, NULL, 16), len = first ? 0 : (uint32_t)(strcspn(l.all, "\n") - 9);
        for (int s = 24; s >= 0; s -= 8) *p++ = (char)(bits >> s);
        if (first) continue;
        for (int s = 24; s >= 0; s -= 8) *p++ = (char)(len >> s);
        memcpy(p, l.all + 9, len); p += len;
    }
    *n = (size_t)(p - out);
    return out;
}
/* The user may have switched it off, and it is ours all the same. */
static int start_line(const Line *l, const Entry *e) { size_t n = strcspn(l->all, "\n"); return n == strlen(e->program) + 9 && !strncasecmp(l->all + 9, e->program, n - 9); }
static int start_there(const char *text, const Entry *e)
{
    Line l;
    for (; line_at(text, &l); text = l.next) if (start_line(&l, e)) return 1;
    return 0;
}
static int start_add(Text *out, const char *text, const Entry *e)
{
    text_add(out, "%s%s %s\n", text, *e->before ? e->before : "10000000", e->program);
    return 1;
}
int start_state(const char *text, const Entry *e, char state[9])
{
    Line l;
    for (; line_at(text, &l); text = l.next) if (start_line(&l, e)) { snprintf(state, 9, "%.8s", l.all); return 1; }
    return 0;
}
static int start_remove(Text *out, const char *text, const Entry *e)
{
    Line l;
    for (const char *p = text; line_at(p, &l); p = l.next)
        if (start_line(&l, e)) { text_add(out, "%.*s%s", (int)(l.all - text), text, l.next); return 1; }
    return 0;
}

int entry_there(int kind, const char *text, const Entry *e) { if (kind == IN_START) return start_there(text, e); return kind == IN_MENU ? menu_there(text, e) : kind == IN_DOCK ? dock_there(text, e) : url_there(text, e); }
int entry_add(Text *out, int kind, const char *text, const Entry *e) { if (kind == IN_START) return start_add(out, text, e); return kind == IN_MENU ? menu_add(out, text, e) : kind == IN_DOCK ? dock_add(out, text, e) : url_add(out, text, e); }
int entry_remove(Text *out, int kind, const char *text, const Entry *e) { if (kind == IN_START) return start_remove(out, text, e); return kind == IN_MENU ? menu_remove(out, text, e) : kind == IN_DOCK ? dock_remove(out, text, e) : url_remove(out, text, e); }
