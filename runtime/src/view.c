#include "view.h"
#include <proto/diskfont.h>
#include <proto/graphics.h>
#include <proto/intuition.h>
#include <graphics/blitattr.h>
#include <graphics/rpattr.h>
#include <graphics/view.h>
#include <intuition/screens.h>
#include <stdlib.h>
#include <string.h>

enum { BOLD = 1, ITALIC, LINK, LINK_TEXT, LINK_END, MARGIN = 14 };
static struct TextFont *fonts[3];

/* A screen with 256 colours or fewer ignores RPTAG_APenColor, and needs a pen for each colour. */
static const uint32 colours[] = {PAPER, INK, ACCENT, FAINT, LINKED};
enum { COLOURS = sizeof colours / sizeof *colours };
static LONG pens[COLOURS];
static struct ColorMap *map;
enum { STEPS = 5, CUBE = STEPS * STEPS * STEPS };            /* the colours a picture is made of there */
static LONG cube[CUBE];
static int cube_ready;

void set_colour(struct RastPort *rp, uint32 colour)
{
    for (int i = 0; map && i < COLOURS; i++) if (colours[i] == colour && pens[i] >= 0) IGraphics->SetAPen(rp, (ULONG)pens[i]);
    if (!map) IGraphics->SetRPAttrs(rp, RPTAG_APenColor, colour, TAG_DONE);
}

int view_fonts(struct Screen *s)
{
    static const int percent[3] = {100, 125, 170};
    struct DrawInfo *d = IIntuition->GetScreenDrawInfo(s);
    if (!d) return 0;
    if (IGraphics->GetBitMapAttr(s->RastPort.BitMap, BMA_DEPTH) <= 8) {
        map = s->ViewPort.ColorMap;
        for (int i = 0; i < COLOURS; i++) {
            uint32 c = colours[i];
            pens[i] = IGraphics->ObtainBestPen(map, (c >> 16 & 255) * 0x01010101, (c >> 8 & 255) * 0x01010101, (c & 255) * 0x01010101,
                                               OBP_Precision, PRECISION_GUI, TAG_DONE);
        }
    }
    for (int i = 0; i < 3; i++) {
        struct TextAttr a = {(STRPTR)d->dri_Font->tf_Message.mn_Node.ln_Name, (UWORD)(d->dri_Font->tf_YSize * percent[i] / 100), 0, 0};
        fonts[i] = IDiskfont->OpenDiskFont(&a);
        if (!fonts[i]) { a.ta_YSize = d->dri_Font->tf_YSize; fonts[i] = IDiskfont->OpenDiskFont(&a); }
        if (!fonts[i]) { a.ta_Name = (STRPTR)"topaz.font"; a.ta_YSize = 8; fonts[i] = IGraphics->OpenFont(&a); }
    }
    IIntuition->FreeScreenDrawInfo(s, d);
    return fonts[0] && fonts[1] && fonts[2];
}
void view_fonts_close(void)
{
    for (int i = 0; map && i < COLOURS; i++) if (pens[i] >= 0) IGraphics->ReleasePen(map, (ULONG)pens[i]);
    for (int i = 0; map && cube_ready && i < CUBE; i++) if (cube[i] >= 0) IGraphics->ReleasePen(map, (ULONG)cube[i]);
    cube_ready = 0;
    map = NULL;
    for (int i = 0; i < 3; i++) { if (fonts[i]) IGraphics->CloseFont(fonts[i]); fonts[i] = NULL; }
}
struct TextFont *view_font(int which) { return fonts[which]; }

/* Such a screen can't show a 32-bit picture either. Each pixel gets one of the pens next to its colour, in a pattern. */
static int level(int c, int alpha, int threshold)
{
    int v = (c * alpha + 255 * (255 - alpha)) / 255 * (STEPS - 1);
    return v / 255 + (v % 255 > threshold);
}
static void picture_in_pens(struct RastPort *rp, const Picture *p, int x, int y, int width)
{
    static const uint8_t pattern[4][4] = {{0, 8, 2, 10}, {12, 4, 14, 6}, {3, 11, 1, 9}, {15, 7, 13, 5}};
    uint8_t *out = malloc((size_t)p->w * (size_t)p->h), *to = out;
    if (!out) return;
    for (int i = 0; !cube_ready && i < CUBE; i++)
        cube[i] = IGraphics->ObtainBestPen(map, (ULONG)(i / (STEPS * STEPS)) * (0xFFFFFFFF / (STEPS - 1)), (ULONG)(i / STEPS % STEPS) * (0xFFFFFFFF / (STEPS - 1)),
                                           (ULONG)(i % STEPS) * (0xFFFFFFFF / (STEPS - 1)), OBP_Precision, PRECISION_IMAGE, TAG_DONE);
    cube_ready = 1;
    const uint8_t *c = p->argb;
    for (int j = 0; j < p->h; j++) for (int i = 0; i < p->w; i++, c += 4) {
        int t = pattern[j & 3][i & 3] * 16 + 8;
        LONG pen = cube[(level(c[1], c[0], t) * STEPS + level(c[2], c[0], t)) * STEPS + level(c[3], c[0], t)];
        *to++ = (uint8_t)(pen >= 0 ? pen : pens[0]);
    }
    IGraphics->BltBitMapTags(BLITA_Source, out, BLITA_SrcType, BLITT_CHUNKY, BLITA_SrcBytesPerRow, p->w, BLITA_Dest, rp, BLITA_DestType, BLITT_RASTPORT,
        BLITA_DestX, x, BLITA_DestY, y, BLITA_Width, p->w < width ? p->w : width, BLITA_Height, p->h, TAG_DONE);
    free(out);
}

