#include "window.h"
#include "ask.h"
#include "install.h"
#include "form.h"
#include "choices.h"
#include "download.h"
#include "earlier.h"
#include "extract.h"
#include "fit.h"
#include "language.h"
#include "notices.h"
#include "script.h"
#include "special.h"
#include "report.h"
#include "restart.h"
#include "view.h"
#include <classes/window.h>
#include <gadgets/button.h>
#include <gadgets/checkbox.h>
#include <gadgets/chooser.h>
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
#include <proto/checkbox.h>
#include <proto/chooser.h>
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
#include <proto/wb.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { BACK = 1, NEXT, CANCEL, SCROLL, PARTS, DRAWER, CHOOSE, ABOUT, CHECK_IT, KEEP, CHOOSE_KEEP, FETCH, UNPACK, WHICH, CHOOSE_OWN = 100 };          /* gadgets, and what the user asked for */
enum { SHOW_TEXT, SHOW_PARTS, SHOW_DRAWER, SHOW_WORK, SHOW_FILES, SHOW_FORM, SHOW_TICKS = SHOW_DRAWER };          /* the pages of the page gadget. The last one is there when uninstalling */
static const char *first_drawer;                                 /* TO in the Shell, or NULL */
typedef enum { S_TEXT, S_LICENCE, S_MISSING, S_FORM, S_PARTS, S_DRAWER, S_REMOVING, S_READY, S_WORK, S_END } StepKind;
typedef struct { StepKind kind; const char *title; uint32_t text; } Step;      /* for a form, text is the number of its page */

static Package *pkg;
static struct Window *win;
static View legal;                                               /* what stands under the progress bar */
static Object *legal_space;
static Object *window, *pages, *paper, *scroller, *parts, *drawer, *space_text, *gauge, *working, *back, *next, *cancel, *about, *check, *steps_space, *get_them;     /* get_them: only if the package has something to download */
static int can_fetch;
static Object *keep, *keep_in, *keep_choose, *drawer_choose, **owns, **own_choose;     /* on the drawer page; owns has one for each component, or NULL */
static Object *unpack, *file_list, *which, *which_text;          /* which: update what was found, or install it somewhere else */
static struct List file_nodes;
static Found found[MOST_FOUND];
static int nfound;
static char usual[PATHLEN];                                      /* the drawer that is suggested otherwise */
static struct List part_nodes;
static Step *steps;
static int nsteps, now, wanted, working_now, aborted;
static View view;
static Text page_text, notes, last_notes;                       /* last_notes: those for the last page */
static void notes_clear(void) { text_free(&notes); text_free(&last_notes); }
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
    struct BitMap *bm = IGraphics->AllocBitMap(b.Width, b.Height, IGraphics->GetBitMapAttr(m->gpr_RPort->BitMap, BMA_DEPTH), BMF_DISPLAYABLE, m->gpr_RPort->BitMap);
    struct Layer_Info *li = bm ? ILayers->NewLayerInfo() : NULL;
    struct Layer *l = li ? ILayers->CreateUpfrontLayer(li, bm, 0, 0, b.Width - 1, b.Height - 1, LAYERSIMPLE, NULL) : NULL;
    if (l) {
        set_colour(l->rp, PAPER);
        IGraphics->RectFill(l->rp, 0, 0, b.Width - 1, b.Height - 1);
        ((Draw)h->h_Data)(l->rp, b.Width, b.Height);
        if (o == paper || o == legal_space) {                                        /* inside its frame, where the page before left its marks */
            set_colour(m->gpr_RPort, PAPER);
            IGraphics->RectFill(m->gpr_RPort, b.Left - 1, b.Top - 1, b.Left + b.Width, b.Top + b.Height);
        }
        IGraphics->BltBitMapRastPort(bm, 0, 0, m->gpr_RPort, b.Left, b.Top, b.Width, b.Height, 0xC0);
        ILayers->DeleteLayer(0, l);
    }
    if (li) ILayers->DisposeLayerInfo(li);
    if (bm) IGraphics->FreeBitMap(bm);
    return 0;
}

static int visible = 1;
static void draw_page(struct RastPort *rp, int w, int h) { visible = h; view_draw(&view, rp, w, h); }
static void draw_banner(struct RastPort *rp, int w, int h)
{
    (void)h;
    if (!banner.argb) return;
    view_picture(rp, &banner, 0, 0, w);
    int more = w - banner.w;                                     /* a wider window: the colours of its right edge go on */
    uint32_t *argb = more > 0 ? malloc((size_t)more * (size_t)banner.h * 4) : NULL;
    if (!argb) return;
    for (int i = 0; i < more * banner.h; i++) memcpy(argb + i, (const uint8_t *)banner.argb + ((size_t)(i / more + 1) * (size_t)banner.w - 1) * 4, 4);
    view_picture(rp, &(Picture){(const void *)argb, more, banner.h}, banner.w, 0, more);
    free(argb);
}
static void draw_steps(struct RastPort *rp, int w, int h)
{
    struct TextFont *f = view_font(0);
    int y = 14;
    IGraphics->SetFont(rp, f);
    IGraphics->SetDrMd(rp, JAM1);
    for (int i = 0; i < nsteps && y < h; i++, y += f->tf_YSize + 8) {
        const char *t = steps[i].title;
        IGraphics->SetSoftStyle(rp, i == now ? FSF_BOLD : 0, FSF_BOLD);
        set_colour(rp, i == now ? ACCENT : i < now ? INK : FAINT);
        if (i == now) IGraphics->RectFill(rp, 4, y, 7, y + f->tf_YSize - 1);
        struct TextExtent e;
        IGraphics->Move(rp, 14, y + f->tf_Baseline);
        IGraphics->Text(rp, t, IGraphics->TextFit(rp, t, strlen(t), &e, NULL, 1, w - 18, f->tf_YSize + 4));
    }
}
static void draw_legal(struct RastPort *rp, int w, int h) { view_draw(&legal, rp, w, h); }
static struct Hook legal_hook = {.h_Entry = (HOOKFUNC)render, .h_Data = draw_legal};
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

static int showing_text, shown_page;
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
    static char lines[PATHLEN + 5000];                           /* a requester doesn't break long lines itself */
    strlcpy(lines, tr(text), sizeof lines);
    char *space = NULL;
    int n = 0;
    for (char *c = lines; *c; c++) {
        if (*c == '\n') { n = 0; space = NULL; continue; }
        if (*c == ' ') space = c;
        if (++n > 64 && space) { *space = '\n'; n = (int)(c - space); space = NULL; }
    }
    const int button = ask_in_window(win, lines, tr(buttons));
    if (button >= 0) return button;
    struct EasyStruct es = {.es_StructSize = sizeof es, .es_Title = (STRPTR)"Alpaca", .es_TextFormat = (STRPTR)"%s", .es_GadgetFormat = (STRPTR)tr(buttons)};
    return IIntuition->EasyRequest(win, &es, NULL, lines);
}
void window_message(const char *text) { ask(text, "OK"); }

static Job job;
static void open_document(const char *name)                      /* as if the user had double-clicked it */
{
    char path[PATHLEN], t[PATHLEN + 200];
    if (place(path, job.drawer, strncmp(name, "{drawer}/", 9) ? name : name + 9) && look(path, NULL) == IS_FILE && IWorkbench->OpenWorkbenchObject(path, TAG_DONE)) return;
    snprintf(t, sizeof t, tr("This document could not be opened:\n%s"), path);
    window_message(t);
}
static void open_link(void)
{
    struct IBox b;
    char url[1100] = "URL:";
    IIntuition->GetAttr(SPACE_RenderBox, paper, (uint32 *)&b);
    if (!showing_text || !view_link(&view, win->MouseX - b.Left, win->MouseY - b.Top, url + 4, sizeof url - 4)) return;
    if (strncmp(url + 4, "http", 4) && strncmp(url + 4, "mailto:", 7)) { open_document(url + 4); return; }
    BPTR f = IDOS->Open(url, MODE_OLDFILE);                      /* AmigaOS starts the user's browser */
    if (f) IDOS->Close(f);
    else { char t[1300]; snprintf(t, sizeof t, tr("This address could not be opened:\n%s"), url + 4); window_message(t); }
}

static void show_space(void);
static void choose_drawer(void);
static void choose_other(Object *gadget);
static void show_keep(void);
static void show_which(void);
static int answer(void);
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
            case BACK: case NEXT: case CANCEL: case ABOUT: case CHECK_IT: case FETCH: case UNPACK: wanted = r & WMHI_GADGETMASK; break;
            case DRAWER: show_space(); break;
            case CHOOSE: choose_drawer(); break;
            case KEEP: show_keep(); break;
            case WHICH: show_which(); show_space(); break;
            case CHOOSE_KEEP: choose_other(keep_in); break;
            default: if ((r & WMHI_GADGETMASK) >= CHOOSE_OWN) choose_other(owns[(r & WMHI_GADGETMASK) - CHOOSE_OWN]);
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
    if (wanted == CANCEL && !aborted)                            /* before anything is changed there is no need to ask */
        aborted = !working_now || ask("Stop the installation?\nEverything will be put back as it was.", "Stop|Continue");
    wanted = 0;
    return aborted;
}

static void busy_progress(const char *what, uint64_t done, uint64_t total)
{
    static uint32_t shown = 1000;
    static const char *last;
    uint32_t p = total ? (uint32_t)(done * 100 / total) : 0;
    if (what != last) SET_IN(working, GA_Text, tr(what));
    if (p != shown) SET_IN(gauge, FUELGAUGE_Level, p);
    last = what; shown = p;
}
static void note(const char *t) { view_add(&notes, 'p', tr(t)); if (!before_only) view_add(&last_notes, 'p', tr(t)); }

/* ---- the pages ---- */

static struct { const char *next; int can_back, can_next, can_cancel; } last_buttons;
static void buttons(const char *next_text, int can_back, int can_next, int can_cancel)
{
    last_buttons.next = next_text; last_buttons.can_back = can_back; last_buttons.can_next = can_next; last_buttons.can_cancel = can_cancel;
    if (back) SET(back, GA_Disabled, !can_back);
    SET(about, GA_Disabled, !can_back && !can_next);             /* while it works */
    if (unpack) SET(unpack, GA_Disabled, shown_page == SHOW_FILES || (!can_back && !can_next));
    if (check) SET(check, GA_Disabled, shown_page == SHOW_TEXT);
    if (get_them) SET(get_them, GA_Disabled, !can_fetch);
    SET(next, GA_Text, tr(next_text), GA_Disabled, !can_next);
    SET(cancel, GA_Disabled, !can_cancel);
}
static void show(int page)
{
    shown_page = page;
    showing_text = page == SHOW_TEXT;
    SET(pages, PAGE_Current, page);
    ILayout->RethinkLayout((struct Gadget *)pages, win, NULL, TRUE);
    if (steps_space) IIntuition->RefreshGList((struct Gadget *)steps_space, win, NULL, 1);
    if (showing_text) { view.top = 0; scroll_to(0); redraw_text(); }
}
static void show_text(const char *t) { view.text = t; view.top = 0; show(SHOW_TEXT); }

static const char *size_text(uint64_t n)
{
    static char t[4][24];
    static int i;
    i = (i + 1) & 3;
    if (n < 10240) snprintf(t[i], sizeof t[i], tr("%lu bytes"), (unsigned long)n);
    else if (n < 10240 * 1024) snprintf(t[i], sizeof t[i], "%lu KB", (unsigned long)(n >> 10));
    else snprintf(t[i], sizeof t[i], "%lu MB", (unsigned long)(n >> 20));
    return t[i];
}
static uint64_t part_size(int only)                              /* -1: all that are selected */
{
    uint64_t n = 0;
    for (uint32_t i = 0; i < pkg->nfiles; i++)
        if (only < 0 ? is_chosen(selected, pkg->files[i].component) : pkg->files[i].component == (uint32_t)only) n += pkg->files[i].size;
    return n;
}

