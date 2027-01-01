#include "ask.h"
#include "util.h"
#include <classes/window.h>
#include <devices/inputevent.h>
#include <gadgets/button.h>
#include <gadgets/layout.h>
#include <gadgets/scroller.h>
#include <gadgets/space.h>
#include <images/bevel.h>
#include <intuition/icclass.h>
#include <proto/button.h>
#include <proto/exec.h>
#include <proto/graphics.h>
#include <proto/intuition.h>
#include <proto/layout.h>
#include <proto/scroller.h>
#include <proto/space.h>
#include <proto/window.h>
#include <string.h>

enum { MOST_BUTTONS = 12, MOST_LINES = 400, BESIDE_TEXT = 24, BESIDE_LINES = 20, ABOVE_LINES = 8, TALLER = 12, BETWEEN = 8, AROUND = 6 };
static struct { const char *s; int len, y; } lines[MOST_LINES];
static int nlines, text_width, text_height, top, shown;
static struct TextFont *font;
static struct DrawInfo *info;
static struct Window *asking;
static Object *body, *bar;

/* Where each line goes. An empty one is half as high. A line that is wider than the screen, such as a long path, is broken. */
static void measure(struct RastPort *rp, const char *t, int most)
{
    nlines = text_width = text_height = 0;
    while (*t && nlines < MOST_LINES) {
        int len = (int)strcspn(t, "\n");
        struct TextExtent e;
        int fits = len ? (int)IGraphics->TextFit(rp, t, len, &e, NULL, 1, most, font->tf_YSize + 8) : 0;
        if (fits < 1) fits = len ? 1 : 0;
        const int w = fits ? IGraphics->TextLength(rp, t, fits) : 0;
        if (w > text_width) text_width = w;
        lines[nlines].s = t; lines[nlines].len = fits; lines[nlines++].y = text_height;
        text_height += len ? font->tf_YSize + 3 : (font->tf_YSize + 3) / 2;
        t += fits;
        if (fits == len && *t) t++;
    }
}

/* Only whole lines, so nothing leaves the box. */
static uint32 render(struct Hook *h, Object *o, struct gpRender *m)
{
    struct IBox b;
    (void)h;
    if (m->MethodID != GM_RENDER || !IIntuition->GetAttr(SPACE_RenderBox, o, (uint32 *)&b) || b.Width < 1 || b.Height < 1) return 0;
    struct RastPort *rp = m->gpr_RPort;
    IGraphics->SetAPen(rp, info->dri_Pens[BACKGROUNDPEN]);
    IGraphics->SetDrMd(rp, JAM1);
    IGraphics->RectFill(rp, b.Left, b.Top, b.Left + b.Width - 1, b.Top + b.Height - 1);
    IGraphics->SetAPen(rp, info->dri_Pens[TEXTPEN]);
    IGraphics->SetFont(rp, font);
    IGraphics->SetSoftStyle(rp, 0, 0xFF);
    shown = b.Height - 2 * ABOVE_LINES;
    const int left = b.Left + (b.Width > text_width ? (b.Width - text_width) / 2 : 0), above = b.Top + (shown > text_height ? (b.Height - text_height) / 2 : ABOVE_LINES);
    for (int i = 0; i < nlines; i++) {
        const int y = lines[i].y - top;
        if (y < 0 || y + font->tf_YSize > shown || !lines[i].len) continue;
        IGraphics->Move(rp, left, above + y + font->tf_Baseline);
        IGraphics->Text(rp, lines[i].s, lines[i].len);
    }
    return 0;
}
static struct Hook body_hook = {.h_Entry = (HOOKFUNC)render};

