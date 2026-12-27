/* Lets a running AmiDock read its settings again, through its ARexx port. Without this it would only show a new object after
   the next start, and could write its settings over ours. ADDOBJECT isn't used, because AmiDock then writes the object itself,
   for a moment with another name. */
#include "entries.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/rexxsyslib.h>
#include <rexx/errors.h>
#include <rexx/storage.h>
#include <string.h>

int dock_tell(void)
{
    static const char command[] = "OPEN";                        /* without a name it is its file in ENVARC: */
    int done = 0;
    struct MsgPort *answer = IExec->AllocSysObjectTags(ASOT_PORT, TAG_DONE), *dock;
    struct RexxMsg *m = answer ? IRexxSys->CreateRexxMsg(answer, NULL, NULL) : NULL;
    if (m && (m->rm_Args[0] = IRexxSys->CreateArgstring(command, strlen(command)))) {
        m->rm_Action = RXCOMM;
        m->rm_Node.mn_Node.ln_Name = "REXX";                     /* IsRexxMsg() looks at this. Without it AmiDock never answers */
        IExec->Forbid();
        if ((dock = IExec->FindPort("AMIDOCK"))) IExec->PutMsg(dock, &m->rm_Node);
        IExec->Permit();
        int back = !dock;
        for (int i = 0; dock && !back && i < 100; i++) if (!(back = IExec->GetMsg(answer) != NULL)) IDOS->Delay(5);
        if (!back) return 0;                                     /* it hangs, and may still answer: the message has to stay */
        done = dock && m->rm_Result1 == RC_OK;
        IRexxSys->DeleteArgstring(m->rm_Args[0]);
    }
    if (m) IRexxSys->DeleteRexxMsg(m);
    if (answer) IExec->FreeSysObject(ASOT_PORT, answer);
    return done;
}