static void make_parts(void)
{
    SET_IN(parts, LISTBROWSER_Labels, ~0);
    IListBrowser->FreeListBrowserList(&part_nodes);
    IExec->NewList(&part_nodes);
    for (uint32_t i = 0; i < pkg->ncomponents; i++) {
        const Component *c = &pkg->components[i];
        struct Node *n = IListBrowser->AllocListBrowserNode(3, LBNA_CheckBox, TRUE, LBNA_Checked, selected[i], LBNA_UserData, i,
            LBNA_Flags, c->required || c->locked ? LBFLG_READONLY : 0,
            LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_Text, c->name,
            LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_Text, size_text(part_size((int)i)),
            LBNA_Column, 2, LBNCA_CopyText, TRUE, LBNCA_Text, *c->note ? c->note : *c->about ? c->about : c->required ? tr("Always installed") : "", TAG_DONE);
        if (n) IExec->AddTail(&part_nodes, n);
    }
    SET_IN(parts, LISTBROWSER_Labels, &part_nodes);
}
static void read_parts(void)
{
    for (struct Node *n = IExec->GetHead(&part_nodes); n; n = IExec->GetSucc(n)) {
        uint32 checked = 0, i = 0;
        IListBrowser->GetListBrowserNodeAttrs(n, LBNA_Checked, &checked, LBNA_UserData, &i, TAG_DONE);
        if (!pkg->components[i].locked) selected[i] = checked || pkg->components[i].required;
    }
}

static const char *target(void)                                  /* the complete path, as the user sees it */
{
    static char t[PATHLEN];
    const char *d = NULL;
    if (drawer) IIntuition->GetAttr(STRINGA_TextVal, drawer, (uint32 *)&d);
    strlcpy(t, d ? d : "", sizeof t);
    return t;
}
static void choose_drawer(void)
{
    static char t[PATHLEN];
    strlcpy(t, target(), sizeof t);
    *IDOS->PathPart(t) = 0;                                      /* start with the drawer around it */
    struct FileRequester *f = IAsl->AllocAslRequestTags(ASL_FileRequest, ASLFR_Window, win, ASLFR_SleepWindow, TRUE, ASLFR_DrawersOnly, TRUE,
        ASLFR_TitleText, tr("Where should its drawer go?"), ASLFR_InitialDrawer, t, TAG_DONE);
    if (f && IAsl->AslRequestTags(f, TAG_DONE)) {
        strlcpy(t, f->fr_Drawer, sizeof t);
        size_t n = strlen(t);
        if (n > 1 && t[n - 1] == '/') t[n - 1] = 0;
        static char in[PATHLEN];                                 /* a renamed drawer of the program that this belongs to? */
        strlcpy(in, t, sizeof in);
        int there = *pkg->home_id && IDOS->AddPart(in, pkg->home_file, sizeof in) && look(in, NULL) == IS_FILE;
        if (!there && !same_name(IDOS->FilePart(t), pkg->drawer)) IDOS->AddPart(t, pkg->drawer, sizeof t);
        SET_IN(drawer, STRINGA_TextVal, t);
    }
    if (f) IAsl->FreeAslRequest(f);
    show_space();
}
/* The drawer that the user picks is taken as it is. */
static void choose_other(Object *gadget)
{
    static char t[PATHLEN];
    const char *d = NULL;
    IIntuition->GetAttr(STRINGA_TextVal, gadget, (uint32 *)&d);
    strlcpy(t, d ? d : "", sizeof t);
    if (look(t, NULL) != IS_DRAWER) *IDOS->PathPart(t) = 0;
    struct FileRequester *f = IAsl->AllocAslRequestTags(ASL_FileRequest, ASLFR_Window, win, ASLFR_SleepWindow, TRUE, ASLFR_DrawersOnly, TRUE,
        ASLFR_TitleText, tr("Choose a drawer"), ASLFR_InitialDrawer, t, TAG_DONE);
    if (f && IAsl->AslRequestTags(f, TAG_DONE)) {
        strlcpy(t, f->fr_Drawer, sizeof t);
        size_t n = strlen(t);
        if (n > 1 && t[n - 1] == '/') t[n - 1] = 0;
        SET_IN(gadget, STRINGA_TextVal, t);
    }
    if (f) IAsl->FreeAslRequest(f);
}
static void show_keep(void)
{
    uint32 how = 0;
    if (!keep) return;
    IIntuition->GetAttr(CHOOSER_Selected, keep, &how);
    SET_IN(keep_in, GA_Disabled, how != IN_DRAWER);
    SET_IN(keep_choose, GA_Disabled, how != IN_DRAWER);
    if (win && shown_page == SHOW_DRAWER) ILayout->RefreshPageGadget((struct Gadget *)keep_in, pages, win, NULL);    /* string.gadget doesn't draw this itself */
}
/* The drawer of the installation that was found, or any other. */
static void show_which(void)
{
    uint32 n = 0;
    static uint32 last;
    if (!nfound) return;
    IIntuition->GetAttr(CHOOSER_Selected, which, &n);
    const int other = n >= (uint32)nfound;
    if (!other || last < (uint32)nfound) SET_IN(drawer, STRINGA_TextVal, other ? usual : found[n].drawer);
    last = n;
    SET_IN(drawer, GA_Disabled, !other);
    SET_IN(drawer_choose, GA_Disabled, !other);
    if (win && shown_page == SHOW_DRAWER) { ILayout->RefreshPageGadget((struct Gadget *)drawer, pages, win, NULL); ILayout->RefreshPageGadget((struct Gadget *)drawer_choose, pages, win, NULL); }
}
/* The page, from what is chosen now. */
static void fill_drawers(int fixed)
{
    show_which();
    if (drawer && fixed) { SET_IN(drawer, GA_Disabled, TRUE); SET_IN(drawer_choose, GA_Disabled, TRUE); }
    for (uint32_t i = 0; i < pkg->ncomponents; i++) {
        if (!owns[i]) continue;
        SET_IN(owns[i], STRINGA_TextVal, pkg->components[i].where, GA_Disabled, !selected[i]);
        SET_IN(own_choose[i], GA_Disabled, !selected[i]);
    }
    if (keep) {
        SET_IN(keep, CHOOSER_Selected, pkg->keep);
        if (*pkg->keep_in) SET_IN(keep_in, STRINGA_TextVal, pkg->keep_in);
        show_keep();
    }
}
static void read_drawers(void)
{
    const char *d;
    for (uint32_t i = 0; i < pkg->ncomponents; i++)
        if (owns[i] && IIntuition->GetAttr(STRINGA_TextVal, owns[i], (uint32 *)&d) && d) strlcpy(pkg->components[i].where, d, sizeof pkg->components[i].where);
    if (!keep) return;
    uint32 how = 0;
    IIntuition->GetAttr(CHOOSER_Selected, keep, &how);
    pkg->keep = (int)how;
    if (IIntuition->GetAttr(STRINGA_TextVal, keep_in, (uint32 *)&d) && d) strlcpy(pkg->keep_in, d, sizeof pkg->keep_in);
}
static void show_space(void)
{
    static char b[400];
    char v[256];
    uint64_t space = 0;
    struct InfoData *id = IDOS->AllocDosObject(DOS_INFODATA, NULL);
    if (!volume_of(target(), v, sizeof v)) v[0] = 0;
    else if (id && IDOS->GetDiskInfoTags(GDI_StringNameInput, v, GDI_InfoData, id, TAG_DONE))
        space = (uint64_t)(uint32)(id->id_NumBlocks - id->id_NumBlocksUsed) * (uint32)id->id_BytesPerBlock;
    if (id) IDOS->FreeDosObject(DOS_INFODATA, id);
    if (space) snprintf(b, sizeof b, tr(space < part_size(-1) ? "It needs %s. %s has only %s free." : "It needs %s. %s has %s free."), size_text(part_size(-1)), v, size_text(space));
    else snprintf(b, sizeof b, tr("It needs %s."), size_text(part_size(-1)));
    SET_IN(space_text, GA_Text, b);
}

static int at_home;                                              /* it goes into the drawer of a program that is known */
static int mend;                                                 /* the user wants damaged files put right */
static int no_lines;                                             /* the user doesn't want the lines for S:Startup-Sequence and S:Network-Startup */
static const char *plan(int update, int first)
{
    static int older;
    if (first) mend = no_lines = 0;
    const char *err;
    if (!update && !at_home && !strchr(target(), ':')) {
        job_free(&job);
        notes_clear();
        return "Please write the complete name of the drawer, for example Work:MyDrawer.";
    }
    for (;;) {
        job_free(&job);
        notes_clear();
        err = job_install(&job, pkg, update || at_home ? NULL : target(), selected, (older ? OLDER_TOO : 0) | (mend ? REPAIR_IT : 0) | (no_lines ? NO_LINES : 0));
        if ((!err || job.unreadable) && first && !mend && job.changed) {
            char q[400];
            snprintf(q, sizeof q, tr("Files that are not as they were installed: %lu. They may be damaged, or you changed them.\nPut them back as they were? Your changes to them would be lost."), (unsigned long)job.changed);
            if (ask(q, "Repair|Keep them")) { mend = 1; continue; }
        }
        if (err != IS_OLDER) return err;
        char t[300];
        snprintf(t, sizeof t, tr("Version %.40s is installed, and it is newer.\nThis installer has version %.40s."), job.takes ? job.earlier : job.old.version, job.takes ? earlier_ours(pkg) : pkg->version);
        if (!ask(t, "Install the older version|Cancel")) return IS_OLDER;
        older = 1;
    }
}

/* A fixed place is shown by the name that the package gives it, not by that of its volume. */
static const char *shown_drawer(void)
{
    static char t[PATHLEN];
    if (!*pkg->place) return job.drawer;
    strlcpy(t, pkg->place, sizeof t);
    return IDOS->AddPart(t, IDOS->FilePart(job.drawer), sizeof t) ? t : job.drawer;
}

/* How to remove a program that has everything in its drawer, before it is installed. */
static const char *removing_text(int update)
{
    char t[PATHLEN + 100], d[PATHLEN];
    Record r;
    if (*pkg->place) { strlcpy(d, pkg->place, sizeof d); IDOS->AddPart(d, pkg->drawer, sizeof d); }
    else if (update && record_read(pkg->id, &r) == 1) { strlcpy(d, r.drawer, sizeof d); record_free(&r); }
    else if (!at_home || !find_home(pkg, d)) strlcpy(d, target(), sizeof d);
    IDOS->SetIoErr(0);
    text_free(&page_text);
    view_add(&page_text, 'h', tr("Uninstalling"));
    snprintf(t, sizeof t, tr("To uninstall %.200s later, delete its drawer:"), pkg->name);
    view_add(&page_text, 'p', t);
    view_add(&page_text, 'l', d);
    view_add(&page_text, 'p', tr("It has no uninstaller, because everything it installs is in this drawer. Only a small record of the installation stays in SYS:Alpaca. It does no harm."));
    for (uint32_t i = 0, any = 0; i < pkg->nactions; i++) {
        if (pkg->actions[i].kind != DO_SETTINGS) continue;
        if (!any++) view_add(&page_text, 'p', tr("Your settings and saved files are in this drawer too. If you want to keep them, first copy these to another place:"));
        view_add(&page_text, 'l', pkg->actions[i].a);
    }
    return page_text.bad ? "p-\n" : page_text.s;
}

