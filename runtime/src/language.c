#include "language.h"
#include "util.h"
#include <diskfont/diskfonttag.h>
#include <libraries/locale.h>
#include <proto/diskfont.h>
#include <proto/exec.h>
#include <proto/locale.h>
#include <string.h>

static const uint32_t *characters(void)                          /* the Unicode number of each of the 256, or NULL for ISO 8859-1 */
{
    static const uint32_t *map;
    static int asked;
    if (!asked) map = (const uint32_t *)IDiskfont->ObtainCharsetInfo(DFCS_NUMBER, IDiskfont->GetDiskFontCtrl(DFCTRL_CHARSET), DFCS_MAPTABLE);
    asked = 1;
    return map;
}

void to_local(char *s)
{
    static const char plain[] = "AAAAAAACEEEEIIIIDNOOOOOxOUUUUYTsaaaaaaaceeeeiiiidnooooo/ouuuuyty";    /* for U+00C0 to U+00FF */
    const uint32_t *map = characters();
    char *to = s;
    for (const unsigned char *c = (const unsigned char *)s; *c;) {
        uint32_t u = *c++;
        if (u < 128) { *to++ = (char)u; continue; }
        int more = u >= 0xF0 ? 3 : u >= 0xE0 ? 2 : u >= 0xC0 ? 1 : 0;
        u &= 0x3F >> more;
        while (more-- && (*c & 0xC0) == 0x80) u = u << 6 | (*c++ & 0x3F);
        int i = 160;
        if (!map) i = u >= 160 && u < 256 ? (int)u : 256;
        else for (i = 128; i < 256 && map[i] != u; i++) ;
        *to++ = i < 256 ? (char)i : u >= 0xC0 && u < 0x100 ? plain[u - 0xC0] : u == 0xA0 ? ' ' : '?';
    }
    *to = 0;
}

extern char own_texts[];                                        /* texts.c */
static const Language *chosen;
static const char *lookup(const char *s)
{
    uint32_t a = 0, b = chosen->n;                               /* the builder sorts them by their UTF-8 bytes, */
    for (uint32_t i = a; i < b; i++)                             /* but they may be converted by now */
        if (*chosen->keys[i] == *s && !strcmp(chosen->keys[i], s)) return *chosen->values[i] ? chosen->values[i] : s;
    return s;
}

static int is_named(const Language *l, const char *name)
{
    char one[64];
    for (const char *n = l->names; *n;) {
        size_t k = strcspn(n, "|");
        strlcpy(one, n, k + 1 < sizeof one ? k + 1 : sizeof one);
        if (same_name(one, name)) return 1;
        n += k + (n[k] != 0);
    }
    return 0;
}
static int find(const Language *l, uint32_t n, const char *name)
{
    for (uint32_t i = 0; i < n && !chosen; i++) if (is_named(&l[i], name)) chosen = &l[i];
    return chosen != NULL || same_name(name, "english");
}
static void choose(const Language *from, uint32_t n, const char *name)
{
    chosen = NULL;
    if (name) find(from, n, name);
    else {
        struct Locale *l = ILocale->OpenLocale(NULL);
        for (int i = 0; l && i < 10 && l->loc_PrefLanguages[i] && !find(from, n, l->loc_PrefLanguages[i]); i++) ;
        if (l) ILocale->CloseLocale(l);
    }
}

void choose_own_language(const char *name)
{
    static Language own[20];
    static const char *words[20 * 2 * 200];                      /* a test checks that this is enough */
    uint32_t n = 0, w = 0;
    for (char *s = own_texts; *s && n < 20; s++, n++) {          /* s++ steps over the "" at the end of a language */
        Language *l = &own[n];
        uint32_t k = 0;
        l->names = s;
        for (char *t = s + strlen(s) + 1; *t; t += strlen(t) + 1) k++;
        if (w + k > sizeof words / sizeof *words) break;
        l->n = k / 2; l->keys = words + w; l->values = words + w + l->n;
        s += strlen(s) + 1;
        for (uint32_t i = 0; i < k; i++) {
            size_t size = strlen(s) + 1;
            words[w + i / 2 + (i & 1 ? l->n : 0)] = s;
            if (i & 1) to_local(s);
            s += size;
        }
        w += k;
    }
    choose(own, n, name);
    if (chosen) translate = lookup;
}

void choose_language(Package *p, const char *name)
{
    choose(p->languages, p->nlanguages, name);
    if (!chosen) return;
    translate = lookup;
    for (uint32_t i = 0; i < p->ncomponents; i++) { p->components[i].name = tr(p->components[i].name); p->components[i].about = tr(p->components[i].about); }
    for (uint32_t i = 0; i < p->npages; i++) {
        Page *g = &p->pages[i];
        g->title = tr(g->title); g->intro = tr(g->intro);
        for (uint32_t k = 0; k < g->nfields; k++) g->fields[k].label = tr(g->fields[k].label);
        for (uint32_t k = 0; g->kind != PAGE_FORM && k < chosen->npages; k++) if (chosen->pages[k].from == g->text) { g->text = chosen->pages[k].to; break; }
    }
}
