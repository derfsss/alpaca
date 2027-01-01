/* Opens a screen of this size and makes it the default public one, until Ctrl-C: smallscreen <width> <height>.
   So windows can be tried on a small screen without changing the machine's settings. */
#include <graphics/displayinfo.h>
#include <graphics/modeid.h>
#include <intuition/screens.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/graphics.h>
#include <proto/intuition.h>
#include <stdio.h>
#include <stdlib.h>
int main(int n, char **arg)
{
    if (n < 3) return 20;
    const int w = atoi(arg[1]), h = atoi(arg[2]);
    uint32 id = INVALID_ID, m = INVALID_ID;
    struct DimensionInfo d;
    while ((m = IGraphics->NextDisplayInfo(m)) != INVALID_ID)
        if (IGraphics->GetDisplayInfoData(NULL, &d, sizeof d, DTAG_DIMS, m) && d.Nominal.MaxX + 1 == w && d.Nominal.MaxY + 1 == h && d.MaxDepth >= 16) id = m;
    struct Screen *s = id == INVALID_ID ? NULL : IIntuition->OpenScreenTags(NULL, SA_DisplayID, id, SA_Width, w, SA_Height, h, SA_Depth, 16, SA_Title, "Small", SA_PubName, "SMALL",
        SA_Type, PUBLICSCREEN, SA_LikeWorkbench, TRUE, TAG_DONE);
    if (!s) { puts("no such screen"); return 20; }
    IIntuition->PubScreenStatus(s, 0);
    IIntuition->SetDefaultPubScreen("SMALL");
    IExec->Wait(SIGBREAKF_CTRL_C);
    IIntuition->SetDefaultPubScreen(NULL);
    while (!IIntuition->CloseScreen(s)) IDOS->Delay(25);         /* a window is still open on it */
    return 0;
}
