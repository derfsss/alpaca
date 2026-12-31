#include "restart.h"
#include "machine.h"
#include <exec/execbase.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <string.h>
#include <strings.h>

int restart_wanted;

int restart_kind(const char *word) { return !strcmp(word, "cold") ? RESTART_COLD : !strcmp(word, "warm") ? RESTART_WARM : 0; }

/* After ColdReboot() the graphics card of an A1222 doesn't start, and its screen stays black. After IceColdReboot() it does. */
int restart_here(int kind) { return kind == RESTART_WARM && machine_is("a1222") ? RESTART_COLD : kind; }

static int starts(const char *name, const char *with) { return !strncasecmp(name, with, strlen(with)); }

void restart_plan(Job *o)
{
    static const char *const at_start[] = {"DEVS:Monitors/", "SYS:Devs/Monitors/", "DEVS:DOSDrivers/", "SYS:Devs/DOSDrivers/", "SYS:WBStartup/"};
    Package *p = o->p;
    int changed = o->fresh || o->replaced || o->mended || o->removed;
    for (uint32_t i = 0; i < p->nfiles; i++) {
        const File *f = &p->files[i];
        int kind = 0;
        if (!o->todo[i]) continue;
        if (f->restart != RESTART_AUTO) kind = f->restart == RESTART_NONE ? 0 : f->restart;
        else if (starts(f->name, "SYS:Kickstart/")) kind = RESTART_COLD;     /* a warm restart doesn't load these again */
        else for (unsigned k = 0; k < sizeof at_start / sizeof *at_start; k++)
            if (o->todo[i] == REPLACES && starts(f->name, at_start[k])) kind = RESTART_WARM;
        if (kind > o->restart) o->restart = kind;
    }
    for (uint32_t i = 0; i < p->nactions; i++) {
        const Action *a = &p->actions[i];
        if (a->kind != DO_RESTART || !is_chosen(o->selected, a->component)) continue;
        int kind = restart_kind(a->b);
        if (kind > o->uninstall_restart) o->uninstall_restart = kind;
        if ((changed || a->script) && kind > o->restart) o->restart = kind;
    }
    o->restart = restart_here(o->restart);
    o->must_restart = o->restart != 0;
}

/* The version in memory of the library or device of this file, or 0 if there is none. With flush, one that nobody uses is
   removed first: AmigaOS does that by itself only sometimes. */
static int in_memory(const char *name, char version[16], int flush)
{
    struct ExecBase *b = (struct ExecBase *)IExec->Data.LibBase;
    int found = 0;
    IExec->Forbid();
    for (int device = 0; device < 2; device++) {
        struct List *list = device ? &b->DeviceList : &b->LibList;
        struct Library *l = (struct Library *)IExec->FindName(list, name);
        if (l && flush && !l->lib_OpenCnt) {
            if (device) IExec->RemDevice((struct Device *)l); else IExec->RemLibrary(l);
            l = (struct Library *)IExec->FindName(list, name);
        }
        if (l) { snprintf(version, 16, "%u.%u", l->lib_Version, l->lib_Revision); found = 1; break; }
    }
    IExec->Permit();
    return found;
}

static int is_library(const char *name)
{
    static const char *const ends[] = {".library", ".gadget", ".image", ".class", ".datatype"};
    const char *dot = strrchr(name, '.');
    for (unsigned i = 0; dot && i < sizeof ends / sizeof *ends; i++) if (!strcasecmp(dot, ends[i])) return 1;
    return 0;
}

