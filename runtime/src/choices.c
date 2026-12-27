#include "choices.h"
#include "language.h"
#include <proto/dos.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char INCOMPLETE[] = "Please write the complete name of the drawer, for example Work:MyDrawer.";

void choices_start(Package *p, const Record *old)
{
    p->keep = BESIDE; p->keep_in[0] = 0;
    if (old && old->backups) choices_backups(p, old->backups);
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        Component *c = &p->components[i];
        size_t n = strlen(c->id);
        if (!*c->own) continue;
        strlcpy(c->where, c->own, sizeof c->where);
        char v[256];
        if (!volume_of(c->own, v, sizeof v) || !look(v, NULL)) {                   /* such as SDK: on an Amiga that has none */
            const char *rest = strchr(c->own, ':') + 1;
            snprintf(c->where, sizeof c->where, "%s%s", look("Work:", NULL) ? "Work:" : "SYS:", *rest ? rest : c->name);
        }
        for (uint32_t k = 0; old && k < old->nowns; k++)
            if (!strncmp(old->owns[k], c->id, n) && old->owns[k][n] == ' ') strlcpy(c->where, old->owns[k] + n + 1, sizeof c->where);
    }
    IDOS->SetIoErr(0);
}

const char *choices_drawers(Package *p, const char *list)
{
    static char one[1100];
    while (*list) {
        size_t n = strcspn(list, ";");
        if (n >= sizeof one) return tr("An answer is too long.");
        memcpy(one, list, n);
        one[n] = 0;
        char *to = strchr(one, '=');
        uint32_t i = 0;
        if (to) *to++ = 0;
        while (to && i < p->ncomponents && (!*p->components[i].own || strcmp(p->components[i].id, one))) i++;
        if (!to || i == p->ncomponents) return fail("DRAWERS needs component=drawer, and this can't be used", one);
        if (strlcpy(p->components[i].where, to, sizeof p->components[i].where) >= sizeof p->components[i].where) return tr("An answer is too long.");
        list += n + (list[n] != 0);
    }
    return NULL;
}

const char *choices_backups(Package *p, const char *what)
{
    if (same_name(what, "BESIDE")) p->keep = BESIDE;
    else if (same_name(what, "NONE")) p->keep = NOT_KEPT;
    else if (strchr(what, ':') && strlcpy(p->keep_in, what, sizeof p->keep_in) < sizeof p->keep_in) p->keep = IN_DRAWER;
    else return "BACKUPS can be BESIDE, NONE or the complete name of a drawer.";
    return NULL;
}

void choices_record(const Package *p, const uint8_t *selected, Text *t)
{
    if (p->flags & ASK_BACKUPS) text_add(t, "backups %s\n", p->keep == BESIDE ? "beside" : p->keep == NOT_KEPT ? "none" : p->keep_in);
    for (uint32_t i = 0; i < p->ncomponents; i++)
        if (*p->components[i].own && selected[i]) text_add(t, "own %s %s\n", p->components[i].id, p->components[i].where);
}

static int plain(const char *s) { for (; *s; s++) if ((unsigned char)*s < 32) return 0; return 1; }     /* records are lines of text */

void choices_unplace(Package *p)
{
    for (uint32_t i = 0; i < p->nfiles; i++) {
        File *f = &p->files[i];
        if (f->placed) free((char *)f->name);
        f->placed = 0;
        f->name = f->packed;
    }
}

const char *choices_place(Package *p, const uint8_t *selected, const char *drawer)
{
    static char full[PATHLEN];
    choices_unplace(p);
    if ((p->flags & ASK_BACKUPS) && p->keep == IN_DRAWER) {
        if (!strchr(p->keep_in, ':')) return INCOMPLETE;
        if (!plain(p->keep_in) || !full_path(p->keep_in, full, sizeof full) || strlcpy(p->keep_in, full, sizeof p->keep_in) >= sizeof p->keep_in || look(full, NULL) == IS_FILE) return fail("This drawer can't be used", p->keep_in);
    }
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        Component *c = &p->components[i];
        if (!*c->own || !selected[i]) continue;
        if (!strchr(c->where, ':')) return INCOMPLETE;
        if (!plain(c->where) || !full_path(c->where, full, sizeof full) || strlcpy(c->where, full, sizeof c->where) >= sizeof c->where || look(full, NULL) == IS_FILE) return fail("This drawer can't be used", c->where);
        int twice = same_name(c->where, drawer);
        for (uint32_t k = 0; k < i && !twice; k++) twice = *p->components[k].own && selected[k] && same_name(c->where, p->components[k].where);
        if (twice) { IDOS->SetIoErr(0); return fail("Each part needs a drawer of its own, and this one is used twice", c->where); }
    }
    for (uint32_t i = 0; i < p->nfiles; i++) {
        File *f = &p->files[i];
        const Component *c = f->component < p->ncomponents ? &p->components[f->component] : NULL;
        size_t n = c ? strlen(c->id) : 0;
        if (!c || !*c->own || !selected[f->component] || f->packed[0] != '{' || strncmp(f->packed + 1, c->id, n) || strncmp(f->packed + 1 + n, "}/", 2)) continue;
        if (strlcpy(full, c->where, sizeof full) >= sizeof full || !IDOS->AddPart(full, f->packed + n + 3, sizeof full)) return "A file name is too long.";
        char *name = strdup(full);
        if (!name) return NO_MEMORY;
        f->name = name;
        f->placed = 1;
    }
    IDOS->SetIoErr(0);
    return NULL;
}