static void go_to(int y, int from_bar)
{
    if (y > text_height - shown) y = text_height - shown;
    if (y < 0) y = 0;
    if (!bar || !asking || y == top) return;
    top = y;
    if (!from_bar) IIntuition->SetGadgetAttrs((struct Gadget *)bar, asking, NULL, SCROLLER_Top, top, TAG_DONE);
    IIntuition->RefreshGList((struct Gadget *)body, asking, NULL, 1);
}
static uint32 idcmp(struct Hook *h, Object *o, struct IntuiMessage *m)
{
    (void)h; (void)o;
    uint32 y = 0;
    if (!bar) return 0;
    if (m->Class == IDCMP_IDCMPUPDATE) { IIntuition->GetAttr(SCROLLER_Top, bar, &y); go_to((int)y, 1); }
    else if (m->Class == IDCMP_EXTENDEDMOUSE && m->Code == IMSGCODE_INTUIWHEELDATA) go_to(top + ((struct IntuiWheelData *)m->IAddress)->WheelY * 40, 0);
    return 0;
}
static struct Hook idcmp_hook = {.h_Entry = (HOOKFUNC)idcmp};

static Object *row(char **names, int from, int to)
{
    Object *o = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_EvenSize, TRUE, LAYOUT_InnerSpacing, BETWEEN, TAG_DONE);
    for (int i = from; o && i < to; i++) {
        Object *b = IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ID, i + 1, GA_RelVerify, TRUE, GA_Text, names[i], TAG_DONE);
        if (!b) { IIntuition->DisposeObject(o); return NULL; }
        IIntuition->SetAttrs(o, LAYOUT_AddChild, b, CHILD_MinHeight, font->tf_YSize + TALLER, TAG_DONE);
    }
    return o;
}

/* Returns the button, counted from 1. Keys are those of EasyRequest(): Return, Enter and left Amiga and V for the first button,
   Esc and left Amiga and B for the last. */
static int wait_for(Object *window, int n)
{
    uint32 sig = 0;
    IIntuition->GetAttr(WINDOW_SigMask, window, &sig);
    for (;;) {
        uint32 r, held;
        uint16 code;
        IExec->Wait(sig);
        while ((r = IIntuition->IDoMethod(window, WM_HANDLEINPUT, &code)) != WMHI_LASTMSG) {
            if ((r & WMHI_CLASSMASK) == WMHI_GADGETUP && (r & WMHI_GADGETMASK) >= 1 && (r & WMHI_GADGETMASK) <= (uint32)n) return (int)(r & WMHI_GADGETMASK);
            if ((r & WMHI_CLASSMASK) != WMHI_RAWKEY) continue;
            held = 0;
            IIntuition->GetAttr(WINDOW_Qualifier, window, &held);
            held |= held >> 16;                                 /* it is only 16 bits long */
            const int again = (held & IEQUALIFIER_REPEAT) != 0;
            switch (code) {
            case 0x43: case 0x44: if (!again) return 1; break;
            case 0x45: if (!again) return n; break;
            case 0x34: if (!again && held & IEQUALIFIER_LCOMMAND) return 1; break;
            case 0x35: if (!again && held & IEQUALIFIER_LCOMMAND) return n; break;
            case 0x4C: go_to(top - 40, 0); break;                /* cursor up and down, page up and down */
            case 0x4D: go_to(top + 40, 0); break;
            case 0x48: go_to(top - shown + 30, 0); break;
            case 0x49: go_to(top + shown - 30, 0); break;
            }
        }
    }
}

