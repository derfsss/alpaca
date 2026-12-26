#include "window.h"
#include "install.h"
#include "view.h"
#include <classes/window.h>
#include <gadgets/button.h>
#include <gadgets/fuelgauge.h>
#include <gadgets/layout.h>
#include <gadgets/listbrowser.h>
#include <gadgets/page.h>
#include <gadgets/scroller.h>
#include <gadgets/space.h>
#include <gadgets/string.h>
#include <libraries/asl.h>
#include <graphics/rpattr.h>
#include <images/bevel.h>
#include <intuition/icclass.h>
#include <proto/asl.h>
#include <proto/button.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/fuelgauge.h>
#include <proto/graphics.h>
#include <proto/intuition.h>
#include <proto/layers.h>
#include <proto/layout.h>
#include <proto/listbrowser.h>
#include <proto/scroller.h>
#include <proto/space.h>
#include <proto/string.h>
#include <proto/window.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { BACK = 1, NEXT, CANCEL, SCROLL, PARTS, DRAWER, CHOOSE };          /* gadgets, and what the user asked for */
enum { SHOW_TEXT, SHOW_PARTS, SHOW_DRAWER, SHOW_WORK };          /* the pages of the page gadget */
typedef enum { S_TEXT, S_LICENCE, S_PARTS, S_DRAWER, S_READY, S_WORK, S_END } StepKind;
typedef struct { StepKind kind; const char *title; uint32_t text; } Step;

static Package *pkg;
static struct Window *win;
static Object *window, *pages, *paper, *scroller, *parts, *drawer, *space_text, *gauge, *working, *back, *next, *cancel, *steps_space;
static struct List part_nodes;
static Step *steps;
static int nsteps, now, wanted, working_now, aborted;
static View view;
static Text page_text, notes;
static uint8_t *selected;
static Picture banner, pictures[VIEW_PICTURES];

#define SET(gadget, ...) IIntuition->SetGadgetAttrs((struct Gadget *)(gadget), win, NULL, __VA_ARGS__, TAG_DONE)
#define SET_IN(gadget, ...) ILayout->SetPageGadgetAttrs((struct Gadget *)(gadget), pages, win, NULL, __VA_ARGS__, TAG_DONE)

/* ---- drawing ---- */

typedef void (*Draw)(struct RastPort *rp, int w, int h);

/* Draws off-screen and copies the result, so nothing flickers or leaves its box. */
static uint32 render(struct Hook *h, Object *o, struct gpRender *m)
{
    struct IBox b;
    if (m->MethodID != GM_RENDER || !IIntuition->GetAttr(SPACE_RenderBox, o, (uint32 *)&b) || b.Width < 8 || b.Height < 8) return 0;
    struct BitMap *bm = IGraphics->AllocBitMap(b.Width, b.Height, 32, BMF_DISPLAYABLE, m->gpr_RPort->BitMap);
    struct Layer_Info *li = bm ? ILayers->NewLayerInfo() : NULL;
    struct Layer *l = li ? ILayers->CreateUpfrontLayer(li, bm, 0, 0, b.Width - 1, b.Height - 1, LAYERSIMPLE, NULL) : NULL;
    if (l) {
        IGraphics->SetRPAttrs(l->rp, RPTAG_APenColor, PAPER, TAG_DONE);
        IGraphics->RectFill(l->rp, 0, 0, b.Width - 1, b.Height - 1);
        ((Draw)h->h_Data)(l->rp, b.Width, b.Height);
        IGraphics->BltBitMapRastPort(bm, 0, 0, m->gpr_RPort, b.Left, b.Top, b.Width, b.Height, 0xC0);
        ILayers->DeleteLayer(0, l);
    }
    if (li) ILayers->DisposeLayerInfo(li);
    if (bm) IGraphics->FreeBitMap(bm);
    return 0;
}

