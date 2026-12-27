#include "form.h"
#include "language.h"
#include "util.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static Package *pkg;
#define EACH(f) for (uint32_t i_ = 0; pkg && i_ < pkg->npages; i_++) for (Field *f = pkg->pages[i_].fields, *e_ = f + pkg->pages[i_].nfields; f < e_; f++)

Field *form_field(const char *id)
{
    EACH(f) if (!strcmp(f->id, id)) return f;
    return NULL;
}
const char *form_value(const char *id)
{
    Field *f = form_field(id);
    return f ? f->value ? f->value : "" : NULL;
}
const char *form_set(Field *f, const char *value)
{
    static char why[300];
    int ok = f->kind == FIELD_TEXT || (f->kind == FIELD_CHECK && (!strcmp(value, "yes") || !strcmp(value, "no")));
    for (uint32_t i = 0; i < f->nchoices; i++) ok |= !strcmp(value, f->choices[i]);
    if (!ok) { snprintf(why, sizeof why, tr("\"%.100s\" can't be used for %.60s."), value, f->id); return why; }
    char *copy = strdup(value);
    if (!copy) return NO_MEMORY;
    for (char *c = copy; *c; c++) if ((unsigned char)*c < 32) *c = ' ';
    free(f->value);
    f->value = copy;
    return NULL;
}
void form_start(Package *p, const Record *old)
{
    pkg = p;
    EACH(f) {
        const char *first = *f->start ? f->start : f->kind == FIELD_CHECK ? "no" : f->nchoices ? f->choices[0] : "";
        form_set(f, first);
        size_t n = strlen(f->id);
        for (uint32_t i = 0; old && i < old->nvalues; i++)       /* it may no longer be one of the choices */
            if (!strncmp(old->values[i], f->id, n) && old->values[i][n] == ' ') form_set(f, old->values[i] + n + 1);
    }
}
void form_end(void)
{
    EACH(f) { free(f->value); f->value = NULL; }
    pkg = NULL;
}
const char *form_set_all(const char *list)
{
    static char one[1100];
    while (*list) {
        size_t n = strcspn(list, ";");
        if (n >= sizeof one) return tr("An answer is too long.");
        memcpy(one, list, n);
        one[n] = 0;
        char *value = strchr(one, '=');
        if (value) *value++ = 0;
        Field *f = value ? form_field(one) : NULL;
        if (!f) return fail("SET needs id=answer, and this can't be used", one);
        const char *err = form_set(f, value);
        if (err) return err;
        list += n + (list[n] != 0);
    }
    return NULL;
}
const char *form_missing_in(const Page *g)
{
    static char why[300];
    for (uint32_t i = 0; i < g->nfields; i++) if (g->fields[i].required && !*form_value(g->fields[i].id)) {
        snprintf(why, sizeof why, tr("Please fill in \"%.100s\"."), g->fields[i].label);
        return why;
    }
    return NULL;
}
const char *form_missing(void)
{
    const char *err = NULL;
    for (uint32_t i = 0; pkg && i < pkg->npages && !err; i++) if (!pkg->pages[i].skip) err = form_missing_in(&pkg->pages[i]);
    return err;
}
void form_record(Text *t) { EACH(f) text_add(t, "value %s %s\n", f->id, form_value(f->id)); }