int ask_in_window(struct Window *over, const char *text, const char *buttons)
{
    static char names[1000];
    char *name[MOST_BUTTONS];
    int n = 0, widest = 0, got = -1;
    strlcpy(names, buttons, sizeof names);
    for (char *c = names; c && n < MOST_BUTTONS; n++) { name[n] = c; c = strchr(c, '|'); if (c) *c++ = 0; }
    struct Screen *s = IIntuition->LockPubScreen(NULL), *on = over ? over->WScreen : s;
    info = on ? IIntuition->GetScreenDrawInfo(on) : NULL;
    font = info ? info->dri_Font : NULL;
    if (font) {
        struct RastPort rp;
        IGraphics->InitRastPort(&rp);
        IGraphics->SetFont(&rp, font);
        for (int i = 0; i < n; i++) { const int w = IGraphics->TextLength(&rp, name[i], strlen(name[i])); if (w > widest) widest = w; }
        /* Each button is as wide as the widest. The rows are as even as they can be, with the longer ones first. */
        const int most = on->Width - on->WBorLeft - on->WBorRight - 2 * AROUND - 12, each = widest + BESIDE_TEXT + BETWEEN, fit = most / each > 1 ? most / each : 1, rows = (n + fit - 1) / fit;
        measure(&rp, text, most - 2 * BESIDE_LINES - 24);
        top = 0;
        const int room = on->Height - on->BarHeight - 1 - on->WBorTop - font->tf_YSize - 1 - on->WBorBottom - rows * (font->tf_YSize + TALLER + BETWEEN) - 2 * AROUND - 16;
        const int high = text_height + 2 * ABOVE_LINES, scrolls = high > room, height = scrolls ? room : high;
        shown = height - 2 * ABOVE_LINES;
        bar = NULL;
        body = IIntuition->NewObject(ISpace->SPACE_GetClass(), NULL, GA_ReadOnly, TRUE, SPACE_MinWidth, text_width + 2 * BESIDE_LINES, SPACE_MinHeight, height, SPACE_RenderHook, &body_hook, TAG_DONE);
        if (scrolls) bar = IIntuition->NewObject(IScroller->SCROLLER_GetClass(), NULL, GA_RelVerify, TRUE, SCROLLER_Orientation, SORIENT_VERT, SCROLLER_ArrowDelta, 30,
            SCROLLER_Total, text_height, SCROLLER_Visible, shown, ICA_TARGET, ICTARGET_IDCMP, TAG_DONE);
        Object *upper = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_SpaceInner, FALSE, LAYOUT_BevelStyle, BVS_FIELD,
            LAYOUT_AddChild, body, bar ? LAYOUT_AddChild : TAG_IGNORE, bar, bar ? CHILD_WeightedWidth : TAG_IGNORE, 0, TAG_DONE);
        Object *all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE, LAYOUT_InnerSpacing, BETWEEN,
            LAYOUT_LeftSpacing, AROUND, LAYOUT_RightSpacing, AROUND, LAYOUT_TopSpacing, AROUND, LAYOUT_BottomSpacing, AROUND, LAYOUT_AddChild, upper, TAG_DONE);
        int ok = body && upper && all && (bar || !scrolls);
        for (int r = 0, from = 0; r < rows && ok; r++) {
            const int to = from + (n - from + rows - r - 1) / (rows - r);
            Object *o = row(name, from, to);
            if (o) IIntuition->SetAttrs(all, LAYOUT_AddChild, o, CHILD_WeightedHeight, 0, TAG_DONE); else ok = 0;
            from = to;
        }
        Object *window = !ok ? NULL : IIntuition->NewObject(IWindow->WINDOW_GetClass(), NULL, WA_PubScreen, on, WA_Title, "Alpaca", WA_DragBar, TRUE, WA_DepthGadget, TRUE, WA_Activate, TRUE,
            WA_IDCMP, IDCMP_GADGETUP | IDCMP_RAWKEY | IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE, WINDOW_IDCMPHook, &idcmp_hook, WINDOW_IDCMPHookBits, IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE,
            WINDOW_Position, over ? WPOS_CENTERWINDOW : WPOS_CENTERSCREEN, WINDOW_RefWindow, over, WINDOW_Layout, all, TAG_DONE);
        if (window && (asking = (struct Window *)IIntuition->IDoMethod(window, WM_OPEN, NULL))) {
            got = wait_for(window, n);
            if (got == n) got = 0;
        }
        /* AmigaOS makes the window before this one active again. Asking for it here could come after the next question opens. */
        if (window) IIntuition->DisposeObject(window); else if (all) IIntuition->DisposeObject(all);
        asking = NULL; body = bar = NULL;
    }
    if (info) IIntuition->FreeScreenDrawInfo(on, info);
    info = NULL; font = NULL;
    if (s) IIntuition->UnlockPubScreen(NULL, s);
    return got;
}
