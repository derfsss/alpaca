/* Alpaca's runtime: the program at the front of every installer, and the shared copy that uninstalls.
   Without arguments, and from Workbench, it opens a window. */
#include "install.h"
#include "journal.h"
#include "record.h"
#include "window.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <workbench/startup.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char version[] __attribute__((used)) = "$VER: Alpaca runtime " VERSION " (" DATE ")";
static const char stack[] __attribute__((used)) = "$STACK: 131072";

/* The full path of the file this program was started from. */
static int own_path(char *path, int size)
{
    char name[1024];
    if (!IDOS->GetCliProgramName(name, sizeof name)) return 0;
    BPTR home = IDOS->GetProgramDir();
    return home && IDOS->NameFromLock(home, path, size) && IDOS->AddPart(path, IDOS->FilePart(name), size);
}

static const char *protection(uint32_t bits, char out[9])
{
    for (int i = 0; i < 8; i++) {
        int bit = 7 - i, set = (bits >> bit) & 1;
        out[i] = (bit > 3 ? set : !set) ? "hsparwed"[i] : '-';
    }
    out[8] = 0;
    return out;
}

enum { TO, UNINSTALL, COMPONENTS, LIST, CHECK, INSTALLED, DRYRUN, OLDER, FORGET, QUIET, ARGS };
#define TEMPLATE "TO,UNINSTALL/K,COMPONENTS/K,LIST/S,CHECK/S,INSTALLED/S,DRYRUN/S,OLDER/S,FORGET/S,QUIET/S"

static void shell_say(const char *t) { puts(t); }
static void shell_progress(const char *what, uint64_t done, uint64_t total)
{
    static char last[256];
    (void)done; (void)total;
    if (strncmp(last, what, sizeof last - 1)) puts(what);
    strlcpy(last, what, sizeof last);
}

/* "all", or ids with commas between them. Required ones are always installed. */
static const char *choose(const Package *p, const char *list, uint8_t *selected)
{
    int all = same_name(list, "all");
    for (uint32_t i = 0; i < p->ncomponents; i++) selected[i] = all || p->components[i].required;
    while (!all && *list) {
        size_t n = strcspn(list, ",");
        uint32_t i = 0;
        while (i < p->ncomponents && (strncmp(p->components[i].id, list, n) || p->components[i].id[n])) i++;
        if (i == p->ncomponents) return "There is no such component. LIST shows them.";
        selected[i] = 1;
        list += n + (list[n] != 0);
    }
    return NULL;
}

static const char *work(Package *p, LONG *a)
{
    char bits[9];
    const char *err = NULL;
    int quiet = a[QUIET] != 0;
    if (a[INSTALLED]) { record_list(); return NULL; }
    if (!a[UNINSTALL]) {                                         /* nothing at all happens before the package is known to be good */
        if (!quiet) printf("%s %s\n", p->name, p->version);
        if (a[LIST]) {
            for (uint32_t i = 0; i < p->ncomponents; i++) {
                const Component *c = &p->components[i];
                printf("\n%s (%s%s)\n", c->name, c->id, c->required ? "" : c->selected ? ", optional" : ", optional, not chosen at first");
                for (uint32_t k = 0; k < p->nfiles; k++)
                    if (p->files[k].component == i)
                        printf("%s %10llu %s\n", protection(p->files[k].protection, bits), (unsigned long long)p->files[k].size, p->files[k].name);
            }
            return NULL;
        }
        if ((err = package_check(p))) return err;
        if (a[CHECK]) { say("The installer is complete and undamaged."); return NULL; }
    }
    if (!lock_home()) return fail("Another installation is running, or this drawer can't be used", HOME);
    Job job = {0};
    uint8_t *selected = calloc(p->ncomponents + 1, 1);
    if (!selected) err = NO_MEMORY;
    if (!err) err = journal_recover(a[FORGET] != 0);
    if (!err && a[UNINSTALL]) err = job_uninstall(&job, (const char *)a[UNINSTALL]);
    else if (!err) {
        Record old;
        int had = record_read(p->id, &old);
        default_selection(p, had == 1 ? &old : NULL, selected);
        record_free(&old);
        if (a[COMPONENTS]) err = choose(p, (const char *)a[COMPONENTS], selected);
        if (!err) err = job_install(&job, p, (const char *)a[TO], selected, a[OLDER] != 0);
    }
    if (!err && a[DRYRUN]) { job_show(&job); say("Nothing was changed."); }
    else if (!err && !(err = job_run(&job))) say(a[UNINSTALL] ? "Uninstalled." : "Installed.");
    job_free(&job);
    free(selected);
    unlock_home();
    return err;
}

int main(int argc, char **argv)
{
    static char path[PATHLEN];
    static Package p;
    LONG a[ARGS] = {0};
    int rc = RETURN_OK, window = argc == 0;
    struct RDArgs *rd = NULL;
    if (window) {
        struct WBArg *me = ((struct WBStartup *)argv)->sm_ArgList;
        if (!IDOS->NameFromLock(me->wa_Lock, path, sizeof path) || !IDOS->AddPart(path, me->wa_Name, sizeof path)) path[0] = 0;
    } else {
        if (!(rd = IDOS->ReadArgs(TEMPLATE, a, NULL))) { IDOS->PrintFault(IDOS->IoErr(), "Alpaca"); return RETURN_FAIL; }
        window = 1;                                              /* without any argument */
        for (int i = 0; i < ARGS; i++) if (a[i]) window = 0;
        if (!own_path(path, sizeof path)) path[0] = 0;
    }
    APTR old = IDOS->SetProcWindow((APTR)-1);                    /* no "please insert volume" windows */
    const char *err = NULL;
    if (!a[UNINSTALL] && !a[INSTALLED]) err = *path ? package_open(&p, path) : "The installer could not find its own file.";
    if (window && err) window_message(err);
    else if (window) rc = window_install(&p);
    else {
        if (!a[QUIET]) progress = shell_progress;
        say = shell_say;
        if (!err) err = work(&p, a);
        if (err) puts(err);
    }
    if (err) rc = RETURN_FAIL;
    package_close(&p);
    IDOS->SetProcWindow(old);
#ifdef ALPACA_TEST
    if (!window) printf("steps %d\n", test_steps);
#endif
    if (rd) IDOS->FreeArgs(rd);
    return rc;
}
