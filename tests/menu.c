/* Build: ppc-amigaos-gcc -mcrt=newlib menu.c -o menu -lauto
 * menu x y [x y ...]: presses the right button at the first place, goes to the others and lets go at the last. */
#include <exec/exec.h>
#include <devices/input.h>
#include <devices/inputevent.h>
#include <proto/exec.h>
#include <proto/dos.h>
#include <stdlib.h>
static struct IOStdReq *r;
static void send(UBYTE class, UWORD code, UWORD q, int x, int y)
{
    struct InputEvent e = {0};
    e.ie_Class = class; e.ie_Code = code; e.ie_Qualifier = q; e.ie_X = x; e.ie_Y = y;
    r->io_Command = IND_WRITEEVENT; r->io_Flags = 0; r->io_Length = sizeof e; r->io_Data = &e;
    IExec->DoIO((struct IORequest *)r); IDOS->Delay(3);
}
int main(int c, char **v)
{
    struct MsgPort *p = IExec->AllocSysObjectTags(ASOT_PORT, TAG_DONE);
    r = IExec->AllocSysObjectTags(ASOT_IOREQUEST, ASOIOR_Size, sizeof *r, ASOIOR_ReplyPort, p, TAG_DONE);
    if (c < 3 || !r || IExec->OpenDevice("input.device", 0, (struct IORequest *)r, 0)) return 20;
    int x = 0, y = 0;
    for (int i = 1; i + 1 < c; i += 2) {
        x = atoi(v[i]); y = atoi(v[i + 1]);
        send(IECLASS_POINTERPOS, IECODE_NOBUTTON, i > 1 ? IEQUALIFIER_RBUTTON : 0, x, y);
        if (i == 1) send(IECLASS_RAWMOUSE, IECODE_RBUTTON, IEQUALIFIER_RBUTTON | IEQUALIFIER_RELATIVEMOUSE, 0, 0);
        IDOS->Delay(25);
    }
    if (!getenv("HOLD")) IDOS->Delay(5); else IDOS->Delay(150);
    send(IECLASS_RAWMOUSE, IECODE_RBUTTON | IECODE_UP_PREFIX, IEQUALIFIER_RELATIVEMOUSE, 0, 0);
    IExec->CloseDevice((struct IORequest *)r);
    IExec->FreeSysObject(ASOT_IOREQUEST, r); IExec->FreeSysObject(ASOT_PORT, p);
    return 0;
}
