/* Runs around clib4's own start. Without clib4.library, or with one that is too old, that only prints a line, so after a double
 * click nothing at all would be seen. Here the user is told what is missing. Nothing of a C library may be used in this file.
 * build.sh puts it into a copy of clib4's crtbegin.o. There _start is called clib4_first, and main is called clib4_main. */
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
int clib4_main(int count, char **args, char **env);
int main(int count, char **args, char **env);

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

/* What Workbench waits for. It unloads the program when it gets it back. */
static struct Message *message;
static struct MsgPort *workbench;
static BOOL started;

/* clib4 accepts its library, and calls this in place of main. From here on everything is as it would be without this file. */
int clib4_main(int count, char **args, char **env)
{
    started = TRUE;
    if (message) message->mn_ReplyPort = workbench;
    return main(count, args, env);
}

int _start(STRPTR args, int32 length, struct ExecBase *sys)
{
    struct ExecIFace *IExec = (struct ExecIFace *)sys->MainInterface;
    struct Process *me = (struct Process *)IExec->FindTask(NULL);
    /* If clib4's start gives up, some versions of it send the message back, and others don't. Without a port to go to it stays here,
     * so that the user can be told first. */
    if (!me->pr_CLI && (message = IExec->WaitPort(&me->pr_MsgPort))) { workbench = message->mn_ReplyPort; message->mn_ReplyPort = NULL; }

    /* clib4 comes first, and nothing is asked before. A version that opened and closed its library here first lost Workbench's message
     * on an X5000: clib4's start then waited for it for ever, and no window came. */
    int result = clib4_first(args, length, sys);
    if (started) return result;

    /* A library that is too old was opened just now, so it is still in the system's list. */
    LONG has[2] = {0, 0};
    IExec->Forbid();
    struct Library *base = (struct Library *)IExec->FindName(&sys->LibList, "clib4.library");
    if (base) { has[0] = base->lib_Version; has[1] = base->lib_Revision; }
    IExec->Permit();

    CONST_STRPTR text = base ? NEEDS "This Amiga has version %ld.%ld.\n\n" WHERE : NEEDS "This Amiga doesn't have it.\n\n" WHERE;
    if (me->pr_CLI) {
        struct DOSIFace *IDOS = (struct DOSIFace *)get(IExec, "dos.library", &base);
        if (IDOS) { IDOS->VPrintf(text, has); IDOS->PutStr("\n"); }
        give(IExec, base, (struct Interface *)IDOS);
        return RETURN_FAIL;
    }
    struct IntuitionIFace *IIntuition = (struct IntuitionIFace *)get(IExec, "intuition.library", &base);
    if (IIntuition) {
        struct EasyStruct e = {sizeof e, 0, "Alpaca", text, "OK", NULL, NULL};
        IIntuition->EasyRequestArgs(NULL, &e, NULL, has);
    }
    give(IExec, base, (struct Interface *)IIntuition);
    IExec->Forbid();
    message->mn_ReplyPort = workbench;
    IExec->ReplyMsg(message);
    return RETURN_FAIL;
}
