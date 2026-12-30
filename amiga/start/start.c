/* Runs before clib4's own start. Without clib4.library, or with one that is too old, that only prints a line, so after a double
 * click nothing at all would be seen. Here the user is told what is missing. Nothing of a C library may be used in this file.
 * build.sh puts it into a copy of clib4's crtbegin.o, whose _start is called clib4_first there. */
#define __NOLIBBASE__
#define __NOGLOBALIFACE__
#include <exec/exec.h>
#include <dos/dosextens.h>
#include <workbench/startup.h>
#include <intuition/intuition.h>
#include <interfaces/exec.h>
#include <interfaces/dos.h>
#include <interfaces/intuition.h>

/* VERSION and REVISION are those that clib4's own start asks for. build.sh finds them there. */
#define TEXT_(n) #n
#define TEXT(n) TEXT_(n)
#define NEEDS "Alpaca needs clib4.library " TEXT(VERSION) "." TEXT(REVISION) " or newer.\n"
#define WHERE "You can get it from os4depot.net:\ndevelopment/library/misc/clib4.lha"

int clib4_first(STRPTR args, int32 length, struct ExecBase *sys);

static struct Interface *get(struct ExecIFace *IExec, CONST_STRPTR name, struct Library **base)
{
    *base = IExec->OpenLibrary(name, 50);
    return *base ? IExec->GetInterface(*base, "main", 1, NULL) : NULL;
}
static void give(struct ExecIFace *IExec, struct Library *base, struct Interface *i)
{
    if (i) IExec->DropInterface(i);
    if (base) IExec->CloseLibrary(base);
}

int _start(STRPTR args, int32 length, struct ExecBase *sys)
{
    struct ExecIFace *IExec = (struct ExecIFace *)sys->MainInterface;
    struct Library *base = IExec->OpenLibrary("clib4.library", 0);
    LONG has[2] = {0, 0};
    if (base) { has[0] = base->lib_Version; has[1] = base->lib_Revision; IExec->CloseLibrary(base); }
    if (has[0] > VERSION || (has[0] == VERSION && has[1] >= REVISION)) return clib4_first(args, length, sys);

    struct Process *me = (struct Process *)IExec->FindTask(NULL);
    CONST_STRPTR text = base ? NEEDS "This Amiga has version %ld.%ld.\n\n" WHERE : NEEDS "This Amiga doesn't have it.\n\n" WHERE;
    if (me->pr_CLI) {
        struct DOSIFace *IDOS = (struct DOSIFace *)get(IExec, "dos.library", &base);
        if (IDOS) { IDOS->VPrintf(text, has); IDOS->PutStr("\n"); }
        give(IExec, base, (struct Interface *)IDOS);
        return RETURN_FAIL;
    }
    /* Workbench waits for its message, and unloads the program when it gets it back. */
    IExec->WaitPort(&me->pr_MsgPort);
    struct Message *m = IExec->GetMsg(&me->pr_MsgPort);
    struct IntuitionIFace *IIntuition = (struct IntuitionIFace *)get(IExec, "intuition.library", &base);
    if (IIntuition) {
        struct EasyStruct e = {sizeof e, 0, "Alpaca", text, "OK", NULL, NULL};
        IIntuition->EasyRequestArgs(NULL, &e, NULL, has);
    }
    give(IExec, base, (struct Interface *)IIntuition);
    IExec->Forbid();
    IExec->ReplyMsg(m);
    return RETURN_FAIL;
}
