#ifndef ALPACA_ASK_H
#define ALPACA_ASK_H
struct Window;
/* A question like intuition.library's EasyRequest(), but its buttons go into more rows if one would be wider than the screen,
   and a long text can be scrolled. buttons has '|' between them. Returns the same numbers: 1, 2 and so on, and 0 for the last
   button. -1: the window could not be opened. over may be NULL. */
int ask_in_window(struct Window *over, const char *text, const char *buttons);
#endif