void view_picture(struct RastPort *rp, const Picture *p, int x, int y, int width)
{
    if (map) { picture_in_pens(rp, p, x, y, width); return; }
    IGraphics->BltBitMapTags(BLITA_Source, p->argb, BLITA_SrcType, BLITT_ARGB32, BLITA_SrcBytesPerRow, p->w * 4,
        BLITA_Dest, rp, BLITA_DestType, BLITT_RASTPORT, BLITA_DestX, x, BLITA_DestY, y,
        BLITA_Width, p->w < width ? p->w : width, BLITA_Height, p->h, BLITA_UseSrcAlpha, TRUE, TAG_DONE);
}

typedef struct { int bold, italic; const char *url; } Style;

static void set_style(struct RastPort *rp, const Style *s, uint32 colour)
{
    IGraphics->SetSoftStyle(rp, (s->bold ? FSF_BOLD : 0) | (s->italic ? FSF_ITALIC : 0) | (s->url ? FSF_UNDERLINED : 0),
                            FSF_BOLD | FSF_ITALIC | FSF_UNDERLINED);
    set_colour(rp, s->url ? LINKED : colour);
}

/* Skips one control byte and does what it says. */
static const char *control(const char *t, Style *s)
{
    switch (*t) {
    case BOLD: s->bold = !s->bold; return t + 1;
    case ITALIC: s->italic = !s->italic; return t + 1;
    case LINK: s->url = ++t; while ((unsigned char)*t >= 32) t++; return *t == LINK_TEXT ? t + 1 : t;
    case LINK_END: s->url = NULL; return t + 1;
    default: return t + 1;
    }
}
static int plain_run(const char *t) { int n = 0; while ((unsigned char)t[n] > 32) n++; return n; }

/* The width of the word at t, which may change its style on the way. */
static int word_width(struct RastPort *rp, const char *t, Style s)
{
    int w = 0;
    while (*t && *t != '\n' && *t != ' ') {
        if ((unsigned char)*t < 32) { t = control(t, &s); continue; }
        int n = plain_run(t);
        set_style(rp, &s, INK);
        w += IGraphics->TextLength(rp, t, n);
        t += n;
    }
    return w;
}

static void link_area(View *v, const char *url, int x, int y, int w, int h)
{
    if (!url || v->nlinks == VIEW_LINKS) return;
    v->links[v->nlinks].x = x; v->links[v->nlinks].y = y; v->links[v->nlinks].w = w; v->links[v->nlinks].h = h;
    v->links[v->nlinks++].url = url;
}

/* A RastPort has its position in 16 bits, and a page can be higher than that. So only what can be seen is drawn. */
static int bottom;
static int seen(int y, int height) { return y + height > 0 && y < bottom; }

/* A line of only "====" or "----" between two parts of a text. It ends at the edge, and isn't wrapped. */
static int is_ruler(const char *t)
{
    int n = 0;
    while (t[n] == *t) n++;
    return n > 9 && strchr("=-_*#~", *t) && (!t[n] || t[n] == '\n');
}

/* One line of the source, wrapped. Returns the y below it. */
static int paragraph(View *v, struct RastPort *rp, const char *t, struct TextFont *f, uint32 colour, int left, int right, int y)
{
    Style s = {0};
    int x = left, height = f->tf_YSize + 3, space;
    IGraphics->SetFont(rp, f);
    IGraphics->SetDrMd(rp, JAM1);
    set_style(rp, &s, colour);
    space = IGraphics->TextLength(rp, " ", 1);
    const int ruler = is_ruler(t);
    int word = 1;                                                /* at the start of a word */
    while (*t && *t != '\n') {
        if (*t == ' ') {
            if (s.url && seen(y, height)) { set_style(rp, &s, colour); IGraphics->Move(rp, x, y + f->tf_Baseline); IGraphics->Text(rp, " ", 1); link_area(v, s.url, x, y, space, height); }
            x += space; t++; word = 1;
            continue;
        }
        if (word) {
            if (x > left && x + word_width(rp, t, s) > right) { x = left; y += height; }
            word = 0;
        }
        if ((unsigned char)*t < 32) { t = control(t, &s); continue; }
        int n = plain_run(t);
        set_style(rp, &s, colour);
        while (n) {                                              /* a word longer than a line is divided */
            int k = n, w;
            while ((w = IGraphics->TextLength(rp, t, k)) > right - x && k > 1) k--;
            if (k < n && x > left && k <= 1) { x = left; y += height; continue; }
            if (seen(y, height)) {
                IGraphics->Move(rp, x, y + f->tf_Baseline);
                IGraphics->Text(rp, t, k);
                link_area(v, s.url, x, y, w, height);
            }
            x += w; t += k; n -= k;
            if (ruler) return y + height;
            if (n) { x = left; y += height; }
        }
    }
    return y + height;
}

