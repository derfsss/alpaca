/* Opens things in every way that AlpacaTrace should see. Run by tests/trace.txt. */
#include <proto/dos.h>
#include <proto/elf.h>
#include <proto/exec.h>
#include <proto/intuition.h>
#include <dos/dostags.h>
#include <stdio.h>
#include <string.h>
static void say(const char *what, int ok) { printf("%-24s %s\n", what, ok ? "yes" : "no"); }
int main(int argc, char **argv)
{
    if (argc > 1 && !strcmp(argv[1], "many")) {                  /* more than the tracer has room for */
        int n = 0;
        for (int i = 0; i < 100000; i++) { BPTR l = IDOS->Lock("PROGDIR:data/lock", SHARED_LOCK); n += l != 0; IDOS->UnLock(l); }
        printf("many %d\n", n);
        return 0;
    }
    if (argc > 1 && !strcmp(argv[1], "wait")) { IDOS->Lock("PROGDIR:data/before", SHARED_LOCK); puts(IExec->Wait(SIGBREAKF_CTRL_C) ? "stopped" : ""); return 0; }
    if (argc > 1 && !strcmp(argv[1], "crash")) { IDOS->Lock("PROGDIR:data/before", SHARED_LOCK); *(volatile int *)4 = 1; }
    if (argc > 1 && !strcmp(argv[1], "inside")) { IDOS->Lock("PROGDIR:data/before", SHARED_LOCK); IExec->OpenDevice("timer.device", 0, (struct IORequest *)4, 0); }
    if (argc > 1) { FILE *f = fopen("PROGDIR:data/child", "r"); say("child", f != NULL); if (f) fclose(f); return 0; }
    struct Library *b;
    say("library", (b = IExec->OpenLibrary("asl.library", 50)) != NULL); IExec->CloseLibrary(b);
    say("missing library", (b = IExec->OpenLibrary("alpaca-none.library", 50)) != NULL);
    say("own library", (b = IExec->OpenLibrary("PROGDIR:own.library", 0)) != NULL);
    Class *c;
    struct ClassLibrary *k = IIntuition->OpenClass("gadgets/button.gadget", 50, &c);
    say("class", k != NULL); if (k) IIntuition->CloseClass(k);
    say("missing class", (k = IIntuition->OpenClass("gadgets/alpaca-none.gadget", 50, &c)) != NULL);
    struct MsgPort *p = IExec->AllocSysObjectTags(ASOT_PORT, TAG_DONE);
    struct IORequest *io = IExec->AllocSysObjectTags(ASOT_IOREQUEST, ASOIOR_ReplyPort, p, ASOIOR_Size, 100, TAG_DONE);
    say("missing device", !IExec->OpenDevice("alpaca-none.device", 0, io, 0));
    IExec->FreeSysObject(ASOT_IOREQUEST, io); IExec->FreeSysObject(ASOT_PORT, p);
    FILE *f = fopen("PROGDIR:data/fopen", "r"); say("fopen", f != NULL); if (f) fclose(f);
    f = fopen("PROGDIR:data/none", "r"); say("missing file", f != NULL);
    f = fopen("PROGDIR:data/written", "w"); say("written", f != NULL); if (f) fclose(f);
    BPTR h = IDOS->Open("PROGDIR:data/open", MODE_OLDFILE); say("Open", h != 0); if (h) IDOS->Close(h);
    h = IDOS->FOpen("PROGDIR:data/FOpen2", MODE_OLDFILE, 0); say("FOpen", h != 0); if (h) IDOS->FClose(h);
    BPTR l = IDOS->Lock("PROGDIR:data/lock", SHARED_LOCK); say("Lock", l != 0);
    h = l ? IDOS->OpenFromLock(l) : 0; say("OpenFromLock", h != 0); if (h) IDOS->Close(h);
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, "PROGDIR:data/examine", TAG_DONE); say("ExamineObject", x != NULL);
    if (x) IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    BPTR s = IDOS->LoadSeg("PROGDIR:data/seg"); say("LoadSeg", s != 0); if (s) IDOS->UnLoadSeg(s);
    say("missing LoadSeg", IDOS->LoadSeg("PROGDIR:data/noseg") != 0);
    Elf32_Handle e = NULL;
    IDOS->GetSegListInfoTags(IDOS->GetProcSegList(NULL, GPSLF_RUN), GSLI_ElfHandle, &e, TAG_DONE);
    if (e) e = IElf->OpenElfTags(OET_ElfHandle, e, TAG_DONE);
    APTR o = e ? IElf->DLOpen(e, "libopens2.so", 0) : NULL; say("DLOpen", o != NULL); if (o) IElf->DLClose(e, o);
    say("missing DLOpen", e && IElf->DLOpen(e, "libopens-none.so", 0) != NULL);
    if (e) IElf->CloseElfTags(e, CET_ReClose, TRUE, TAG_DONE);
    IDOS->SystemTags("Test:tr/opens child", TAG_DONE);
    IDOS->SystemTags("Run >NIL: Test:tr/opens child", TAG_DONE);
    return 0;
}