/* A file that replaced another one: does the next program still get the old version? */
static void look_at(Job *o, const char *path, int *waited)
{
    char ours[16], theirs[16];
    const char *name = IDOS->FilePart(path);
    int before = in_memory(name, theirs, 0), known, old;
    if (!before && !is_library(name)) return;
    known = file_version(path, ours);
    /* Somebody has loaded it already. With the same version that isn't certain: the old one can be for another processor. */
    if (before && known && version_compare(theirs, ours) > 0) return;
    old = in_memory(name, theirs, 1);
    if (!old && is_library(name) && known) {
        /* AmigaOS keeps programs and libraries that nobody uses for some minutes, and takes a new file for the old one if
           they are alike enough. So only loading it shows which one the next program gets, and only after a moment. */
        if (!(*waited)++) IDOS->Delay(100);
        struct Library *l = IExec->OpenLibrary(path, 0);
        if (l) {
            snprintf(theirs, sizeof theirs, "%u.%u", l->lib_Version, l->lib_Revision);
            old = version_compare(theirs, ours) < 0;
            IExec->CloseLibrary(l);
            in_memory(name, theirs, 1);
        } else old = before;
    } else if (!old) old = before;                               /* it was there, and nothing shows that the new one comes next */
    if (!old) return;
    o->restart = restart_here(RESTART_WARM);
    text_add(&o->in_use, "%s%s", o->in_use.len ? ", " : "", name);
}

void restart_look(Job *o)
{
    static char path[PATHLEN];
    Package *p = o->p;
    int waited = 0;
    if (!p || o->must_restart) return;
    for (uint32_t i = 0; i < p->nfiles; i++)
        if (o->todo[i] == REPLACES && p->files[i].restart == RESTART_AUTO && place(path, o->drawer, p->files[i].name)) look_at(o, path, &waited);
    for (uint32_t i = 0; i < o->ntransfers; i++) if (o->transfers[i].replaces) look_at(o, o->transfers[i].to, &waited);
    IDOS->SetIoErr(0);
}

const char *restart_text(const Job *o)
{
    static char t[1000];
    if (!o->restart) return NULL;
    if (!o->p || o->must_restart) {
        const char *a = o->p && o->restart == RESTART_COLD ?
            translate("The Amiga needs a cold restart to finish the installation, as if it was switched off and on. Save your work in other programs first.") : o->p ? translate("The Amiga has to be restarted to finish the installation. Save your work in other programs first.") :
            translate("Restart the Amiga to finish uninstalling. Save your work in other programs first.");
        if (o->restart != RESTART_COLD) return a;
        snprintf(t, sizeof t, "%.400s %.400s", a, translate("If nothing happens for a minute after that, switch the Amiga off and on again. Alpaca has finished."));     /* a cold restart hangs QEMU */
        return t;
    }
    snprintf(t, sizeof t, translate("This Amiga may still use the old version of: %.600s. After a restart it uses the new one. Save your work in other programs first."), o->in_use.s ? o->in_use.s : "?");
    return t;
}

void restart_now(int kind)
{
    /* After uninstalling the last program, only our own use of it keeps this drawer. */
    if (look(HOME, NULL) && !look(SHARED, NULL)) {
        IDOS->UnLock(IDOS->SetProgramDir(IDOS->Lock("SYS:", SHARED_LOCK)));
        IDOS->Delete(HOME);
    }
#ifdef ALPACA_TEST
    printf("test: %s restart\n", kind == RESTART_COLD ? "cold" : "warm");
#else
    /* The installation is on the disk already. This is for what was tidied up since, and for other programs' files. */
    Text names = {0};
    struct DosList *d = IDOS->LockDosList(LDF_VOLUMES | LDF_READ);
    while ((d = IDOS->NextDosEntry(d, LDF_VOLUMES))) {
        char name[110];
        if (IDOS->CopyStringBSTRToC(d->dol_Name, name, sizeof name) < (int32)sizeof name - 2) text_add(&names, "%s:\n", name);
    }
    IDOS->UnLockDosList(LDF_VOLUMES | LDF_READ);
    for (char *n = names.bad ? NULL : names.s, *end; n && (end = strchr(n, '\n')); n = end + 1) { *end = 0; flush_volume(n); }
    text_free(&names);
    IDOS->Delay(100);
    if (kind == RESTART_COLD) IExec->IceColdReboot(); else IExec->ColdReboot();
    IDOS->Delay(500);                                            /* an X5000 comes back from the call before it restarts */
#endif
}