static const char *ready_text(const char *err, int update)
{
    update |= job.old.version || job.takes;
    char t[PATHLEN + 100];
    text_free(&page_text);
    if (err) {
        view_add(&page_text, 'h', tr("This can't be installed"));
        view_add(&page_text, 'p', tr(err));
    } else {
        snprintf(t, sizeof t, tr(!update ? "Ready to install %s %s" : !job.old.version || strcmp(job.old.version, pkg->version) ? "Ready to update to %s %s" : job.mended ? "Ready to repair %s %s" : "Ready to change %s %s"), pkg->name, pkg->version);
        view_add(&page_text, 'h', t);
        snprintf(t, sizeof t, tr("Drawer: %s"), shown_drawer());
        view_add(&page_text, 'p', t);
        if (pkg->ncomponents > 1)
            for (uint32_t i = 0; i < pkg->ncomponents; i++) if (selected[i]) {
                const Component *c = &pkg->components[i];
                if (*c->own) snprintf(t, sizeof t, "%s: %s", c->name, c->where);
                view_add(&page_text, 'l', *c->own ? t : c->name);
            }
        snprintf(t, sizeof t, tr("Files: %lu new, %lu replaced, %lu removed. %s will be written."), (unsigned long)job.fresh,
                 (unsigned long)(job.replaced + job.mended), (unsigned long)job.removed, size_text(job.bytes));
        text_add(&page_text, "b\n");
        view_add(&page_text, 'p', t);
        if (job.restart) view_add(&page_text, 'p', tr(job.restart == RESTART_COLD ? "Afterwards the Amiga needs a cold restart." : "Afterwards the Amiga has to be restarted."));
        view_add(&page_text, 'p', tr("Nothing has been changed yet. If something goes wrong or you stop the installation, everything is put back as it was."));
    }
    if (notes.s) text_add(&page_text, "%s", notes.s);
    return page_text.bad ? "p-\n" : page_text.s;
}
/* Files that the program needs, and that the user installs. The user has to agree to that. */
static const char *missing_text(int *missing)
{
    char t[400];
    text_free(&page_text);
    Text list = {0};
    *missing = missing_files(pkg, &list, 0);
    if (*missing) {
        view_add(&page_text, 'h', tr("Missing files"));
        const int needed = missing_needed(pkg);
        if (needed) snprintf(t, sizeof t, tr("%.200s needs these files, which this Amiga doesn't have:"), pkg->name);
        view_add(&page_text, 'p', needed ? t : tr("This Amiga doesn't have these files:"));
        text_add(&page_text, "%s", list.s ? list.s : "");
        if (needed) snprintf(t, sizeof t, tr("You can install %.200s now, but you can't use it before these files are there."), pkg->name);
        else snprintf(t, sizeof t, tr("You can install %.200s now. Only what needs these files won't work before they are there."), pkg->name);
        view_add(&page_text, 'p', t);
        view_add(&page_text, 'p', tr("If you agree, the installation continues anyway, and you install the missing files yourself later."));
        Text offer = {0};
        if ((can_fetch = download_offer(pkg, &offer))) {
            view_add(&page_text, 'H', tr("Or download them now"));
            view_add(&page_text, 'p', tr("If this Amiga is connected to the internet, press Download, and the installer gets these files and installs them with the program:"));
            text_add(&page_text, "%s", offer.s ? offer.s : "");
        }
        text_free(&offer);
    } else {
        view_add(&page_text, 'h', tr("Nothing is missing"));
        view_add(&page_text, 'p', tr("All the files it needs are there now."));
        for (uint32_t i = 0, first = 1; i < pkg->nactions; i++) if (pkg->actions[i].kind == DO_FETCH && downloaded(pkg, pkg->actions[i].a)) {
            if (first) view_add(&page_text, 'p', tr("These were downloaded, and will be installed with the program:"));
            view_add(&page_text, 'l', pkg->actions[i].a);
            first = 0;
        }
    }
    int bad = page_text.bad || list.bad;
    text_free(&list);
    return bad ? "p-\n" : page_text.s;
}

static const char *end_text(const char *err)
{
    char t[PATHLEN + 100];
    uint8_t *own = NULL;
    text_free(&page_text);
    if (err) {
        view_add(&page_text, 'h', tr("Not installed"));
        view_add(&page_text, 'p', tr(err));
        const char *where = job.started && !aborted ? report_write(pkg, &job, err) : NULL;
        if (where) { snprintf(t, sizeof t, tr("A report for the author is in %s"), where); view_add(&page_text, 'p', t); }
    } else {
        for (uint32_t i = 0; i < pkg->npages && !own; i++) if (pkg->pages[i].kind == PAGE_FINISH) own = package_resource(pkg, pkg->pages[i].text);
        size_t head = 0;                                         /* where it is comes after the first heading, or at the top */
        if (own) {
            to_local((char *)own);
            for (const char *s = (char *)own; *s && !head; s += strcspn(s, "\n"), s += *s != 0)
                if (*s == 'h' || *s == 'H') head = (size_t)(s - (char *)own) + strcspn(s, "\n") + 1;
            head = head > strlen((char *)own) ? strlen((char *)own) : head;
            text_add(&page_text, "%.*s", (int)head, (char *)own);
        } else view_add(&page_text, 'h', tr("Installation complete"));
        snprintf(t, sizeof t, tr(!strncmp(pkg->place, "SYS:Documentation", 17) ? "%.200s has been installed. The documents are in %.1800s" : *pkg->place ? "%.200s has been installed. Its own drawer is %.1800s" : "%.200s has been installed in %.1800s"), pkg->name, shown_drawer());
        view_add(&page_text, 'p', t);
        if (job.restart) view_add(&page_text, 'p', restart_text(&job));
        if (own) text_add(&page_text, "%s", (char *)own + head);
        free(own);
        Text list = {0};
        if (missing_files(pkg, &list, 1)) {
            view_add(&page_text, 'H', missing_needed(pkg) ? tr("Before you can use it") : tr("Missing files"));
            view_add(&page_text, 'p', tr("Please install these files, which are still missing:"));
            text_add(&page_text, "%s", list.s ? list.s : "");
        }
        text_free(&list);
        Record now;
        if (pkg->flags & BY_HAND && record_read(pkg->id, &now) == 1) {
            view_add(&page_text, 'H', tr("If you want to remove it later"));
            view_add(&page_text, 'p', tr("This program has no uninstaller. Delete its drawer."));
            if (by_hand_list(&now, &list)) {
                view_add(&page_text, 'p', tr("It also has these outside its drawer. Other programs may use the files too:"));
                for (char *s = list.s, *e; s && *s; s = e + 1) { e = s + strcspn(s, "\n"); *e = 0; view_add(&page_text, 'l', s); }
            }
            record_free(&now);
            text_free(&list);
        }
        IDOS->SetIoErr(0);
    }
    if (last_notes.s) text_add(&page_text, "%s", last_notes.s);
    return page_text.bad ? "p-\n" : page_text.s;
}

static void add_step(StepKind k, const char *title, uint32_t text)
{
    steps[nsteps++] = (Step){k, title, text};
}
static int make_steps(int update)
{
    if (!(steps = calloc(pkg->npages + 8, sizeof *steps))) return 0;
    for (uint32_t i = 0; i < pkg->npages; i++) {
        const Page *g = &pkg->pages[i];
        if (!g->skip && g->kind != PAGE_FINISH && g->kind != PAGE_NOTICE && g->kind != PAGE_PROGRESS) add_step(g->kind == PAGE_LICENCE ? S_LICENCE : g->kind == PAGE_FORM ? S_FORM : S_TEXT, g->title, g->kind == PAGE_FORM ? i : g->text);
    }
    Text list = {0};
    if (missing_files(pkg, &list, 1)) add_step(S_MISSING, tr("Missing files"), 0);
    text_free(&list);
    int choice = 0;
    for (uint32_t i = 0; i < pkg->ncomponents; i++) choice |= !pkg->components[i].required && !pkg->components[i].locked;
    if (choice) add_step(S_PARTS, tr("Components"), 0);
    static char home[PATHLEN];
    at_home = !update && (*pkg->place || (!first_drawer && find_home(pkg, home)));
    int more = keep != NULL;
    for (uint32_t i = 0; i < pkg->ncomponents; i++) more |= owns[i] != NULL;
    if ((!update && !at_home) || more) add_step(S_DRAWER, tr("Drawer"), 0);
    if (pkg->flags & ONLY_DRAWER) add_step(S_REMOVING, tr("Uninstalling"), 0);
    add_step(S_READY, tr("Ready"), 0);
    add_step(S_WORK, tr("Installing"), 0);
    const char *t = tr("Finished");
    for (uint32_t i = 0; i < pkg->npages; i++) if (pkg->pages[i].kind == PAGE_FINISH) t = pkg->pages[i].title;
    add_step(S_END, t, 0);
    return 1;
}

/* ---- the window ---- */

static Object *label(void)
{
    return IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ReadOnly, TRUE, GA_Underscore, 0, BUTTON_BevelStyle, BVS_NONE, BUTTON_Transparent, TRUE,
                                 BUTTON_Justification, BCJ_LEFT, GA_Text, "", TAG_DONE);
}
static Object *button(int id, const char *text)
{
    return IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ID, id, GA_RelVerify, TRUE, GA_Text, tr(text), TAG_DONE);
}
static Object *space(struct Hook *h, int width, int height)
{
    return IIntuition->NewObject(ISpace->SPACE_GetClass(), NULL, GA_ReadOnly, TRUE, SPACE_Transparent, TRUE, SPACE_MinWidth, width,
                                 SPACE_MinHeight, height, SPACE_RenderHook, h, SPACE_BevelStyle, BVS_FIELD, TAG_DONE);
}
/* A drawer that can be written or chosen, under its label. */
static Object *drawer_row(const char *text, const char *first, int id, int choose, Object **gadget, Object **choose_gadget)
{
    Object *t = label();
    if (t) IIntuition->SetAttrs(t, GA_Text, text, TAG_DONE);
    *choose_gadget = button(choose, choose == CHOOSE ? "C_hoose..." : "Choose...");
    *gadget = IIntuition->NewObject(IString->STRING_GetClass(), NULL, GA_ID, id, GA_RelVerify, TRUE, GA_TabCycle, TRUE,
                                    STRINGA_TextVal, first, STRINGA_MaxChars, 1000, TAG_DONE);
    return IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
        LAYOUT_AddChild, t, CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ,
            LAYOUT_AddChild, *gadget, LAYOUT_AddChild, *choose_gadget, CHILD_WeightedWidth, 0, TAG_DONE), CHILD_WeightedHeight, 0, TAG_DONE);
}
static Object *make_drawer_page(const char *start)
{
    static char ask_for[200], texts[8][200], backups[80];
    static const char *shown[4];
    int k = 0;
    Object *all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE, TAG_DONE), *row;
