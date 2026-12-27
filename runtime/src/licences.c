/* Two kinds of licences, never mixed: those of the package, which its author names, and those of this installer. */
#include "notices.h"
#include "language.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void licences_text(Text *t, Package *p)
{
    char s[400], *more = NULL;
    if (p) {
        int n = 0;
        snprintf(s, sizeof s, tr("Licences of %.200s"), p->name);
        text_add(t, "h%s\n", s);
        for (uint32_t i = 0; i < p->npages; i++) {
            const Page *g = &p->pages[i];
            if (g->kind != PAGE_LICENCE && g->kind != PAGE_NOTICE && g->kind != PAGE_PROGRESS) continue;
            char *own = (char *)package_resource(p, g->text);
            if (own) { to_local(own); text_add(t, "H%s\n%s", g->kind == PAGE_LICENCE ? p->name : g->title, own); n++; }
            free(own);
        }
        if (!n) text_add(t, "p%s\n", tr("Its author has not named any."));
        text_add(t, "b\n");
    }
    for (uint32_t i = 0; p && i < p->nresources; i++) if (p->resources[i].kind == RESOURCE_NOTICES) more = (char *)package_resource(p, i);
    if (!p) { snprintf(s, sizeof s, tr("Licences of %.200s"), "Alpaca"); text_add(t, "h%s\n%s", s, alpaca_notices); }
    else text_add(t, "h%s\np%s\n%s", tr("Licences of this installer"),
             tr("The installer was made with Alpaca and contains the following. These licences are not about the program that it installs."), alpaca_notices);
    if (more) text_add(t, "%s", more);
    free(more);
}

/* A page text as plain lines of up to 76 signs. */
void page_print(const Text *t)
{
    for (const char *s = t->bad || !t->s ? "p?\n" : t->s; *s;) {
        char kind = *s++;
        int column = 0, link = 0;
        while (*s && *s != '\n') {
            char word[1200];
            size_t n = 0, shown = 0;
            for (; *s && *s != '\n' && (*s != ' ' || !shown); s++) {
                if (*s == 3) link = 1;                           /* the address of a link stands before its text */
                else if (*s == 4) link = 0;
                else if (!link && (unsigned char)*s >= 32 && n < sizeof word - 1) { word[n++] = *s; shown |= *s != ' ' || kind == 'v'; }
            }
            word[n] = 0;
            if (kind == 'i') continue;                           /* a picture */
            if (column && column + (int)n > 76 && kind != 'v') { putchar('\n'); column = 0; }
            fputs(!column && kind != 'v' ? word + strspn(word, " ") : word, stdout);
            column += (int)n;
        }
        putchar('\n');
        if (*s) s++;
        if (kind == 'h' || kind == 'H' || kind == 'p') putchar('\n');
    }
}

void licences_print(Package *p)
{
    Text t = {0};
    licences_text(&t, p);
    page_print(&t);
    text_free(&t);
}