static int visible = 1;
static void draw_page(struct RastPort *rp, int w, int h) { visible = h; view_draw(&view, rp, w); }
static void draw_banner(struct RastPort *rp, int w, int h) { (void)h; if (banner.argb) view_picture(rp, &banner, 0, 0, w); }
static void draw_steps(struct RastPort *rp, int w, int h)
{
    struct TextFont *f = view_font(0);
    int y = 14;
    IGraphics->SetFont(rp, f);
    IGraphics->SetDrMd(rp, JAM1);
    for (int i = 0; i < nsteps && y < h; i++, y += f->tf_YSize + 8) {
        const char *t = steps[i].title;
        IGraphics->SetSoftStyle(rp, i == now ? FSF_BOLD : 0, FSF_BOLD);
        IGraphics->SetRPAttrs(rp, RPTAG_APenColor, i == now ? ACCENT : i < now ? INK : FAINT, TAG_DONE);
        if (i == now) IGraphics->RectFill(rp, 4, y, 7, y + f->tf_YSize - 1);
        struct TextExtent e;
        IGraphics->Move(rp, 14, y + f->tf_Baseline);
        IGraphics->Text(rp, t, IGraphics->TextFit(rp, t, strlen(t), &e, NULL, 1, w - 18, f->tf_YSize + 4));
    }
}
static struct Hook page_hook = {.h_Entry = (HOOKFUNC)render, .h_Data = draw_page},
                   banner_hook = {.h_Entry = (HOOKFUNC)render, .h_Data = draw_banner},
                   steps_hook = {.h_Entry = (HOOKFUNC)render, .h_Data = draw_steps};

static const Picture *picture(uint32_t n)
{
    static uint32_t which[VIEW_PICTURES];
    static int count;
    for (int i = 0; i < count; i++) if (which[i] == n) return pictures[i].argb ? &pictures[i] : NULL;
    if (count == VIEW_PICTURES || n >= pkg->nresources || !pkg->resources[n].picture) return NULL;
    which[count] = n;
    pictures[count] = (Picture){package_resource(pkg, n), (int)pkg->resources[n].w, (int)pkg->resources[n].h};
    return pictures[count++].argb ? &pictures[count - 1] : NULL;
}

static int showing_text;
static void redraw_text(void) { if (showing_text) ILayout->RefreshPageGadget((struct Gadget *)paper, pages, win, NULL); }
static void scroll_to(int top)
{
    int max = view.height - visible;
    if (top > max) top = max;
    if (top < 0) top = 0;
    int moved = top != view.top;
    view.top = top;
    SET_IN(scroller, SCROLLER_Total, view.height, SCROLLER_Visible, visible, SCROLLER_Top, top);
    if (moved) redraw_text();
}

/* ---- what the user does ---- */

static int ask(const char *text, const char *buttons)
{
    struct EasyStruct es = {.es_StructSize = sizeof es, .es_Title = (STRPTR)"Alpaca", .es_TextFormat = (STRPTR)"%s", .es_GadgetFormat = (STRPTR)buttons};
    return IIntuition->EasyRequest(win, &es, NULL, text);
}
void window_message(const char *text) { ask(text, "OK"); }

static void open_link(void)
{
    struct IBox b;
    char url[1100] = "URL:";
    IIntuition->GetAttr(SPACE_RenderBox, paper, (uint32 *)&b);
    if (!showing_text || !view_link(&view, win->MouseX - b.Left, win->MouseY - b.Top, url + 4, sizeof url - 4)) return;
    BPTR f = IDOS->Open(url, MODE_OLDFILE);                      /* AmigaOS starts the user's browser */
    if (f) IDOS->Close(f);
    else { char t[1300]; snprintf(t, sizeof t, "This address could not be opened:\n%s", url + 4); window_message(t); }
}

static void show_space(void);
static void choose_drawer(void);
static uint32 idcmp(struct Hook *h, Object *o, struct IntuiMessage *m)
{
    (void)h; (void)o;
    if (!win) return 0;
    if (m->Class == IDCMP_IDCMPUPDATE) {
        uint32 t = 0;
        IIntuition->GetAttr(SCROLLER_Top, scroller, &t);
        if ((int)t != view.top) { view.top = (int)t; redraw_text(); }
    } else if (m->Class == IDCMP_EXTENDEDMOUSE && m->Code == IMSGCODE_INTUIWHEELDATA)
        scroll_to(view.top + ((struct IntuiWheelData *)m->IAddress)->WheelY * 40);
    return 0;
}
static struct Hook idcmp_hook = {.h_Entry = (HOOKFUNC)idcmp};

