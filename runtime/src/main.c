/* Alpaca's runtime: the program at the front of every installer. Stage 1 works from the Shell. */
#include "package.h"
#include "unpack.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/intuition.h>
#include <workbench/startup.h>
#include <stdio.h>
#include <string.h>

static const char version[] __attribute__((used)) = "$VER: Alpaca runtime " VERSION " (" DATE ")";
static const char stack[] __attribute__((used)) = "$STACK: 131072";

/* The full path of the file this program was started from. */
static int own_path(int argc, char **argv, char *path, int size)
{
    char name[1024];
    if (argc == 0) strlcpy(name, ((struct WBStartup *)argv)->sm_ArgList[0].wa_Name, sizeof name);
    else if (!IDOS->GetCliProgramName(name, sizeof name)) return 0;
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

int main(int argc, char **argv)
{
    static char path[2048];
    Package p;
    LONG args[4] = {0};
    char bits[9];
    int rc = RETURN_FAIL;
    if (argc == 0) {
        struct EasyStruct es = {.es_StructSize = sizeof es, .es_Title = (STRPTR)"Alpaca",
            .es_TextFormat = (STRPTR)"This early version works from the Shell only.", .es_GadgetFormat = (STRPTR)"OK"};
        IIntuition->EasyRequest(NULL, &es, NULL, NULL);
        return RETURN_FAIL;
    }
    struct RDArgs *rd = IDOS->ReadArgs("TO,LIST/S,CHECK/S,QUIET/S", args, NULL);
    if (!rd) { IDOS->PrintFault(IDOS->IoErr(), "Alpaca"); return RETURN_FAIL; }
    int quiet = args[3] != 0;

    const char *err = own_path(argc, argv, path, sizeof path) ? package_open(&p, path) : "The installer could not find its own file.";
    if (!err) {
        if (!quiet) printf("%s %s\n", p.name, p.version);
        if (args[1]) {
            for (uint32_t i = 0; i < p.nfiles; i++)
                printf("%s %10llu %s\n", protection(p.files[i].protection, bits), (unsigned long long)p.files[i].size, p.files[i].name);
        } else if (!args[0] && !args[2]) {
            err = "Say where to install, for example: TO Work:MyDrawer";
        } else {
            err = package_check(&p, quiet);
            if (!err && args[0]) err = unpack(&p, (const char *)args[0], quiet);
            if (!err && !quiet) puts(args[0] ? "Installed." : "The installer is complete and undamaged.");
        }
        package_close(&p);
    }
    if (err) printf("%s\n", err);
    else rc = RETURN_OK;
    IDOS->FreeArgs(rd);
    return rc;
}