#define ROW(o, weight) IIntuition->SetAttrs(all, LAYOUT_AddChild, o, CHILD_WeightedHeight, weight, TAG_DONE)
    owns = calloc(pkg->ncomponents + 1, sizeof *owns);
    own_choose = calloc(pkg->ncomponents + 1, sizeof *own_choose);
    if (!all || !owns || !own_choose) return NULL;
    if (nfound) {
        static char lines[MOST_FOUND + 1][400];
        static const char *choices[MOST_FOUND + 2];
        int i = 0;
        for (; i < nfound; i++) {
            if (*found[i].version) snprintf(lines[i], sizeof lines[i], tr("Update version %s in %.300s"), found[i].version, found[i].drawer);
            else snprintf(lines[i], sizeof lines[i], tr("Update the one in %.300s"), found[i].drawer);
            choices[i] = lines[i];
        }
        choices[i] = tr("Install it in another drawer");
        which_text = label();
        which = IIntuition->NewObject(IChooser->CHOOSER_GetClass(), NULL, GA_ID, WHICH, GA_RelVerify, TRUE, GA_TabCycle, TRUE, CHOOSER_PopUp, TRUE, CHOOSER_LabelArray, choices, CHOOSER_Selected, 0, TAG_DONE);
        if (!which_text || !which) return NULL;
        IIntuition->SetAttrs(which_text, GA_Text, tr("This seems to be installed already. Please check if it is the right one:"), TAG_DONE);
        ROW(which_text, 0); ROW(which, 0);
    }
    if (!*pkg->place) {                                          /* otherwise there is nothing to choose */
        if (*pkg->home_id) snprintf(ask_for, sizeof ask_for, tr("The drawer that %.100s is in:"), pkg->home_name);
        row = drawer_row(*pkg->home_id ? ask_for : tr("Install it in this drawer:"), start, DRAWER, CHOOSE, &drawer, &drawer_choose);
        if (!row || !drawer) return NULL;
        ROW(row, 0);
    }
    for (uint32_t i = 0; i < pkg->ncomponents; i++) {
        const Component *c = &pkg->components[i];
        if (!*c->own || k == 8) continue;
        snprintf(texts[k], sizeof texts[k], tr("Drawer for %.100s:"), c->name);
        row = drawer_row(texts[k++], c->own, 0, CHOOSE_OWN + (int)i, &owns[i], &own_choose[i]);
        if (!row || !owns[i] || !own_choose[i]) return NULL;
        ROW(row, 0);
    }
    if (pkg->flags & ASK_BACKUPS) {
        shown[BESIDE] = tr("Keep them beside the new ones"); shown[IN_DRAWER] = tr("Keep them in a drawer"); shown[NOT_KEPT] = tr("Don't keep them");
        Object *t = label();
        if (t) IIntuition->SetAttrs(t, GA_Text, tr("Files that are replaced or removed:"), TAG_DONE);
        keep = IIntuition->NewObject(IChooser->CHOOSER_GetClass(), NULL, GA_ID, KEEP, GA_RelVerify, TRUE, GA_TabCycle, TRUE, CHOOSER_PopUp, TRUE, CHOOSER_LabelArray, shown, TAG_DONE);
        snprintf(backups, sizeof backups, "%s%s", look("Work:", NULL) ? "Work:" : "SYS:", tr("Replaced files"));
        row = drawer_row(tr("Drawer for them:"), backups, 0, CHOOSE_KEEP, &keep_in, &keep_choose);
        if (!t || !keep || !row || !keep_in || !keep_choose) return NULL;
        ROW(t, 0); ROW(keep, 0); ROW(row, 0);
    }
    ROW(space_text = label(), 0);
    ROW(label(), 100);
#undef ROW
    return space_text ? all : NULL;
}
/* A form: each question has its label above it, or beside a checkbox. */
static Object *form_page(Page *g)
{
    struct TagItem tags[8 * 5 + 8];
    int n = 0;
#define CHILD(o, weight) (tags[n++] = (struct TagItem){LAYOUT_AddChild, (uint32)(o)}, tags[n++] = (struct TagItem){CHILD_WeightedHeight, weight})
    tags[n++] = (struct TagItem){LAYOUT_Orientation, LAYOUT_ORIENT_VERT};
    tags[n++] = (struct TagItem){LAYOUT_SpaceOuter, TRUE};
    if (*g->intro) { Object *t = label(); if (t) IIntuition->SetAttrs(t, GA_Text, g->intro, TAG_DONE); CHILD(t, 0); }
    for (uint32_t i = 0; i < g->nfields && i < 8; i++) {
        Field *f = &g->fields[i];
        if (f->kind == FIELD_CHECK)
            f->gadget = IIntuition->NewObject(ICheckBox->CHECKBOX_GetClass(), NULL, GA_Text, f->label, GA_Underscore, 0, GA_RelVerify, TRUE, GA_TabCycle, TRUE, TAG_DONE);
        else {
            Object *t = label();
            if (t) IIntuition->SetAttrs(t, GA_Text, f->label, TAG_DONE);
            CHILD(t, 0);
            if (f->kind == FIELD_TEXT)
                f->gadget = IIntuition->NewObject(IString->STRING_GetClass(), NULL, GA_RelVerify, TRUE, GA_TabCycle, TRUE, STRINGA_MaxChars, 1000, TAG_DONE);
            else {
                const char **shown = calloc(f->nchoices + 1, sizeof *shown);     /* kept for as long as the program runs */
                for (uint32_t k = 0; shown && k < f->nchoices; k++) shown[k] = tr(f->choices[k]);
                f->gadget = !shown ? NULL : IIntuition->NewObject(IChooser->CHOOSER_GetClass(), NULL, GA_RelVerify, TRUE, GA_TabCycle, TRUE,
                    CHOOSER_PopUp, TRUE, CHOOSER_LabelArray, shown, TAG_DONE);
            }
        }
        if (!f->gadget) return NULL;
        CHILD(f->gadget, 0);
    }
    tags[n++] = (struct TagItem){LAYOUT_AddChild, (uint32)label()};
    tags[n] = (struct TagItem){TAG_DONE, 0};
#undef CHILD
    return IIntuition->NewObjectA(ILayout->LAYOUT_GetClass(), NULL, tags);
}
static int form_number(uint32_t page)                            /* the forms come after the other pages of the page gadget */
{
    int n = 0;
    for (uint32_t i = 0; i < page; i++) n += pkg->pages[i].kind == PAGE_FORM;
    return n;
}
static void fill_form(const Page *g)
{
    for (uint32_t i = 0; i < g->nfields; i++) {
        const Field *f = &g->fields[i];
        const char *v = form_value(f->id);
        if (f->kind == FIELD_TEXT) SET_IN(f->gadget, STRINGA_TextVal, v);
        else if (f->kind == FIELD_CHECK) SET_IN(f->gadget, GA_Selected, !strcmp(v, "yes"));
        else for (uint32_t k = 0; k < f->nchoices; k++) if (!strcmp(v, f->choices[k])) SET_IN(f->gadget, CHOOSER_Selected, k);
    }
}
static int read_form(Page *g, int check)
{
    const char *err = NULL;
    for (uint32_t i = 0; i < g->nfields && !err; i++) {
        Field *f = &g->fields[i];
        uint32 v = 0;
        IIntuition->GetAttr(f->kind == FIELD_TEXT ? STRINGA_TextVal : f->kind == FIELD_CHECK ? GA_Selected : CHOOSER_Selected, f->gadget, &v);
        err = form_set(f, f->kind == FIELD_TEXT ? v ? (const char *)v : "" : f->kind == FIELD_CHECK ? v ? "yes" : "no" : f->choices[v < f->nchoices ? v : 0]);
    }
    if (!check) return 1;
    if (!err) err = form_missing_in(g);
    if (!err) err = script_call("check", NULL);
    if (err) window_message(err);
    return !err;
}

static Object *make_text_page(void)
{
    return IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_SpaceInner, FALSE,
        LAYOUT_AddChild, paper = space(&page_hook, 260, 160),
        LAYOUT_AddChild, scroller = IIntuition->NewObject(IScroller->SCROLLER_GetClass(), NULL, GA_ID, SCROLL, GA_RelVerify, TRUE,
            SCROLLER_Orientation, SORIENT_VERT, SCROLLER_ArrowDelta, 30, SCROLLER_Total, 1, SCROLLER_Visible, 1, ICA_TARGET, ICTARGET_IDCMP, TAG_DONE),
        CHILD_WeightedWidth, 0, TAG_DONE);
}

/* The list on the left is as wide as its longest line, within limits. */
static int steps_width(void)
{
    const char *names[] = {tr("Components"), tr("Drawer"), tr("Ready"), tr("Installing"), tr("Finished"), tr("Missing files"), tr("Uninstalling")};
    struct RastPort rp;
    int most = 0;
    IGraphics->InitRastPort(&rp);
    IGraphics->SetFont(&rp, view_font(0));
    IGraphics->SetSoftStyle(&rp, FSF_BOLD, FSF_BOLD);
    int later = 0;
    for (uint32_t i = 0; i < pkg->nactions; i++) later |= pkg->actions[i].kind == DO_LATER;
    for (uint32_t i = 0; i < pkg->npages + 5 + (uint32_t)later; i++) {
        const char *t = i < pkg->npages ? pkg->pages[i].kind == PAGE_NOTICE || pkg->pages[i].kind == PAGE_PROGRESS ? "" : pkg->pages[i].title : names[i - pkg->npages];
        int n = IGraphics->TextLength(&rp, t, strlen(t));
        if (n > most) most = n;
    }
    most += 14 + 4 + 8;                                          /* as in draw_steps(), and the thicker letters */
    return most < 130 ? 130 : most > 200 ? 200 : most;
}