static void events(void)
{
    uint32 r;
    uint16 code;
    while ((r = IIntuition->IDoMethod(window, WM_HANDLEINPUT, &code)) != WMHI_LASTMSG) switch (r & WMHI_CLASSMASK) {
        case WMHI_CLOSEWINDOW: wanted = CANCEL; break;
        case WMHI_GADGETUP:
            switch (r & WMHI_GADGETMASK) {
            case BACK: case NEXT: case CANCEL: wanted = r & WMHI_GADGETMASK; break;
            case DRAWER: show_space(); break;
            case CHOOSE: choose_drawer(); break;
            }
            break;
        case WMHI_NEWSIZE: scroll_to(view.top); break;
        case WMHI_MOUSEBUTTONS: if (code == SELECTDOWN) open_link(); break;
        case WMHI_RAWKEY:
            switch (code) {
            case 0x4C: scroll_to(view.top - 40); break;          /* cursor up and down, page up and down */
            case 0x4D: scroll_to(view.top + 40); break;
            case 0x48: scroll_to(view.top - visible + 30); break;
            case 0x49: scroll_to(view.top + visible - 30); break;
            case 0x45: wanted = CANCEL; break;                   /* Esc */
            case 0x44: if (!working_now) wanted = NEXT; break;   /* Return */
            }
            break;
    }
}

static int busy_poll(void)
{
    events();
    if (wanted == CANCEL && working_now && !aborted)
        aborted = ask("Stop the installation?\nEverything will be put back as it was.", "Stop|Continue");
    wanted = 0;
    return aborted;
}

static void busy_progress(const char *what, uint64_t done, uint64_t total)
{
    static uint32_t shown = 1000;
    static const char *last;
    uint32_t p = total ? (uint32_t)(done * 100 / total) : 0;
    if (what != last) SET_IN(working, GA_Text, what);
    if (p != shown) SET_IN(gauge, FUELGAUGE_Level, p);
    last = what; shown = p;
}
static void note(const char *t) { view_add(&notes, 'p', t); }

/* ---- the pages ---- */

static void buttons(const char *next_text, int can_back, int can_next, int can_cancel)
{
    SET(back, GA_Disabled, !can_back);
    SET(next, GA_Text, next_text, GA_Disabled, !can_next);
    SET(cancel, GA_Disabled, !can_cancel);
}
static void show(int page)
{
    showing_text = page == SHOW_TEXT;
    SET(pages, PAGE_Current, page);
    ILayout->RethinkLayout((struct Gadget *)pages, win, NULL, TRUE);
    IIntuition->RefreshGList((struct Gadget *)steps_space, win, NULL, 1);
    if (showing_text) { view.top = 0; scroll_to(0); redraw_text(); }
}
static void show_text(const char *t) { view.text = t; view.top = 0; show(SHOW_TEXT); }

static const char *size_text(uint64_t n)
{
    static char t[4][24];
    static int i;
    i = (i + 1) & 3;
    if (n < 10240) snprintf(t[i], sizeof t[i], "%lu bytes", (unsigned long)n);
    else if (n < 10240 * 1024) snprintf(t[i], sizeof t[i], "%lu KB", (unsigned long)(n >> 10));
    else snprintf(t[i], sizeof t[i], "%lu MB", (unsigned long)(n >> 20));
    return t[i];
}
static uint64_t part_size(int only)                              /* -1: all that are selected */
{
    uint64_t n = 0;
    for (uint32_t i = 0; i < pkg->nfiles; i++)
        if (only < 0 ? selected[pkg->files[i].component] : pkg->files[i].component == (uint32_t)only) n += pkg->files[i].size;
    return n;
}

static void make_parts(void)
{
    for (uint32_t i = 0; i < pkg->ncomponents; i++) {
        const Component *c = &pkg->components[i];
        struct Node *n = IListBrowser->AllocListBrowserNode(3, LBNA_CheckBox, TRUE, LBNA_Checked, selected[i], LBNA_UserData, i,
            LBNA_Flags, c->required ? LBFLG_READONLY : 0,
            LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_Text, c->name,
            LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_Text, size_text(part_size((int)i)),
            LBNA_Column, 2, LBNCA_CopyText, TRUE, LBNCA_Text, *c->about ? c->about : c->required ? "Always installed" : "", TAG_DONE);
        if (n) IExec->AddTail(&part_nodes, n);
    }
}
static void read_parts(void)
{
    for (struct Node *n = IExec->GetHead(&part_nodes); n; n = IExec->GetSucc(n)) {
        uint32 checked = 0, i = 0;
        IListBrowser->GetListBrowserNodeAttrs(n, LBNA_Checked, &checked, LBNA_UserData, &i, TAG_DONE);
        selected[i] = checked || pkg->components[i].required;
    }
}

