/* Build: ppc-amigaos-gcc -mcrt=newlib deadkey.c -o deadkey -lauto
 * Types e a u n with an accent before each, as a keyboard does: each event also carries the two keys before it. */
#include <exec/exec.h>
#include <devices/input.h>
#include <devices/inputevent.h>
#include <proto/exec.h>
#include <proto/dos.h>
int main(void)
{
    struct MsgPort *p = IExec->AllocSysObjectTags(ASOT_PORT, TAG_DONE);
    struct IOStdReq *r = IExec->AllocSysObjectTags(ASOT_IOREQUEST, ASOIOR_Size, sizeof *r, ASOIOR_ReplyPort, p, TAG_DONE);
    if (!r || IExec->OpenDevice("input.device", 0, (struct IORequest *)r, 0)) return 20;
    /* The keys of a US keyboard: Alt and f g k j, and e a u n. */
    static const struct { UBYTE code, qual; } keys[] = {{0x23, 0x10}, {0x12, 0}, {0x24, 0x10}, {0x20, 0}, {0x27, 0x10}, {0x16, 0}, {0x26, 0x10}, {0x36, 0}};
    UBYTE before[4] = {0, 0, 0, 0};
    for (unsigned i = 0; i < sizeof keys / sizeof *keys; i++) for (int up = 0; up < 2; up++) {
        struct InputEvent e = {0};
        e.ie_Class = IECLASS_RAWKEY; e.ie_Code = keys[i].code | (up ? IECODE_UP_PREFIX : 0); e.ie_Qualifier = keys[i].qual;
        if (!up) { e.ie_Prev1DownCode = before[0]; e.ie_Prev1DownQual = before[1]; e.ie_Prev2DownCode = before[2]; e.ie_Prev2DownQual = before[3];
                   before[2] = before[0]; before[3] = before[1]; before[0] = keys[i].code; before[1] = keys[i].qual; }
        r->io_Command = IND_WRITEEVENT; r->io_Flags = 0; r->io_Length = sizeof e; r->io_Data = &e;
        IExec->DoIO((struct IORequest *)r);
        IDOS->Delay(4);
    }
    IExec->CloseDevice((struct IORequest *)r);
    IExec->FreeSysObject(ASOT_IOREQUEST, r); IExec->FreeSysObject(ASOT_PORT, p);
    return 0;
}