static struct Screen *screen;
static int open_window(void)
{
    struct ColumnInfo columns[] = {{45, tr("Component"), CIF_WEIGHTED}, {15, tr("Size"), CIF_WEIGHTED}, {40, tr("Description"), CIF_WEIGHTED}, {-1, (STRPTR)~0, -1}};
    static char title[200];
    struct Screen *s = screen = IIntuition->LockPubScreen(NULL);  /* until the end, because of its pens */
    if (!s) return 0;
    int ok = view_fonts(s), width = s->Width < 668 ? s->Width : 668, height = 553;      /* with the borders */
    if (!ok) return 0;
    const int left = steps_width();
    width += left - 130;
    if (width > s->Width) width = s->Width;
    snprintf(title, sizeof title, "%s %s", pkg->name, pkg->version);
    static char start[PATHLEN];
    if (first_drawer) strlcpy(start, first_drawer, sizeof start);
    else {
        char volume[256];                                        /* a suggested volume that this Amiga has */
        size_t n = strlen(pkg->suggest);
        if (n && volume_of(pkg->suggest, volume, sizeof volume) && look(volume, NULL)) snprintf(start, sizeof start, "%s%s%s", pkg->suggest, pkg->suggest[n - 1] == ':' ? "" : "/", pkg->drawer);
        else snprintf(start, sizeof start, "%s%s", look("Work:", NULL) ? "Work:" : "SYS:", pkg->drawer);
    }
    strlcpy(usual, start, sizeof usual);
    Object *text_page = make_text_page();
    parts = IIntuition->NewObject(IListBrowser->LISTBROWSER_GetClass(), NULL, GA_ID, PARTS, GA_RelVerify, TRUE, LISTBROWSER_ColumnInfo, columns,
        LISTBROWSER_ColumnTitles, TRUE, LISTBROWSER_Labels, &part_nodes, LISTBROWSER_ShowSelected, TRUE, TAG_DONE);
    Object *drawer_page = make_drawer_page(start);
    for (uint32_t i = 0; i < pkg->npages && !legal.text; i++)
        if (pkg->pages[i].kind == PAGE_PROGRESS && (legal.text = (char *)package_resource(pkg, pkg->pages[i].text))) to_local((char *)legal.text);
    legal.picture = picture;
    legal_space = legal.text ? space(&legal_hook, 200, 60) : label();
    Object *work_page = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, working = label(), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, gauge = IIntuition->NewObject(IFuelGauge->FUELGAUGE_GetClass(), NULL, FUELGAUGE_Min, 0, FUELGAUGE_Max, 100, FUELGAUGE_Percent, TRUE,
            FUELGAUGE_Justification, FGJ_CENTER, TAG_DONE), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, legal_space, TAG_DONE);
    struct ColumnInfo file_columns[] = {{80, tr("File"), CIF_WEIGHTED}, {20, tr("Size"), CIF_WEIGHTED}, {-1, (STRPTR)~0, -1}};
    Object *file_text = label();
    if (file_text) IIntuition->SetAttrs(file_text, GA_Text, tr("Select files, more than one with Shift, or none to unpack them all."), TAG_DONE);
    file_list = IIntuition->NewObject(IListBrowser->LISTBROWSER_GetClass(), NULL, GA_RelVerify, TRUE, LISTBROWSER_ColumnInfo, file_columns,
        LISTBROWSER_ColumnTitles, TRUE, LISTBROWSER_Labels, &file_nodes, LISTBROWSER_ShowSelected, TRUE, LISTBROWSER_MultiSelect, TRUE, TAG_DONE);
    Object *files_page = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
        LAYOUT_AddChild, file_text, CHILD_WeightedHeight, 0, LAYOUT_AddChild, file_list, TAG_DONE);
    struct TagItem *tags = calloc(pkg->npages + 7, sizeof *tags);
    if (!tags) return 0;
    int n = 0;
    Object *const first[] = {text_page, parts, drawer_page, work_page, files_page};
    for (int i = 0; i < 5; i++) tags[n++] = (struct TagItem){PAGE_Add, (uint32)first[i]};
    for (uint32_t i = 0; i < pkg->npages; i++) {
        if (pkg->pages[i].kind != PAGE_FORM) continue;
        Object *o = form_page(&pkg->pages[i]);
        if (!o) { free(tags); return 0; }
        tags[n++] = (struct TagItem){PAGE_Add, (uint32)o};
    }
    tags[n++] = (struct TagItem){PAGE_Current, SHOW_WORK};
    tags[n] = (struct TagItem){TAG_DONE, 0};
    pages = IIntuition->NewObjectA(ILayout->PAGE_GetClass(), NULL, tags);
    free(tags);
    Object *middle = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ,
        LAYOUT_AddChild, IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
            LAYOUT_AddChild, steps_space = space(&steps_hook, left, 100),
            LAYOUT_AddChild, unpack = button(UNPACK, "_Unpack..."), CHILD_WeightedHeight, 0,
            LAYOUT_AddChild, about = button(ABOUT, "Licence_s..."), CHILD_WeightedHeight, 0, TAG_DONE), CHILD_WeightedWidth, 0,
        LAYOUT_AddChild, pages, TAG_DONE);
    for (uint32_t i = 0; i < pkg->nactions && !get_them; i++) if (pkg->actions[i].kind == DO_FETCH) get_them = button(FETCH, "_Download");
    Object *bottom = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_EvenSize, TRUE,
        LAYOUT_AddChild, back = button(BACK, "_Back"),
        get_them ? LAYOUT_AddChild : TAG_IGNORE, get_them, LAYOUT_AddChild, next = button(NEXT, "_Next"),
        LAYOUT_AddChild, cancel = button(CANCEL, "_Cancel"), TAG_DONE);
    Object *all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, middle, LAYOUT_AddChild, bottom, CHILD_WeightedHeight, 0, TAG_DONE);
    if (!paper || !scroller || !parts || !drawer_page || !space_text || !working || !gauge || !pages || !steps_space || !back || !next || !cancel || !about || !unpack || !file_list || !files_page || !all) return 0;
    if (banner.argb) {
        Object *b = space(&banner_hook, 200, banner.h + 4);
        if (b) all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
            LAYOUT_AddChild, b, CHILD_WeightedHeight, 0, CHILD_MaxHeight, banner.h + 4, LAYOUT_AddChild, all, TAG_DONE);
        height += banner.h;
    }
    if (height > screen->Height) height = screen->Height;
    window = IIntuition->NewObject(IWindow->WINDOW_GetClass(), NULL, WA_PubScreen, screen, WA_Title, title, WA_ScreenTitle, "Alpaca " VERSION, WA_CloseGadget, TRUE, WA_DragBar, TRUE,
        WA_DepthGadget, TRUE, WA_SizeGadget, TRUE, WA_Activate, TRUE, WA_Width, width, WA_Height, height,
        WA_IDCMP, IDCMP_CLOSEWINDOW | IDCMP_GADGETUP | IDCMP_MOUSEBUTTONS | IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE | IDCMP_NEWSIZE | IDCMP_RAWKEY,
        WINDOW_Position, WPOS_CENTERSCREEN, WINDOW_IDCMPHook, &idcmp_hook, WINDOW_IDCMPHookBits, IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE,
        WINDOW_Layout, all, TAG_DONE);
    return window && (win = (struct Window *)IIntuition->IDoMethod(window, WM_OPEN, NULL));
}

/* A text over the page that is shown now, until it is closed. */
static void show_over(const Text *text)
{
    const char *next_text = last_buttons.next;
    int page = shown_page, can_back = last_buttons.can_back, can_next = last_buttons.can_next, can_cancel = last_buttons.can_cancel;
    View before = view;
    int fetch = can_fetch;
    can_fetch = 0;
    show_text(text->bad ? "p-\n" : text->s);
    buttons("C_lose", 0, 1, 0);
    SET(about, GA_Disabled, TRUE);
    answer();
    view.text = before.text;
    show(page);
    if (showing_text) scroll_to(before.top);
    can_fetch = fetch;
    buttons(next_text, can_back, can_next, can_cancel);
}
static void show_licences(Package *p)
{
    Text text = {0};
    licences_text(&text, p);
    show_over(&text);
    text_free(&text);
}

/* ---- unpacking, instead of installing ---- */

static int by_name(const void *a, const void *b)
{
    static char x[PATHLEN], y[PATHLEN];
    extract_name(pkg, &pkg->files[*(const uint32_t *)a], x, sizeof x); extract_name(pkg, &pkg->files[*(const uint32_t *)b], y, sizeof y);
    return strcasecmp(x, y);
}
static void make_files(void)
{
    static char name[PATHLEN];
    uint32_t *order = calloc(pkg->nfiles + 1, sizeof *order);
    if (!order || IExec->GetHead(&file_nodes)) { free(order); return; }     /* it stays the same */
    uint32_t n_files = 0;
    for (uint32_t i = 0; i < pkg->nfiles; i++) if (extract_has(&pkg->files[i])) order[n_files++] = i;
    qsort(order, n_files, sizeof *order, by_name);
    SET_IN(file_list, LISTBROWSER_Labels, ~0);
    for (uint32_t i = 0; i < n_files; i++) {
        extract_name(pkg, &pkg->files[order[i]], name, sizeof name);
        struct Node *n = IListBrowser->AllocListBrowserNode(2, LBNA_UserData, order[i], LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_Text, name,
            LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_Text, size_text(pkg->files[order[i]].size), TAG_DONE);
        if (n) IExec->AddTail(&file_nodes, n);
    }
    SET_IN(file_list, LISTBROWSER_Labels, &file_nodes);
    free(order);
}
/* The drawer for them: a new one in what the user chooses, or for a single file that itself. */
static int unpack_to(char *out, size_t size, int single)
{
    char name[130];
    int ok = 0;
    struct FileRequester *f = IAsl->AllocAslRequestTags(ASL_FileRequest, ASLFR_Window, win, ASLFR_SleepWindow, TRUE, ASLFR_DrawersOnly, TRUE,
        ASLFR_TitleText, tr("Where should the files go?"), ASLFR_InitialDrawer, "RAM:", TAG_DONE);
    if (f && IAsl->AslRequestTags(f, TAG_DONE)) for (int i = 1; i < 1000 && !ok; i++) {
        strlcpy(out, f->fr_Drawer, size);
        if (i == 1) snprintf(name, sizeof name, "%.90s files", pkg->drawer); else snprintf(name, sizeof name, "%.90s files %d", pkg->drawer, i);
        if (!*out || (!single && !IDOS->AddPart(out, name, size))) break;
        ok = single || !look(out, NULL);
    }
    if (f) IAsl->FreeAslRequest(f);
    IDOS->SetIoErr(0);
    return ok;
}
static void unpack_files(void)
{
    static char to[PATHLEN], t[PATHLEN + 100];
    const char *next_text = last_buttons.next;
    const int page = shown_page, can_back = last_buttons.can_back, can_next = last_buttons.can_next, can_cancel = last_buttons.can_cancel, fetch = can_fetch, top = view.top;
    uint8_t *chosen = calloc(pkg->nfiles + 1, 1);
    can_fetch = 0;
    make_files();
    show(SHOW_FILES);
    buttons("Unpack _now", 1, 1, 0);
    while (chosen && answer() == NEXT) {
        uint32_t n = 0;
        for (struct Node *x = IExec->GetHead(&file_nodes); x; x = IExec->GetSucc(x)) {
            uint32 on = 0, i = 0;
            IListBrowser->GetListBrowserNodeAttrs(x, LBNA_Selected, &on, LBNA_UserData, &i, TAG_DONE);
            chosen[i] = on != 0;
            n += on != 0;
        }
        if (!unpack_to(to, sizeof to, n == 1)) continue;
        show(SHOW_WORK);
        buttons("Unpack _now", 0, 0, 1);
        aborted = 0;
        const char *err = extract(pkg, to, n ? chosen : NULL);
        if (!err) { snprintf(t, sizeof t, tr("The files are in %s"), to); window_message(t); }
        else if (!aborted) window_message(err);
        aborted = 0;
        show(SHOW_FILES);
        buttons("Unpack _now", 1, 1, 0);
        if (!err) break;
    }
    free(chosen);
    notes_clear();
    show(page);
    if (showing_text) scroll_to(top);
    can_fetch = fetch;
    buttons(next_text, can_back, can_next, can_cancel);
}

/* Waits for Back, Next or Cancel. */
static int broken;                                               /* by Ctrl-C */
static int answer(void)
{
    uint32 sig = 0;
    IIntuition->GetAttr(WINDOW_SigMask, window, &sig);
    for (wanted = 0;;) {
        events();
        if (wanted == ABOUT && pkg) { show_licences(pkg); wanted = 0; }
        if (wanted == UNPACK) { if (pkg && shown_page != SHOW_FILES) unpack_files(); wanted = 0; }
        if (wanted) return wanted;
        if (IExec->Wait(sig | SIGBREAKF_CTRL_C) & SIGBREAKF_CTRL_C) { broken = 1; return CANCEL; }
    }
}

/* A program that runs has its old files open, and writes its settings when it ends. */
static int nothing_runs(void)
{
    for (;;) {
        Text names = {0};
        char t[700];
        const int n = job_running(&job, &names);
        snprintf(t, sizeof t, tr("These programs are running, and should be ended first:\n%.500s"), names.s ? names.s : "");
        text_free(&names);
        const int what = n ? ask(t, "They are ended|Go on anyway|Cancel") : 2;
        if (what != 1) return what == 2;
    }
}

