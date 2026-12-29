/* Draws page text: headings, paragraphs, lists, bold, italic, links and pictures. The form is in docs/FORMAT.md. */
#ifndef ALPACA_VIEW_H
#define ALPACA_VIEW_H
#include "util.h"
#include <graphics/rastport.h>
#include <intuition/screens.h>
enum { VIEW_LINKS = 64, VIEW_PICTURES = 32 };
typedef struct { const uint8_t *argb; int w, h; } Picture;
typedef struct {
    const char *text;                                      /* lines, each with its kind as the first letter */
    int top, height;                                       /* the first pixel line shown; all of it */
    struct { int x, y, w, h; const char *url; } links[VIEW_LINKS];
    int nlinks;                                            /* only those that can be seen */
    int *heights;                                          /* of each line, for this text and width: measuring a long one takes a while */
    uint32_t nheights, sum;
    int for_width;
    const Picture *(*picture)(uint32_t n);
} View;
int view_fonts(struct Screen *s);                          /* the user's own font, and larger ones for headings */
void view_fonts_close(void);                               /* while the screen is still there */
struct TextFont *view_font(int which);                     /* 0 text, 1 heading, 2 large heading */
void view_draw(View *v, struct RastPort *rp, int width, int shown);   /* also works out height and links */
int view_link(const View *v, int x, int y, char *url, size_t size);
void view_picture(struct RastPort *rp, const Picture *p, int x, int y, int width);
/* Adds text to a page, line by line, each of this kind. */
void view_add(Text *t, char kind, const char *lines);
#define PAPER 0xFFFFFFFF
#define INK 0xFF202020
#define ACCENT 0xFF2A5A9A
#define FAINT 0xFF8A8A8A
#define LINKED 0xFF1A4FC0
void set_colour(struct RastPort *rp, uint32 colour);         /* one of these */
#endif
