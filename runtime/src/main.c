/* Alpaca's runtime: the program at the front of every installer, and the shared copy that uninstalls.
   Until stage 3 it works from the Shell. */
#include "install.h"
#include "journal.h"
#include "record.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/intuition.h>
#include <workbench/startup.h>
#include <stdio.h>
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

enum { TO, UNINSTALL, LIST, CHECK, INSTALLED, DRYRUN, OLDER, FORGET, QUIET, ARGS };
#define TEMPLATE "TO,UNINSTALL/K,LIST/S,CHECK/S,INSTALLED/S,DRYRUN/S,OLDER/S,FORGET/S,QUIET/S"

static const char *work(LONG *a)
{
    static char path[PATHLEN];
    static Package p;
    char bits[9];
    Options o = {(const char *)a[TO], a[DRYRUN] != 0, a[OLDER] != 0, a[QUIET] != 0};
    const char *err;
    if (a[INSTALLED]) { record_list(); return NULL; }
    int changes = a[UNINSTALL] || (!a[LIST] && !a[CHECK]);
    if (!a[UNINSTALL]) {                                         /* nothing at all happens before the package is known to be good */
        if (!own_path(path, sizeof path)) return "The installer could not find its own file.";
        if ((err = package_open(&p, path))) return err;
        if (!o.quiet) printf("%s %s\n", p.name, p.version);
        if (a[LIST]) {
            for (uint32_t i = 0; i < p.nfiles; i++)
                printf("%s %10llu %s\n", protection(p.files[i].protection, bits), (unsigned long long)p.files[i].size, p.files[i].name);
            return NULL;
        }
        if ((err = package_check(&p, o.quiet))) return err;
        if (!changes) { if (!o.quiet) puts("The installer is complete and undamaged."); return NULL; }
    }
    if (!lock_home()) return fail("Another installation is running, or this drawer can't be used", HOME);
    err = journal_recover(o.quiet, a[FORGET] != 0);
    if (!err) err = a[UNINSTALL] ? uninstall((const char *)a[UNINSTALL], &o) : install(&p, &o);
    if (!err && !o.quiet) puts(o.dry ? "Nothing was changed." : a[UNINSTALL] ? "Uninstalled." : "Installed.");
    unlock_home();
    package_close(&p);
    return err;
}

int main(int argc, char **argv)
{
    (void)argv;
    LONG a[ARGS] = {0};
    if (argc == 0) {
        struct EasyStruct es = {.es_StructSize = sizeof es, .es_Title = (STRPTR)"Alpaca",
            .es_TextFormat = (STRPTR)"This early version works from the Shell only.", .es_GadgetFormat = (STRPTR)"OK"};
        IIntuition->EasyRequest(NULL, &es, NULL, NULL);
        return RETURN_FAIL;
    }
    struct RDArgs *rd = IDOS->ReadArgs(TEMPLATE, a, NULL);
    if (!rd) { IDOS->PrintFault(IDOS->IoErr(), "Alpaca"); return RETURN_FAIL; }
    APTR window = IDOS->SetProcWindow((APTR)-1);                 /* no "please insert volume" windows */
    const char *err = work(a);
    IDOS->SetProcWindow(window);
    if (err) printf("%s\n", err);
#ifdef ALPACA_TEST
    printf("steps %d\n", test_steps);
#endif
    IDOS->FreeArgs(rd);
    return err ? RETURN_FAIL : RETURN_OK;
}