void view_draw(View *v, struct RastPort *rp, int width, int shown)
{
    int y = MARGIN - v->top, right = width - MARGIN;
    uint32_t sum = 2166136261u, lines = 1, at = 0;               /* FNV-1a, to see whether the text is another one */
    v->nlinks = 0;
    bottom = shown;
    for (const char *t = v->text ? v->text : ""; *t; t++) { sum = (sum ^ (unsigned char)*t) * 16777619u; lines += *t == '\n'; }
    const int known = v->heights && v->sum == sum && v->nheights == lines && v->for_width == width;
    if (!known) {
        free(v->heights);
        v->heights = malloc(lines * sizeof *v->heights);         /* without memory it is only slower */
        v->sum = sum; v->nheights = lines; v->for_width = width;
    }
    for (const char *t = v->text ? v->text : ""; *t; at++) {
        const int from = y;
        if (known && !seen(y, v->heights[at])) { y += v->heights[at]; t += strcspn(t, "\n"); t += *t != 0; continue; }
        struct TextFont *f = fonts[0];
        const char *next = t + strcspn(t, "\n");
        if (*next) next++;
        switch (*t) {
        case 'h': y = paragraph(v, rp, t + 1, fonts[2], ACCENT, MARGIN, right, y) + 8; break;
        case 'H': y = paragraph(v, rp, t + 1, fonts[1], ACCENT, MARGIN, right, y + 4) + 4; break;
        case 'l': {
            int m = y + f->tf_YSize / 2;
            set_colour(rp, ACCENT);
            if (seen(y, f->tf_YSize)) IGraphics->RectFill(rp, MARGIN + 6, m - 1, MARGIN + 9, m + 2);
            y = paragraph(v, rp, t + 1, f, INK, MARGIN + 20, right, y) + (*next == 'l' ? 3 : f->tf_YSize / 2);
            break;
        }
        case 'n': {                                              /* "n1. Text" */
            const char *text = strchr(t, ' ');
            int w = f->tf_YSize * 2;                             /* room for two digits */
            char n[8];
            if (!text || text - t > (int)sizeof n) break;
            strlcpy(n, t + 1, (size_t)(text - t));
            paragraph(v, rp, n, f, ACCENT, MARGIN + 4, MARGIN + 4 + w, y);
            y = paragraph(v, rp, text + 1, f, INK, MARGIN + 4 + w, right, y) + (*next == 'n' ? 3 : f->tf_YSize / 2);
            break;
        }
        case 'v': y = paragraph(v, rp, t + 1, f, INK, MARGIN, right, y); break;
        case 'b': y += f->tf_YSize * 2 / 3; break;
        case 'i': {
            const Picture *p = v->picture ? v->picture((uint32_t)strtoul(t + 1, NULL, 10)) : NULL;
            if (p) { if (seen(y, p->h)) view_picture(rp, p, MARGIN, y, right - MARGIN); y += p->h + 8; }
            break;
        }
        default: y = paragraph(v, rp, t + 1, f, INK, MARGIN, right, y) + f->tf_YSize / 2; break;
        }
        if (v->heights) v->heights[at] = y - from;
        t = next;
    }
    v->height = y + v->top + MARGIN;
}

int view_link(const View *v, int x, int y, char *url, size_t size)
{
    for (int i = 0; i < v->nlinks; i++) {
        if (x < v->links[i].x || x >= v->links[i].x + v->links[i].w || y < v->links[i].y || y >= v->links[i].y + v->links[i].h) continue;
        size_t n = 0;
        while ((unsigned char)v->links[i].url[n] >= 32) n++;
        if (n >= size) return 0;
        memcpy(url, v->links[i].url, n);
        url[n] = 0;
        return 1;
    }
    return 0;
}

void view_add(Text *t, char kind, const char *lines)
{
    while (*lines) {
        size_t n = strcspn(lines, "\n");
        text_add(t, "%c", kind);
        for (size_t i = 0; i < n; i++) if ((unsigned char)lines[i] >= 32) text_add(t, "%c", lines[i]);
        text_add(t, "\n");
        lines += n + (lines[n] != 0);
    }
}
