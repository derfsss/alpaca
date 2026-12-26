/* Opens alpacatest.library and prints its version. With "hold" it keeps it open for 8 seconds. */
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
int main(int c, char **v)
{
    (void)v;
    struct Library *l = IExec->OpenLibrary("alpacatest.library", 0);
    printf("opened %d.%d\n", l ? l->lib_Version : 0, l ? l->lib_Revision : 0);
    fflush(stdout);
    if (c > 1) IDOS->Delay(400);
    if (l) IExec->CloseLibrary(l);
    return 0;
}
