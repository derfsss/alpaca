/* Did the user press Ctrl-C in the Shell? Only for AmigaOS. */
#include <dos/dos.h>
#include <proto/exec.h>
int alpaca_stopped(void) { return (IExec->SetSignal(0, 0) & SIGBREAKF_CTRL_C) != 0; }
