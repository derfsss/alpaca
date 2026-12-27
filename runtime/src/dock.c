/* Tells a running AmiDock about its new or removed object, through its ARexx port. Without this it would only show it after
   the next start, and could write its settings over ours. */
#include "entries.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/rexxsyslib.h>
#include <rexx/errors.h>
#include <rexx/storage.h>
#include <stdio.h>
#include <string.h>

int dock_tell(int remove, const char *name, const char *program)
{
    char command[PATHLEN + 200];
    int done = 0;
    if (remove) strcpy(command, "OPEN");                         /* it has no command for that, but reads its file in ENVARC: again */
    else snprintf(command, sizeof command, "ADDOBJECT FILE \"%s\" NAME \"%s\"", program, name);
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