static const char *target(void)                                  /* the complete path, as the user sees it */
{
    static char t[PATHLEN];
    const char *d = NULL;
    IIntuition->GetAttr(STRINGA_TextVal, drawer, (uint32 *)&d);
    strlcpy(t, d ? d : "", sizeof t);
    return t;
}
static void choose_drawer(void)
{
    static char t[PATHLEN];
    strlcpy(t, target(), sizeof t);
    *IDOS->PathPart(t) = 0;                                      /* start with the drawer around it */
    struct FileRequester *f = IAsl->AllocAslRequestTags(ASL_FileRequest, ASLFR_Window, win, ASLFR_SleepWindow, TRUE, ASLFR_DrawersOnly, TRUE,
        ASLFR_TitleText, "Where should its drawer go?", ASLFR_InitialDrawer, t, TAG_DONE);
    if (f && IAsl->AslRequestTags(f, TAG_DONE)) {
        strlcpy(t, f->fr_Drawer, sizeof t);
        size_t n = strlen(t);
        if (n > 1 && t[n - 1] == '/') t[n - 1] = 0;
        if (!same_name(IDOS->FilePart(t), pkg->drawer)) IDOS->AddPart(t, pkg->drawer, sizeof t);
        SET_IN(drawer, STRINGA_TextVal, t);
    }
    if (f) IAsl->FreeAslRequest(f);
    show_space();
}
static void show_space(void)
{
    static char b[400];
    char v[256];
    uint64_t space = 0;
    strlcpy(v, target(), sizeof v);
    v[strcspn(v, ":") + 1] = 0;
    struct InfoData *id = IDOS->AllocDosObject(DOS_INFODATA, NULL);
    if (id && IDOS->GetDiskInfoTags(GDI_StringNameInput, v, GDI_InfoData, id, TAG_DONE))
        space = (uint64_t)(uint32)(id->id_NumBlocks - id->id_NumBlocksUsed) * (uint32)id->id_BytesPerBlock;
    if (id) IDOS->FreeDosObject(DOS_INFODATA, id);
    if (space) snprintf(b, sizeof b, "It needs %s. %s has %s free%s", size_text(part_size(-1)), v, size_text(space),
                        space < part_size(-1) ? ", which is not enough." : ".");
    else snprintf(b, sizeof b, "It needs %s.", size_text(part_size(-1)));
    SET_IN(space_text, GA_Text, b);
}

static Job job;
static const char *plan(int update)
{
    static int older;
    const char *err;
    for (;;) {
        job_free(&job);
        text_free(&notes);
        err = job_install(&job, pkg, update ? NULL : target(), selected, older);
        if (err != IS_OLDER) return err;
        char t[300];
        snprintf(t, sizeof t, "Version %.40s is installed, and it is newer.\nThis installer has version %.40s.", job.old.version, pkg->version);
        if (!ask(t, "Install the older version|Cancel")) return IS_OLDER;
        older = 1;
    }
}
static const char *ready_text(const char *err, int update)
{
    char t[PATHLEN + 100];
    text_free(&page_text);
    if (err) {
        text_add(&page_text, "hThis can't be installed\n");
        view_add(&page_text, 'p', err);
    } else {
        snprintf(t, sizeof t, "Ready to %s %s %s", !update ? "install" : strcmp(job.old.version, pkg->version) ? "update to" : "change", pkg->name, pkg->version);
        view_add(&page_text, 'h', t);
        snprintf(t, sizeof t, "Drawer: %s", job.drawer);
        view_add(&page_text, 'p', t);
        if (pkg->ncomponents > 1)
            for (uint32_t i = 0; i < pkg->ncomponents; i++) if (selected[i]) view_add(&page_text, 'l', pkg->components[i].name);
        snprintf(t, sizeof t, "Files: %lu new, %lu replaced, %lu removed. %s will be written.", (unsigned long)job.fresh,
                 (unsigned long)job.replaced, (unsigned long)job.removed, size_text(job.bytes));
        text_add(&page_text, "b\n");
        view_add(&page_text, 'p', t);
        view_add(&page_text, 'p', "Nothing has been changed yet. If something goes wrong or you stop the installation, everything is put back as it was.");
    }
    if (notes.s) text_add(&page_text, "%s", notes.s);
    return page_text.bad ? "pThere is not enough free memory.\n" : page_text.s;
}
static const char *end_text(const char *err)
{
    char t[PATHLEN + 100];
    uint8_t *own = NULL;
    text_free(&page_text);
    if (err) {
        text_add(&page_text, "h%s\n", "Not installed");
        view_add(&page_text, 'p', err);
    } else {
        for (uint32_t i = 0; i < pkg->npages && !own; i++) if (pkg->pages[i].kind == PAGE_FINISH) own = package_resource(pkg, pkg->pages[i].text);
        if (own) text_add(&page_text, "%s", (char *)own);
        else {
            snprintf(t, sizeof t, "%s %s is installed", pkg->name, pkg->version);
            view_add(&page_text, 'h', t);
        }
        snprintf(t, sizeof t, "It is in %s", job.drawer);
        view_add(&page_text, 'p', t);
        free(own);
    }
    if (notes.s) text_add(&page_text, "%s", notes.s);
    return page_text.bad ? "pThere is not enough free memory.\n" : page_text.s;
}

