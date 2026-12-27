#include "names.h"
#include <stdlib.h>
#include <string.h>

/* The name in the line at s, and its length. */
static const char *name_in(const char *s, char between, size_t *n)
{
    const char *end = s + strcspn(s, "\r\n");
    while (s < end && (*s == ' ' || *s == '\t')) s++;
    const char *e = s;
    while (e < end && *e != between && !(between == ' ' && *e == '\t')) e++;
    while (e > s && (e[-1] == ' ' || e[-1] == '\t')) e--;
    *n = (size_t)(e - s);
    return s;
}
static const char *next_line(const char *s) { s += strcspn(s, "\n"); return *s ? s + 1 : s; }

static int has_name(const char *text, char between, const char *name, size_t n)
{
    size_t k;
    for (; *text; text = next_line(text)) {
        const char *s = name_in(text, between, &k);
        if (k == n && !memcmp(s, name, n)) return 1;
    }
    return 0;
}

char *names_convert(const char *text, const char *list)
{
    size_t room = strlen(text) + 1, lines = 0, n;
    for (const char *s = text; *s; s = next_line(s)) lines++;
    char *all = malloc(room + lines * strlen(list)), *out = all;     /* no new name is longer than the list */
    const char between = *list ? *list++ : '=';
    int changed = 0;
    if (!all) return NULL;
    for (const char *s = text, *next; *s; s = next) {
        const char *name = name_in(s, between, &n), *l = list;
        next = next_line(s);
        while (*l && !(strcspn(l, "\t") == n && n && !memcmp(l, name, n))) l = next_line(l);
        if (*l) {
            const char *new_name = l + n + 1;
            size_t k = strcspn(new_name, "\n");
            if (!k) { changed = 1; continue; }
            if (!has_name(text, between, new_name, k)) {
                memcpy(out, s, (size_t)(name - s)); out += name - s;
                memcpy(out, new_name, k); out += k;
                s = name + n;
                changed = 1;
            }
        }
        memcpy(out, s, (size_t)(next - s)); out += next - s;
    }
    *out = 0;
    if (changed) return all;
    free(all);
    return NULL;
}