/* The drawers of AmigaOS that get files are all on one page, which can be scrolled. So the window keeps its size, and nothing is left out. */
static Text drawers_text;
static int drawers_found;
static int found_drawer(const char *drawer, const char *why, const char *files)
{
    char line[600];
    if (!drawers_found++) {
        char s[400];
        view_add(&drawers_text, 'h', tr("Special drawers"));
        snprintf(s, sizeof s, tr("%.200s installs files in drawers that AmigaOS or other programs use. Please look at them before you agree."), pkg->name);
        view_add(&drawers_text, 'p', s);
    }
    view_add(&drawers_text, 'H', drawer);
    while (*files) {
        const size_t n = strcspn(files, "\n");
        snprintf(line, sizeof line, "%.*s", (int)n, files);
        view_add(&drawers_text, 'l', line);
        files += n + (files[n] != 0);
    }
    view_add(&drawers_text, 'p', tr(why));
    return 1;
}
/* NEXT, BACK or CANCEL. */
static int agrees_to_drawers(void)
{
    text_free(&drawers_text);
    drawers_found = 0;
    if (special_ask(&job, 0, found_drawer) < 0 || drawers_text.bad) { window_message(NO_MEMORY); return BACK; }
    if (!drawers_found) return NEXT;
    view_add(&drawers_text, 'p', tr("Nothing has been changed yet. If you don't agree, nothing is installed."));
    if (drawers_text.bad) { window_message(NO_MEMORY); return BACK; }
    show_text(drawers_text.s);
    buttons("I _agree", 1, 1, 1);
    return answer();
}
/* The lines for files that start the Amiga, each file with a question of its own. */
static int agrees_to_lines(void)
{
    static char t[PATHLEN + 4400];
    for (int i = 0; i < START_FILES; i++) {
        if (!job.lines[i].s) continue;
        snprintf(t, sizeof t, tr("%.100s adds lines to %s:\n\n%.2500s\nYour Amiga runs this file each time it starts. A wrong line can keep it from starting. The old file is kept as %s.before-alpaca.\n\nDo you agree?"), pkg->name, start_files[i], job.lines[i].s, start_files[i]);
        const int r = ask(t, job.needs[i] ? "I agree|Cancel" : "I agree|Install without them|Cancel");
        if (!r) return 0;
        if (r == 2) no_lines = 1;                                /* no lines at all, except those that the program needs */
    }
    return 1;
}
/* The last page. If the installation can't work without a restart, there is no Later. The user still chooses the moment. */
static void finish(void)
{
    if (!job.restart) { buttons("C_lose", 0, 1, 0); answer(); return; }
    buttons("_Restart now", 0, 1, !job.must_restart);
    SET(cancel, GA_Text, tr("_Later"));
    for (;;) {
        int what = answer();
        if (what == NEXT) { restart_wanted = job.restart; return; }
        if (what == CANCEL && (broken || !job.must_restart)) return;
        if (what == CANCEL) window_message(restart_text(&job));
    }
}

static int walk(int update)
{
    const char *err = NULL;
    uint8_t *text = NULL;
    int done = 0, missing;
    for (now = 0; now >= 0 && now < nsteps;) {
        Step *s = &steps[now];
        const char *next_text = "_Next";
        int can_next = 1;
        free(text);
        text = NULL;
        can_fetch = 0;
        switch (s->kind) {
        case S_LICENCE: next_text = "I _agree"; __attribute__((fallthrough));
        case S_TEXT: text = package_resource(pkg, s->text); if (text) to_local((char *)text); show_text(text ? (char *)text : "p?\n"); break;
        case S_MISSING: show_text(missing_text(&missing)); if (missing) next_text = "I _agree"; break;
        case S_FORM: fill_form(&pkg->pages[s->text]); show(SHOW_FORM + form_number(s->text)); break;
        case S_PARTS: make_parts(); show(SHOW_PARTS); break;
        case S_DRAWER: fill_drawers(update || at_home); show(SHOW_DRAWER); show_space(); break;
        case S_REMOVING: show_text(removing_text(update)); break;
        case S_READY:
            aborted = 0;
            err = plan(update, 1);
            if (err == IS_OLDER || aborted) { free(text); return RETURN_WARN; }
            show_text(ready_text(err, update));
            next_text = "_Install";
            can_next = !err;
            break;
        case S_WORK:
            show(SHOW_WORK);
            buttons("_Next", 0, 0, 1);
            working_now = 1; aborted = 0;
            err = plan(update, 0);                               /* again, because time has passed */
            if (!err) err = job_run(&job);
            working_now = 0;
            done = !err;
            if (done) restart_look(&job);
            now++;
            continue;
        case S_END: show_text(end_text(err)); if (done) finish(); else { buttons("C_lose", 0, 1, 0); answer(); } free(text); return done ? RETURN_OK : RETURN_FAIL;
        }
        buttons(next_text, now > 0, can_next, 1);
        switch (answer()) {
        case NEXT:
            if (!can_next) break;
            if (s->kind == S_PARTS) read_parts();
            if (s->kind == S_DRAWER) read_drawers();
            if (s->kind == S_FORM && !read_form(&pkg->pages[s->text], 1)) break;
            if (s->kind == S_READY) {
                const int what = agrees_to_drawers();
                if (what == CANCEL) { free(text); return RETURN_WARN; }
                if (what != NEXT || !agrees_to_lines() || !nothing_runs()) break;
            }
            now++;
            break;
        case BACK: if (s->kind == S_PARTS) read_parts(); if (s->kind == S_DRAWER) read_drawers(); if (s->kind == S_FORM) read_form(&pkg->pages[s->text], 0); if (now) now--; break;
        case FETCH:
            can_fetch = 0;
            show(SHOW_WORK);
            buttons("_Next", 0, 0, 1);
            aborted = 0;
            err = download_all(pkg);
            if (err && !aborted) window_message(err);
            aborted = 0;                                         /* only the download was cancelled */
            break;
        case CANCEL: free(text); return RETURN_WARN;
        }
    }
    free(text);
    return RETURN_WARN;
}

static const char *recover(void)
{
    const char *err = journal_recover(0);
    static char t[PATHLEN + 500];
    if (!err) return NULL;
    snprintf(t, sizeof t, tr("%s\n\nYou can try again later, or give up undoing the old installation."), tr(err));
    return ask(t, "Try again later|Give up undoing it") ? "Nothing was changed." : journal_recover(1);
}

int window_install(Package *p, const char *to)
{
    int rc = RETURN_FAIL, locked = 0;
    Record old = {0};
    pkg = p;
    view.picture = picture;
    first_drawer = to;
    if (p->banner) banner = (Picture){package_resource(p, p->banner - 1), (int)p->resources[p->banner - 1].w, (int)p->resources[p->banner - 1].h};
    selected = calloc(p->ncomponents + 1, 1);
    IExec->NewList(&part_nodes);
    IExec->NewList(&file_nodes);
    const int known = record_read(p->id, &old);                  /* only a look. It is read again when nobody else can change it */
    IDOS->SetIoErr(0);
    if (known == 1 && !*p->place && !look(old.drawer, NULL) && moved_find(&old, found[0].drawer)) { strlcpy(found[0].version, old.version, sizeof found[0].version); nfound = 1; }
    else if (!known && !to) nfound = earlier_find(p, found);
    record_free(&old);
    IDOS->SetIoErr(0);
    if (!selected || !open_window()) window_message("The window could not be opened.");
    else {
        say = note; progress = busy_progress; poll_user = busy_poll;
        buttons("_Next", 0, 0, 1);
        working_now = 0;
        aborted = 0;
        const char *err = package_check(p);
        const int whole = !err;
        if (!err && !(locked = lock_home())) err = fail("Another installation is running, or this drawer can't be used", HOME);
        if (!err) err = recover();
        int had = err ? 0 : record_read(p->id, &old);
        if (!err && had < 0) err = record_bad(had, p->id);
        if (!err && notes.s) window_message("An earlier installation was interrupted, so it was undone first.");
        notes_clear();
        if (!err) {
            err = package_fit(p);
            default_selection(p, had ? &old : NULL, selected);
            form_start(p, had ? &old : NULL);
            choices_start(p, had ? &old : NULL);
            if (had && drawer && !nfound) SET_IN(drawer, STRINGA_TextVal, old.drawer);
            if (!err) err = script_open(p, selected, had ? &old : NULL);
            if (!err && !make_steps(had && !nfound)) err = NO_MEMORY;
        }
        if (aborted) rc = RETURN_WARN; else if (whole && err) { if (ask(err, "Unpack the files|Close")) unpack_files(); }
        else if (err) window_message(err); else rc = walk(had && !nfound);
    }
    say = tell_nobody; progress = progress_nobody; poll_user = poll_nobody;
    download_end();
    if (locked) unlock_home();
    if (window) IIntuition->DisposeObject(window);
    win = NULL;
    IListBrowser->FreeListBrowserList(&part_nodes);
    IListBrowser->FreeListBrowserList(&file_nodes);
    view_fonts_close();
    if (screen) IIntuition->UnlockPubScreen(NULL, screen);
    screen = NULL;
    script_close(); form_end();
    job_free(&job); record_free(&old); text_free(&page_text); notes_clear();
    for (int i = 0; i < VIEW_PICTURES; i++) free((void *)pictures[i].argb);
    free((void *)banner.argb); free(steps); free(selected); free(owns); free(own_choose);
    return rc;
}

/* ---- uninstalling ---- */

static struct List programs;
static void add_program(const char *id, const Record *r)
{
    struct Node *n = IListBrowser->AllocListBrowserNode(3, LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_Text, r ? r->name : id,
        LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_Text, r ? r->version : "?", LBNA_Column, 2, LBNCA_CopyText, TRUE, LBNCA_Text, r ? r->drawer : tr("(damaged)"), TAG_DONE);
    char *copy = strdup(id);
    if (n && copy) { n->ln_Name = copy; IExec->AddTail(&programs, n); }
    else { free(copy); if (n) IListBrowser->FreeListBrowserNode(n); }
}
static void free_programs(void)
{
    struct Node *n;
    while ((n = IExec->RemHead(&programs))) { free(n->ln_Name); IListBrowser->FreeListBrowserNode(n); }
}
static void list_programs(Object *list)
{
    SET_IN(list, LISTBROWSER_Labels, ~0);
    free_programs();
    record_each(add_program);
    SET_IN(list, LISTBROWSER_Labels, &programs, LISTBROWSER_Selected, -1);
    show(SHOW_PARTS);                                            /* only this draws the new list */
}

/* A new drawer for the copy, in one that the user chooses. */
static int choose_copy(char *out, size_t size)
{
    char name[120];
    int ok = 0;
    char beside[PATHLEN];                                        /* not RAM:, where a copy is gone after a restart */
    const char *own = IDOS->FilePart(job.drawer);
    strlcpy(beside, job.drawer, sizeof beside);
    *IDOS->PathPart(beside) = 0;
    snprintf(name, sizeof name, "%.90s settings", *own ? own : "Alpaca");
    struct FileRequester *f = IAsl->AllocAslRequestTags(ASL_FileRequest, ASLFR_Window, win, ASLFR_SleepWindow, TRUE, ASLFR_DrawersOnly, TRUE,
        ASLFR_TitleText, tr("Where should the copy go?"), ASLFR_InitialDrawer, beside, TAG_DONE);
    if (f && IAsl->AslRequestTags(f, TAG_DONE)) for (int i = 1; i < 1000; i++) {
        strlcpy(out, f->fr_Drawer, size);
        char numbered[130];
        if (i == 1) strlcpy(numbered, name, sizeof numbered); else snprintf(numbered, sizeof numbered, "%s %d", name, i);
        if (!*out || !IDOS->AddPart(out, numbered, size)) break;
        if (!look(out, NULL)) { ok = 1; break; }
    }
    if (f) IAsl->FreeAslRequest(f);
    return ok;
}