static void add_step(StepKind k, const char *title, uint32_t text)
{
    steps[nsteps++] = (Step){k, title, text};
}
static int make_steps(int update)
{
    if (!(steps = calloc(pkg->npages + 6, sizeof *steps))) return 0;
    for (uint32_t i = 0; i < pkg->npages; i++) {
        const Page *g = &pkg->pages[i];
        if (g->kind != PAGE_FINISH) add_step(g->kind == PAGE_LICENCE ? S_LICENCE : S_TEXT, g->title, g->text);
    }
    int choice = 0;
    for (uint32_t i = 0; i < pkg->ncomponents; i++) choice |= !pkg->components[i].required;
    if (choice) add_step(S_PARTS, "Components", 0);
    if (!update) add_step(S_DRAWER, "Drawer", 0);
    add_step(S_READY, "Ready", 0);
    add_step(S_WORK, "Installing", 0);
    const char *t = "Finished";
    for (uint32_t i = 0; i < pkg->npages; i++) if (pkg->pages[i].kind == PAGE_FINISH) t = pkg->pages[i].title;
    add_step(S_END, t, 0);
    return 1;
}

/* ---- the window ---- */

static Object *label(void)
{
    return IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ReadOnly, TRUE, BUTTON_BevelStyle, BVS_NONE, BUTTON_Transparent, TRUE,
                                 BUTTON_Justification, BCJ_LEFT, GA_Text, "", TAG_DONE);
}
static Object *button(int id, const char *text)
{
    return IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ID, id, GA_RelVerify, TRUE, GA_Text, text, TAG_DONE);
}
static Object *space(struct Hook *h, int width, int height)
{
    return IIntuition->NewObject(ISpace->SPACE_GetClass(), NULL, GA_ReadOnly, TRUE, SPACE_Transparent, TRUE, SPACE_MinWidth, width,
                                 SPACE_MinHeight, height, SPACE_RenderHook, h, SPACE_BevelStyle, BVS_FIELD, TAG_DONE);
}
static int open_window(void)
{
    static struct ColumnInfo columns[] = {{45, "Component", CIF_WEIGHTED}, {15, "Size", CIF_WEIGHTED}, {40, "Description", CIF_WEIGHTED}, {-1, (STRPTR)~0, -1}};
    static char title[200];
    struct Screen *s = IIntuition->LockPubScreen(NULL);
    if (!s) return 0;
    int ok = view_fonts(s), width = s->Width < 660 ? s->Width : 660, height = s->Height < 500 ? s->Height : 500;
    IIntuition->UnlockPubScreen(NULL, s);
    if (!ok) return 0;
    snprintf(title, sizeof title, "%s %s", pkg->name, pkg->version);
    static char start[PATHLEN];
    snprintf(start, sizeof start, "%s%s", look("Work:", NULL) ? "Work:" : "SYS:", pkg->drawer);
    Object *text_page = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_SpaceInner, FALSE,
        LAYOUT_AddChild, paper = space(&page_hook, 260, 160),
        LAYOUT_AddChild, scroller = IIntuition->NewObject(IScroller->SCROLLER_GetClass(), NULL, GA_ID, SCROLL, GA_RelVerify, TRUE,
            SCROLLER_Orientation, SORIENT_VERT, SCROLLER_ArrowDelta, 30, SCROLLER_Total, 1, SCROLLER_Visible, 1, ICA_TARGET, ICTARGET_IDCMP, TAG_DONE),
        CHILD_WeightedWidth, 0, TAG_DONE);
    parts = IIntuition->NewObject(IListBrowser->LISTBROWSER_GetClass(), NULL, GA_ID, PARTS, GA_RelVerify, TRUE, LISTBROWSER_ColumnInfo, columns,
        LISTBROWSER_ColumnTitles, TRUE, LISTBROWSER_Labels, &part_nodes, LISTBROWSER_ShowSelected, TRUE, TAG_DONE);
    Object *where = label();
    if (where) IIntuition->SetAttrs(where, GA_Text, "Install it in this drawer:", TAG_DONE);
    Object *drawer_page = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, where, CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ,
            LAYOUT_AddChild, drawer = IIntuition->NewObject(IString->STRING_GetClass(), NULL, GA_ID, DRAWER, GA_RelVerify, TRUE, GA_TabCycle, TRUE,
                STRINGA_TextVal, start, STRINGA_MaxChars, 1000, TAG_DONE),
            LAYOUT_AddChild, button(CHOOSE, "C_hoose..."), CHILD_WeightedWidth, 0, TAG_DONE), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, space_text = label(), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, label(), TAG_DONE);
    Object *work_page = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, working = label(), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, gauge = IIntuition->NewObject(IFuelGauge->FUELGAUGE_GetClass(), NULL, FUELGAUGE_Min, 0, FUELGAUGE_Max, 100, FUELGAUGE_Percent, TRUE,
            FUELGAUGE_Justification, FGJ_CENTER, TAG_DONE), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, label(), TAG_DONE);
    pages = IIntuition->NewObject(ILayout->PAGE_GetClass(), NULL, PAGE_Add, text_page, PAGE_Add, parts, PAGE_Add, drawer_page, PAGE_Add, work_page,
        PAGE_Current, SHOW_WORK, TAG_DONE);
    Object *middle = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ,
        LAYOUT_AddChild, steps_space = space(&steps_hook, 130, 100), CHILD_WeightedWidth, 0, LAYOUT_AddChild, pages, TAG_DONE);
    Object *bottom = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_EvenSize, TRUE,
        LAYOUT_AddChild, back = button(BACK, "_Back"), LAYOUT_AddChild, next = button(NEXT, "_Next"),
        LAYOUT_AddChild, cancel = button(CANCEL, "_Cancel"), TAG_DONE);
    Object *all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, middle, LAYOUT_AddChild, bottom, CHILD_WeightedHeight, 0, TAG_DONE);
    if (!paper || !scroller || !parts || !drawer || !space_text || !working || !gauge || !pages || !steps_space || !back || !next || !cancel || !all) return 0;
    if (banner.argb) {
        Object *b = space(&banner_hook, 200, banner.h + 4);
        if (b) all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
            LAYOUT_AddChild, b, CHILD_WeightedHeight, 0, CHILD_MaxHeight, banner.h + 4, LAYOUT_AddChild, all, TAG_DONE);
        height += banner.h;
    }
    window = IIntuition->NewObject(IWindow->WINDOW_GetClass(), NULL, WA_Title, title, WA_ScreenTitle, "Alpaca " VERSION, WA_CloseGadget, TRUE, WA_DragBar, TRUE,
        WA_DepthGadget, TRUE, WA_SizeGadget, TRUE, WA_Activate, TRUE, WA_Width, width, WA_Height, height,
        WA_IDCMP, IDCMP_CLOSEWINDOW | IDCMP_GADGETUP | IDCMP_MOUSEBUTTONS | IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE | IDCMP_NEWSIZE | IDCMP_RAWKEY,
        WINDOW_Position, WPOS_CENTERSCREEN, WINDOW_IDCMPHook, &idcmp_hook, WINDOW_IDCMPHookBits, IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE,
        WINDOW_Layout, all, TAG_DONE);
    return window && (win = (struct Window *)IIntuition->IDoMethod(window, WM_OPEN, NULL));
}

