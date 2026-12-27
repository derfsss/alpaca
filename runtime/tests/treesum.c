/* Prints one line for each drawer given: its entries and a sum over names, sizes, bits, dates, comments and contents.
   The order of the entries doesn't matter. With -v also each entry. */
#include "../src/sha256.h"
#include "../src/util.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <string.h>
static uint8_t sum[32];
static int count, verbose, nodates, logs;
static const char *written = "";
static void tree(const char *path)
{
    struct ExamineData *x;
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, path, EX_DoCurrentDir, FALSE, TAG_DONE);
    while (d && (x = IDOS->ExamineDir(d))) {
        char p[PATHLEN], line[PATHLEN + 200], h[65] = "drawer";
        if (!strcmp(path, "SYS:Alpaca") && !strcmp(x->Name, "logs")) { logs = 1; continue; }     /* they differ each time, and stay after a failure */
        uint8_t sha[32];
        Sha256 s;
        int dir = EXD_IS_DIRECTORY(x), nodate = dir || nodates || !strcmp(x->Name, written) || !strncmp(x->Name, "conv", 4);   /* conv...: written while testing */
        strlcpy(p, path, sizeof p);
        IDOS->AddPart(p, x->Name, sizeof p);
        if (!dir) { if (hash_file(p, sha)) hex(sha, h); else strlcpy(h, "UNREADABLE", sizeof h); }
        snprintf(line, sizeof line, "%s %lld %02lx %ld.%ld.%ld \"%s\" %.16s", p, dir ? 0LL : (long long)x->FileSize, (unsigned long)(x->Protection & 0xff),
                 nodate ? 0L : (long)x->Date.ds_Days, nodate ? 0L : (long)x->Date.ds_Minute, nodate ? 0L : (long)x->Date.ds_Tick, x->Comment ? x->Comment : "", h);
        if (verbose) puts(line);
        sha256_init(&s); sha256_add(&s, line, strlen(line)); sha256_end(&s, sha);
        for (int i = 0; i < 32; i++) sum[i] ^= sha[i];
        count++;
        if (dir) tree(p);
    }
    if (d) IDOS->ReleaseDirContext(d);
}
int main(int c, char **v)
{
    for (int i = 1; i < c; i++) {
        if (!strcmp(v[i], "-v")) { verbose = 1; continue; }
        if (!strcmp(v[i], "-n")) { nodates = 1; continue; }      /* for the drawers after it */
        if (!strcmp(v[i], "-w") && i + 1 < c) { written = v[++i]; continue; }   /* written when installing, so its date changes */
        if (!strcmp(v[i], "-f")) {                               /* save these volumes to the disk, and nothing else */
            while (++i < c) printf("saved %s %d\n", v[i], IDOS->FlushVolume(v[i]) != 0);
            break;
        }
        if (!strcmp(v[i], "-t") && i + 1 < c) { puts(v[++i]); continue; } /* a title. The Shell's own Echo comes too late */
        if (!strcmp(v[i], "-s") && i + 1 < c) { IExec->DebugPrintF("alpaca-test: %s\n", v[++i]); continue; } /* to the serial port */
        char h[65];
        memset(sum, 0, 32); count = logs = 0;
        int there = look(v[i], NULL);
        tree(v[i]);
        if (logs && !count) there = 0;                           /* only for the logs */
        hex(sum, h);
        printf("tree %s %s %d %.16s\n", v[i], there ? "exists" : "missing", count, h);
    }
    return 0;
}
