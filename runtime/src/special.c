#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <proto/dos.h>
#include "special.h"

static const char STARTS[] = "AmigaOS needs the files in this drawer to start. A wrong one can keep your Amiga from starting.";
static const char OTHERS[] = "Other programs can use the files in this drawer. A wrong one can keep them from working.";
static const char SHARES[] = "AmigaOS and all programs use the files in this drawer. A wrong one can keep them from working.";
/* With everything in them. builder/src/places.rs has the same list, and a test compares them. */
static const struct { const char *at, *why; } special[] = {
    {"SYS:S", STARTS}, {"S:", STARTS},
    {"SYS:Kickstart", STARTS},
    {"SYS:Devs", STARTS}, {"DEVS:", STARTS},
    {"SYS:L", STARTS}, {"L:", STARTS},
    {"SYS:Libs", STARTS}, {"LIBS:", STARTS},
    {"SYS:C", STARTS}, {"C:", STARTS},
    {"SYS:Classes", SHARES}, {"CLASSES:", SHARES},
    {"SYS:SObjs", SHARES}, {"SOBJS:", SHARES},
    {"SYS:System", SHARES},
};
enum { PLACES = sizeof special / sizeof *special };

typedef struct { char *raw, *shown; const char *why; Text files; uint32_t n; } Drawer;
typedef struct { Drawer *l; uint32_t n, most; char *at[PLACES], sys[PATHLEN]; int bad; } Found;

/* Is path this drawer, or in it? */
static int within(const char *path, const char *drawer)
{
    size_t n = strlen(drawer);
    return n && !strncasecmp(path, drawer, n) && (drawer[n - 1] == ':' || !path[n] || path[n] == '/');
}

static const char REPLACED[] = " (replaces the one that is there)", CHANGED[] = " (is changed)";
static Drawer *drawer_of(Found *f, const Job *o, const char *path)
{
    static char raw[PATHLEN], full[PATHLEN], shown[PATHLEN];
    size_t own = strlen(o->drawer);
    if (own && o->drawer[own - 1] != ':' && within(path, o->drawer) && path[own] == '/') strlcpy(raw, o->drawer, sizeof raw);    /* the program's drawer counts as one */
    else { strlcpy(raw, path, sizeof raw); *IDOS->PathPart(raw) = 0; }
    for (uint32_t i = f->n; i-- > 0;) if (same_name(f->l[i].raw, raw)) return &f->l[i];
    if (!full_path(raw, full, sizeof full)) strlcpy(full, raw, sizeof full);
    const char *why = same_name(full, f->sys) ? SHARES : NULL;   /* the top of the volume itself, not all that is on it */
    for (int i = 0; i < PLACES && !why; i++) if (within(full, f->at[i])) {
        why = special[i].why;
        /* AmigaOS starts without what is deeper in LIBS:, such as LIBS:Mesa. */
        const char *name = strchr(special[i].at, ':') + 1;
        if ((!strcasecmp(name, "Libs") || !strcasecmp(special[i].at, "LIBS:")) && full[strcspn(full, ":")] && strlen(full) > strlen(f->at[i]) + 1) why = OTHERS;
    }
    if (within(full, f->sys)) snprintf(shown, sizeof shown, "SYS:%s", full + strlen(f->sys)); else strlcpy(shown, full, sizeof shown);
    Drawer *l = realloc(f->l, (f->n + 1) * sizeof *l);
    if (!l) { f->bad = 1; return NULL; }
    f->l = l;
    l += f->n;
    *l = (Drawer){.raw = strdup(raw), .shown = strdup(shown), .why = why};
    if (!l->raw || !l->shown) { free(l->raw); free(l->shown); f->bad = 1; return NULL; }
    f->n++;
    return l;
}

static void add(Found *f, const Job *o, const char *path, const char *note)
{
    if (f->bad) return;
    Drawer *d = drawer_of(f, o, path);
    if (!d || !d->why || (++d->n > f->most && f->most)) return;
    size_t own = strlen(d->raw);
    const char *name = within(path, d->raw) ? path + own + (path[own] == '/') : IDOS->FilePart(path);
    text_add(&d->files, "%s%.200s%s", d->files.len ? "\n" : "", name, note ? translate(note) : "");
}

int special_ask(const Job *o, uint32_t most, int (*agree)(const char *, const char *, const char *))
{
    static char path[PATHLEN];
    Found f = {.most = most};
    int ok = 1;
    if (!o->p) return 1;
    if (!full_path("SYS:", f.sys, sizeof f.sys)) strcpy(f.sys, "SYS:");
    for (int i = 0; i < PLACES; i++) {
        if (!full_path(special[i].at, path, sizeof path)) strlcpy(path, special[i].at, sizeof path);
        if (!(f.at[i] = strdup(path))) f.bad = 1;
    }
    for (uint32_t i = 0; i < o->p->nfiles && !f.bad; i++) {
        /* The icon of the program's drawer lies beside it, where the user wants the drawer. */
        if (!o->todo[i] || !strcmp(o->p->files[i].name, "{drawer}.info") || !place(path, o->drawer, o->p->files[i].name)) continue;
        add(&f, o, path, o->todo[i] == REPLACES ? REPLACED : NULL);
    }
    for (uint32_t i = 0; i < o->ntransfers; i++) add(&f, o, o->transfers[i].to, o->transfers[i].replaces ? REPLACED : NULL);
    for (uint32_t i = 0; i < o->nedits; i++) if (!o->edits[i].starts) add(&f, o, o->edits[i].path, o->edits[i].swap >= 0 ? CHANGED : NULL);
    IDOS->SetIoErr(0);
    for (uint32_t i = 0; i < f.n && ok && !f.bad; i++) {
        Drawer *d = &f.l[i];
        if (!d->why) continue;
        if (most && d->n > most) { text_add(&d->files, "\n"); text_add(&d->files, translate("and %lu more"), (unsigned long)(d->n - most)); }
        if (d->files.bad) f.bad = 1; else ok = agree(d->shown, d->why, d->files.s);
    }
    for (uint32_t i = 0; i < f.n; i++) { free(f.l[i].raw); free(f.l[i].shown); text_free(&f.l[i].files); }
    for (int i = 0; i < PLACES; i++) free(f.at[i]);
    free(f.l);
    return f.bad ? -1 : ok;
}