/* The user decides about their own files. question says what is uninstalled. Returns 0 to cancel. */
static int ask_settings(char *question, size_t size, int *settings, char to[PATHLEN])
{
    static char sure[200];
    size_t k = strlen(question);
    k += snprintf(question + k, size - k, tr("\n\nYour settings and your work (files: %lu):"), (unsigned long)job.nsettings);
    int lines = 0;
    for (const char *s = job.where.s; *s && k < size; s += strcspn(s, "\n") + 1) {
        if (++lines > 8) { snprintf(question + k, size - k, "\n..."); break; }
        k += snprintf(question + k, size - k, "\n%.*s", (int)strcspn(s, "\n"), s);
    }
    for (;;) {
        const int all_inside = job.whole && job.ninside == job.nsettings;
        int how = ask(question, all_inside ? "Copy them, then uninstall...|Delete them too|Leave the drawer|Cancel" :
                                job.whole ? "Keep those outside it|Copy them, then remove...|Remove them too|Leave the drawer|Cancel" : "Keep them|Copy them, then remove...|Remove them too|Cancel");
        if (!how) return 0;
        how += all_inside;
        if (how == 4) { *settings = KEEP_SETTINGS | KEEP_DRAWER; return 1; }
        if (how == 2 && !choose_copy(to, PATHLEN)) continue;
        snprintf(sure, sizeof sure, tr("Remove your settings and your work too (files: %lu)? You can't get them back."), (unsigned long)job.nsettings);
        if (how == 3 && !ask(sure, "Remove them|Back")) continue;
        *settings = how == 1 ? KEEP_SETTINGS : how == 2 ? COPY_SETTINGS : REMOVE_SETTINGS;
        return 1;
    }
}

static int is_plain(const Shared *s) { return !s->before && !s->changed && !s->others.len; }
/* Files in C:, LIBS: and so on: the user decides, and is told what speaks against it. Nothing is removed without a yes.
   Those that nothing special is known about come first, in one question. Returns 0 to cancel. */
static int ask_each(Shared *all, uint32_t n, uint8_t *remove)
{
    static char t[2 * PATHLEN + 2000];
    static const char why[] = "Other programs may use it too, and may stop working without it. Alpaca can't find that out for certain, so it is your decision.";
    uint32_t plain = 0, left = 0;
    int each = 0;
    Text names = {0};
    for (uint32_t i = 0; i < n; i++) {
        if (!all[i].path) continue;
        left++;
        if (is_plain(&all[i])) { if (++plain <= 12) text_add(&names, "%s\n", all[i].path); else if (plain == 13) text_add(&names, "...\n"); }
    }
    if (plain > 1) {
        snprintf(t, sizeof t, tr("These files (%lu) are in places that all programs use:\n%.2500s\nOther programs may use them too, and may stop working without them. Alpaca can't find that out for certain, so it is your decision."), (unsigned long)plain, names.s ? names.s : "");
        int how = ask(t, "Keep them|Remove them too|Ask for each|Cancel");
        if (!how) { text_free(&names); return 0; }
        each = how == 3;
        if (!each) left -= plain;
        for (uint32_t i = 0; i < n && how == 2; i++) remove[i] = all[i].path && is_plain(&all[i]);
    } else each = 1;
    text_free(&names);
    for (uint32_t i = 0; i < n && left; i++) {
        const Shared s = all[i];
        if (!s.path || (!each && is_plain(&s))) continue;
        size_t k = snprintf(t, sizeof t, tr("Remove this file too?\n%.1000s\n\nIt is in a place that all programs use."), s.path);
        k += snprintf(t + k, sizeof t - k, " %s", tr(why));
        if (s.others.len) { k += snprintf(t + k, sizeof t - k, "\n\n"); k += snprintf(t + k, sizeof t - k, tr("These programs, also installed with Alpaca, use it: %.500s"), s.others.s); }
        if (s.before) k += snprintf(t + k, sizeof t - k, "\n\n%s", tr("It was already there before this program was installed."));
        if (s.changed) k += snprintf(t + k, sizeof t - k, "\n\n%s", tr("It has been changed since this program was installed, perhaps by another program."));
        int how = left > 1 ? ask(t, "Keep it|Remove it|Keep all the others too|Cancel") : ask(t, "Keep it|Remove it|Cancel");
        if (!how) return 0;
        remove[i] = how == 2;
        if (how == 3) break;
        left--;
    }
    return 1;
}

static const char *shared_name(const Record *r, uint32_t i) { return (i < r->nshared ? r->shared[i] : r->found[i - r->nshared]) + 65; }
static int ask_shared(const char *id, uint8_t *remove, const char **err)
{
    const uint32_t n = job.old.nshared + job.old.nfound;
    Shared *all = calloc(n + 1, sizeof *all);
    int go = 1;
    for (uint32_t i = 0; all && i < n; i++) {                    /* once, because it reads them */
        if (record_choice(&job.old, shared_name(&job.old, i)) >= 0 || !job_shared(&job, id, i, &all[i])) all[i].path = NULL;
        if (all[i].others.bad) *err = NO_MEMORY;
    }
    if (!all) *err = NO_MEMORY;
    if (!*err) go = ask_each(all, n, remove);
    for (uint32_t i = 0; all && i < n; i++) text_free(&all[i].others);
    free(all);
    return go;
}

/* What happened to the files in C:, LIBS: and so on, in whole sentences. remove: as for job_uninstall(). */
static void tell_shared(Text *t, const uint8_t *remove, int removed)
{
    Text names = {0};
    const uint32_t n = job.old.nshared + (removed ? job.old.nfound : 0);
    int count = 0;
    for (uint32_t i = 0; i < n; i++) {
        const char *name = shared_name(&job.old, i);
        if (record_choice(&job.old, name) >= 0) continue;
        if (remove[i] != removed || (!removed && look(name, NULL) != IS_FILE)) continue;
        if (++count <= 12) text_add(&names, "\n%s", name); else if (count == 13) text_add(&names, "\n...");
    }
    IDOS->SetIoErr(0);
    if (count) text_add(t, "\n\n%s%s", tr(removed ? (count == 1 ? "This file has been removed too:" : "These files have been removed too:")
        : count == 1 ? "This file has been kept, because other programs may use it:" : "These files have been kept, because other programs may use them:"), names.s);
    text_free(&names);
}

/* ---- the list with everything that the user decides about, if the package has choices, see record.h ---- */

static struct List tick_nodes;
static Object *ticks;
enum { NOT_ASKED = 0xffffffff };
static void tick_head(const char *t, const char *why)                             /* a line between the others */
{
    struct Node *n = IListBrowser->AllocListBrowserNode(2, LBNA_Flags, LBFLG_READONLY, LBNA_UserData, NOT_ASKED,
        LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_WordWrap, TRUE, LBNCA_SoftStyle, FSF_BOLD, LBNCA_Text, t,
        LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_WordWrap, TRUE, LBNCA_Text, why, TAG_DONE);
    if (n) IExec->AddTail(&tick_nodes, n);
}
/* number: of the choice, or behind them that of a shared file without one. */
static int tick_line(uint32_t number, int on, const char *name, const char *reason, int shared, const char *others, int before, int changed)
{
    Text t = {0};
    text_add(&t, "%s", reason);
#define MORE(...) do { if (t.len) text_add(&t, strchr(".!?", t.s[t.len - 1]) ? " " : ". "); text_add(&t, __VA_ARGS__); } while (0)
    if (shared && !*reason) MORE("%s", tr("Other programs may use it too."));
    if (others) MORE(tr("These programs, also installed with Alpaca, use it: %.500s"), others);
    if (before) MORE("%s", tr("It was already there before this program was installed."));
    if (changed) MORE("%s", tr("It has been changed since this program was installed, perhaps by another program."));
#undef MORE
    struct Node *n = t.bad ? NULL : IListBrowser->AllocListBrowserNode(2, LBNA_CheckBox, TRUE, LBNA_Checked, on, LBNA_UserData, number,
        LBNA_Column, 0, LBNCA_CopyText, TRUE, LBNCA_WordWrap, TRUE, LBNCA_VertJustify, LRJ_TOP, LBNCA_Text, name, LBNA_Column, 1, LBNCA_CopyText, TRUE, LBNCA_WordWrap, TRUE, LBNCA_VertJustify, LRJ_TOP, LBNCA_Text, t.s, TAG_DONE);
    text_free(&t);
    if (n) IExec->AddTail(&tick_nodes, n);
    return n != NULL;
}
/* Returns 0 to cancel. Nothing is asked if nothing is there. */
static int ask_ticks(const char *id, uint8_t *remove, uint8_t *picks, const char **err)
{
    const Record *r = &job.old;
    int n = 0, go = 1;
    SET_IN(ticks, LISTBROWSER_Labels, ~0);
    IListBrowser->FreeListBrowserList(&tick_nodes);
    IExec->NewList(&tick_nodes);
    for (int left = 0; left < 2; left++) {                       /* what Alpaca didn't install comes last */
        int head = 0;
        for (uint32_t i = 0; i < r->nchoices && !*err; i++) {
            Asked a;
            if (!job_question(r, i) || (r->choices[i].what == 'x') != left) continue;
            if (job_choice(&job, id, i, &a) && !a.name.bad && !a.others.bad) {
                if (left && !head++) tick_head(tr("Not made by the installer:"), tr("Perhaps the program or an older version made it."));
                if (!tick_line(i, a.what == 'r' && !a.before && !a.changed && !a.others.len, a.name.s, a.reason, record_shared(r, r->choices[i].key) >= 0, a.others.s, a.before, a.changed)) *err = NO_MEMORY;
                n++;
            }
            if (a.name.bad || a.others.bad) *err = NO_MEMORY;
            text_free(&a.name); text_free(&a.others);
        }
        for (uint32_t i = 0; !left && i < r->nshared + r->nfound && !*err; i++) {
            Shared s;
            if (record_choice(r, shared_name(r, i)) >= 0 || !job_shared(&job, id, i, &s)) continue;
            if (s.others.bad || !tick_line(r->nchoices + i, 0, s.path, "", 1, s.others.s, s.before, s.changed)) *err = NO_MEMORY;
            text_free(&s.others);
            n++;
        }
    }
    if (n && !*err) {
        IIntuition->SetAttrs(window, WA_BusyPointer, FALSE, TAG_DONE);
        show(SHOW_TICKS);                                        /* only then has it a width, for the breaks in the lines */
        SET_IN(ticks, LISTBROWSER_Labels, &tick_nodes, LISTBROWSER_Top, 0);
        ILayout->RefreshPageGadget((struct Gadget *)ticks, pages, win, NULL);
        buttons("_Uninstall", 0, 1, 1);
        SET(about, GA_Disabled, TRUE);
        SET(check, GA_Disabled, TRUE);
        SET(cancel, GA_Text, tr("_Cancel"));
        int what;
        do what = answer(); while (what != NEXT && what != CANCEL);
        go = what == NEXT;
        for (struct Node *k = IExec->GetHead(&tick_nodes); k && go; k = IExec->GetSucc(k)) {
            uint32 on = 0, i = 0;
            IListBrowser->GetListBrowserNodeAttrs(k, LBNA_Checked, &on, LBNA_UserData, &i, TAG_DONE);
            if (i == NOT_ASKED) continue;
            if (i < r->nchoices) picks[i] = on != 0; else remove[i - r->nchoices] = on != 0;
        }
        show(SHOW_PARTS);
        buttons("_Uninstall...", 0, 1, 1);
        SET(cancel, GA_Text, tr("C_lose"));
        IIntuition->SetAttrs(window, WA_BusyPointer, TRUE, TAG_DONE);
    }
    SET_IN(ticks, LISTBROWSER_Labels, ~0);
    IListBrowser->FreeListBrowserList(&tick_nodes);
    IExec->NewList(&tick_nodes);
    SET_IN(ticks, LISTBROWSER_Labels, &tick_nodes);
    return go;
}
/* The same for the last page. Before it is done, because afterwards nothing is there. */
static void tell_choices(Text *t, const char *id, const uint8_t *picks, int removed)
{
    Text names = {0};
    int count = 0;
    for (uint32_t i = 0; i < job.old.nchoices; i++) {
        const int q = job_question(&job.old, i), gone = q ? picks[i] : job.old.choices[i].what == 'r';
        Asked a;
        if (gone != removed) continue;
        if (job_choice(&job, id, i, &a) && ++count <= 12) text_add(&names, !removed && !q && *a.reason ? "\n%s: %s" : "\n%s", a.name.s, a.reason);
        else if (count == 13) text_add(&names, "\n...");
        text_free(&a.name); text_free(&a.others);
    }
    if (count) text_add(t, "\n\n%s%s", tr(removed ? "This has been removed too:" : "This has been kept:"), names.s);
    text_free(&names);
}