/* Waits for Back, Next or Cancel. */
static int answer(void)
{
    uint32 sig = 0;
    IIntuition->GetAttr(WINDOW_SigMask, window, &sig);
    for (wanted = 0;;) {
        events();
        if (wanted) return wanted;
        if (IExec->Wait(sig | SIGBREAKF_CTRL_C) & SIGBREAKF_CTRL_C) return CANCEL;
    }
}

static int walk(int update)
{
    const char *err = NULL;
    uint8_t *text = NULL;
    int done = 0;
    for (now = 0; now >= 0 && now < nsteps;) {
        Step *s = &steps[now];
        const char *next_text = "_Next";
        int can_next = 1;
        free(text);
        text = NULL;
        switch (s->kind) {
        case S_LICENCE: next_text = "I _agree"; __attribute__((fallthrough));
        case S_TEXT: text = package_resource(pkg, s->text); show_text(text ? (char *)text : "pThis page could not be read.\n"); break;
        case S_PARTS: show(SHOW_PARTS); break;
        case S_DRAWER: show(SHOW_DRAWER); show_space(); break;
        case S_READY:
            err = plan(update);
            if (err == IS_OLDER) { free(text); return RETURN_WARN; }
            show_text(ready_text(err, update));
            next_text = "_Install";
            can_next = !err;
            break;
        case S_WORK:
            show(SHOW_WORK);
            buttons("_Next", 0, 0, 1);
            working_now = 1; aborted = 0;
            err = plan(update);                                  /* again, because time has passed */
            if (!err) err = job_run(&job);
            working_now = 0;
            done = !err;
            now++;
            continue;
        case S_END: show_text(end_text(err)); buttons("_Close", 0, 1, 0); answer(); free(text); return done ? RETURN_OK : RETURN_FAIL;
        }
        buttons(next_text, now > 0, can_next, 1);
        switch (answer()) {
        case NEXT: if (can_next) { if (s->kind == S_PARTS) read_parts(); now++; } break;
        case BACK: if (s->kind == S_PARTS) read_parts(); if (now) now--; break;
        case CANCEL: free(text); return RETURN_WARN;
        }
    }
    free(text);
    return RETURN_WARN;
}