int window_uninstall(const char *id)
{
    struct ColumnInfo tick_columns[] = {{50, tr("Remove too"), CIF_WEIGHTED}, {50, tr("What to know about it"), CIF_WEIGHTED}, {-1, (STRPTR)~0, -1}};
    struct ColumnInfo columns[] = {{40, tr("Program"), CIF_WEIGHTED}, {15, tr("Version"), CIF_WEIGHTED}, {45, tr("Drawer"), CIF_WEIGHTED}, {-1, (STRPTR)~0, -1}};
    const char *err = NULL;
    int one = 0;
    screen = IIntuition->LockPubScreen(NULL);
    if (!screen || !view_fonts(screen)) { if (screen) IIntuition->UnlockPubScreen(NULL, screen); window_message("The window could not be opened."); return RETURN_FAIL; }
    IExec->NewList(&programs);
    IExec->NewList(&tick_nodes);
    Object *list = IIntuition->NewObject(IListBrowser->LISTBROWSER_GetClass(), NULL, GA_ID, PARTS, GA_RelVerify, TRUE, LISTBROWSER_ColumnInfo, columns,
        LISTBROWSER_ColumnTitles, TRUE, LISTBROWSER_Labels, &programs, LISTBROWSER_ShowSelected, TRUE, TAG_DONE);
    ticks = IIntuition->NewObject(IListBrowser->LISTBROWSER_GetClass(), NULL, GA_RelVerify, TRUE, LISTBROWSER_ColumnInfo, tick_columns,
        LISTBROWSER_ColumnTitles, TRUE, LISTBROWSER_Labels, &tick_nodes, LISTBROWSER_ShowSelected, FALSE, LISTBROWSER_WrapText, TRUE, LISTBROWSER_HorizSeparators, TRUE, TAG_DONE);
    Object *tick_page = !ticks ? NULL : IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT,
        LAYOUT_AddChild, IIntuition->NewObject(IButton->BUTTON_GetClass(), NULL, GA_ReadOnly, TRUE, GA_Text, tr("Tick what should be removed too. The rest stays."), BUTTON_BevelStyle, BVS_NONE, BUTTON_Transparent, TRUE, BUTTON_Justification, BCJ_LEFT, TAG_DONE), CHILD_WeightedHeight, 0,
        LAYOUT_AddChild, ticks, TAG_DONE);
    Object *all = IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_VERT, LAYOUT_SpaceOuter, TRUE,
        LAYOUT_AddChild, pages = IIntuition->NewObject(ILayout->PAGE_GetClass(), NULL, PAGE_Add, make_text_page(), PAGE_Add, list, PAGE_Add, tick_page, PAGE_Current, SHOW_PARTS, TAG_DONE),
        LAYOUT_AddChild, IIntuition->NewObject(ILayout->LAYOUT_GetClass(), NULL, LAYOUT_Orientation, LAYOUT_ORIENT_HORIZ, LAYOUT_EvenSize, TRUE,
            LAYOUT_AddChild, next = button(NEXT, "_Uninstall..."), LAYOUT_AddChild, check = button(CHECK_IT, "_Check"),
            LAYOUT_AddChild, about = button(ABOUT, "Licence_s..."), LAYOUT_AddChild, cancel = button(CANCEL, "C_lose"), TAG_DONE), CHILD_WeightedHeight, 0, TAG_DONE);
    window = !list || !ticks || !tick_page || !all ? NULL : IIntuition->NewObject(IWindow->WINDOW_GetClass(), NULL, WA_PubScreen, screen, WA_Title, tr("Installed with Alpaca"), WA_ScreenTitle, "Alpaca " VERSION,
        WA_CloseGadget, TRUE, WA_DragBar, TRUE, WA_DepthGadget, TRUE, WA_SizeGadget, TRUE, WA_Activate, TRUE, WA_Width, 568, WA_Height, 373,
        WA_IDCMP, IDCMP_CLOSEWINDOW | IDCMP_GADGETUP | IDCMP_MOUSEBUTTONS | IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE | IDCMP_NEWSIZE | IDCMP_RAWKEY,
        WINDOW_IDCMPHook, &idcmp_hook, WINDOW_IDCMPHookBits, IDCMP_IDCMPUPDATE | IDCMP_EXTENDEDMOUSE,
        WINDOW_Position, WPOS_CENTERSCREEN, WINDOW_Layout, all, TAG_DONE);
    if (!window || !(win = (struct Window *)IIntuition->IDoMethod(window, WM_OPEN, NULL))) {
        window_message("The window could not be opened.");
        if (window) IIntuition->DisposeObject(window);
        window = NULL;
        view_fonts_close();
        IIntuition->UnlockPubScreen(NULL, screen);
        return RETURN_FAIL;
    }
    shown_page = SHOW_PARTS;
    buttons("_Uninstall...", 0, 1, 1);
    say = note;
    if (!lock_home()) err = fail("Another installation is running, or this drawer can't be used", HOME);
    if (!err) err = recover();
    if (err) window_message(err);
    else for (;;) {
        list_programs(list);
        struct Node *n = NULL;
        if (id) {                                                /* from its icon: only this one */
            for (n = IExec->GetHead(&programs); n && strcmp(n->ln_Name, id); n = IExec->GetSucc(n)) ;
            id = NULL;
            if (!n) { window_message("This program is not installed any more."); continue; }
            one = 1;
        } else {
            int what = one ? CANCEL : answer();
            if (what == CANCEL) break;
            if (what == ABOUT) { show_licences(NULL); continue; }
            IIntuition->GetAttr(LISTBROWSER_SelectedNode, list, (uint32 *)&n);
            if (n && what == CHECK_IT) {
                Text result = {0};
                notes_clear();
                IIntuition->SetAttrs(window, WA_BusyPointer, TRUE, TAG_DONE);
                const char *bad = verify(n->ln_Name);
                IIntuition->SetAttrs(window, WA_BusyPointer, FALSE, TAG_DONE);
                if (bad) view_add(&result, 'p', tr(bad));
                if (notes.s) text_add(&result, "%s", notes.s);
                show_over(&result);
                text_free(&result);
                continue;
            }
        }
        if (!n) continue;
        static char t[PATHLEN + 4000];
        char *of = strdup(n->ln_Name);
        if (!of) { window_message(NO_MEMORY); continue; }
        notes_clear();
        Text shared = {0}, name = {0};
        IIntuition->SetAttrs(window, WA_BusyPointer, TRUE, TAG_DONE);
        err = job_uninstall(&job, of, KEEP_SETTINGS, NULL, NULL, NULL);
        if (!err) {
            snprintf(t, sizeof t, tr(job.removed == 1 ? "Uninstall %s %s?\n%lu file will be removed from\n%.1000s" : "Uninstall %s %s?\n%lu files will be removed from\n%.1000s"), job.old.name, job.old.version, (unsigned long)job.removed, job.drawer);
            if (job.whole) {
                size_t k = snprintf(t, sizeof t, tr("Uninstall %s %s?\nIts drawer will be deleted with everything in it:\n%.1000s"), job.old.name, job.old.version, job.drawer);
                if (job.nextra) {
                    int lines = 0;
                    k += snprintf(t + k, sizeof t - k, tr("\n\nThe installer didn't make these files, or they have been changed (files: %lu):"), (unsigned long)job.nextra);
                    for (const char *s = job.extra.s; *s && k < sizeof t; s += strcspn(s, "\n") + 1) {
                        if (++lines > 8) { k += snprintf(t + k, sizeof t - k, "\n..."); break; }
                        k += snprintf(t + k, sizeof t - k, "\n%.*s", (int)strcspn(s, "\n"), s);
                    }
                }
                if (k < sizeof t) snprintf(t + k, sizeof t - k, "%s", tr("\n\nIf you want to keep any of it, copy it to another place before you go on. Or leave the drawer: then only what is outside it is removed, and you delete the drawer yourself."));
            }
            static char to[PATHLEN];
            int settings = KEEP_SETTINGS;
            uint8_t *remove = calloc(job.old.nshared + job.old.nfound + 1, 1), *picks = calloc(job.old.nchoices + 1, 1);
            int go = job.nsettings ? ask_settings(t, sizeof t, &settings, to) : ask(t, job.whole ? "Delete the drawer|Leave the drawer|Cancel" : "Uninstall|Cancel");
            if (go == 2) settings = KEEP_SETTINGS | KEEP_DRAWER;
            if (go && remove && picks) go = job.old.nchoices ? ask_ticks(of, remove, picks, &err) : ask_shared(of, remove, &err);
            if (go && !err) {
                job_free(&job);
                notes_clear();
                err = remove && picks ? job_uninstall(&job, of, settings, to, remove, picks) : NO_MEMORY;
            }
            if (go && !err) { text_add(&name, "%s %s", job.old.name, job.old.version); tell_choices(&shared, of, picks, 1); tell_shared(&shared, remove, 1); tell_choices(&shared, of, picks, 0); tell_shared(&shared, remove, 0); }
            free(remove);
            if (!go || err) { text_free(&shared); text_free(&name); }
            if (!go) { IIntuition->SetAttrs(window, WA_BusyPointer, FALSE, TAG_DONE); job_free(&job); free(of); free(picks); continue; }
            if (!err && !nothing_runs()) { text_free(&shared); text_free(&name); IIntuition->SetAttrs(window, WA_BusyPointer, FALSE, TAG_DONE); job_free(&job); free(of); free(picks); continue; }
            if (!err) err = job_run(&job);
            job.picks = NULL;
            free(picks);
        }
        free(of);
        IIntuition->SetAttrs(window, WA_BusyPointer, FALSE, TAG_DONE);
        size_t k = err ? snprintf(t, sizeof t, "%s", tr(err)) : snprintf(t, sizeof t, tr("%.300s has been uninstalled."), name.s ? name.s : "");
        if (!err && shared.s && k < sizeof t) k += snprintf(t + k, sizeof t - k, "%.3000s", shared.s);
        text_free(&shared); text_free(&name);
        if (last_notes.s && *last_notes.s && k < sizeof t) k += snprintf(t + k, sizeof t - k, "\n");
        for (const char *c = last_notes.s ? last_notes.s : ""; *c && k + 2 < sizeof t;) {   /* without the letters for the kind of line */
            size_t len = strcspn(c + 1, "\n");
            k += snprintf(t + k, sizeof t - k, "\n%.*s", (int)len, c + 1);
            if (k >= sizeof t) break;
            c += len + 1;
            if (*c) c++;
        }
        int kind = err ? 0 : job.restart;
        if (job.has_parts) one = 0;                              /* so the list stays, with the others in it */
        if (kind && k < sizeof t) snprintf(t + k, sizeof t - k, "\n\n%s", restart_text(&job));
        job_free(&job);
        if (!kind) window_message(t);
        else if (ask(t, "Restart now|Later")) { restart_wanted = kind; break; }
    }
    say = tell_nobody;
    unlock_home();
    IIntuition->DisposeObject(window);
    window = NULL; win = NULL;
    free_programs();
    IListBrowser->FreeListBrowserList(&tick_nodes);
    view_fonts_close();
    IIntuition->UnlockPubScreen(NULL, screen);
    screen = NULL;
    notes_clear();
    return err ? RETURN_FAIL : RETURN_OK;
}