int window_install(Package *p)
{
    int rc = RETURN_FAIL, locked = 0;
    Record old = {0};
    pkg = p;
    view.picture = picture;
    if (p->banner) banner = (Picture){package_resource(p, p->banner - 1), (int)p->resources[p->banner - 1].w, (int)p->resources[p->banner - 1].h};
    selected = calloc(p->ncomponents + 1, 1);
    IExec->NewList(&part_nodes);
    if (!selected || !open_window()) window_message("The window could not be opened.");
    else {
        say = note; progress = busy_progress; poll_user = busy_poll;
        buttons("_Next", 0, 0, 1);
        working_now = 0;
        const char *err = package_check(p);
        if (!err && !(locked = lock_home())) err = fail("Another installation is running, or this drawer can't be used", HOME);
        if (!err) err = journal_recover(0);
        int had = err ? 0 : record_read(p->id, &old);
        if (!err && had < 0) err = "The record of the installed version is damaged.";
        if (!err && notes.s) window_message("An earlier installation was interrupted, so it was undone first.");
        text_free(&notes);
        if (!err) {
            default_selection(p, had ? &old : NULL, selected);
            SET_IN(parts, LISTBROWSER_Labels, ~0);
            make_parts();
            SET_IN(parts, LISTBROWSER_Labels, &part_nodes);
            if (!make_steps(had)) err = NO_MEMORY;
        }
        if (err) window_message(err); else rc = walk(had);
    }
    say = tell_nobody; progress = progress_nobody; poll_user = poll_nobody;
    if (locked) unlock_home();
    if (window) IIntuition->DisposeObject(window);
    win = NULL;
    IListBrowser->FreeListBrowserList(&part_nodes);
    view_fonts_close();
    job_free(&job); record_free(&old); text_free(&page_text); text_free(&notes);
    for (int i = 0; i < VIEW_PICTURES; i++) free((void *)pictures[i].argb);
    free((void *)banner.argb); free(steps); free(selected);
    return rc;
}
