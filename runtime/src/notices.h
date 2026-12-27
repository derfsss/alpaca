#ifndef ALPACA_NOTICES_H
#define ALPACA_NOTICES_H
#include "package.h"
#include "util.h"
extern const char alpaca_notices[];                            /* notices.c */
/* First the licences of the package, then those of Alpaca itself, as a page text. p may be NULL. */
void licences_text(Text *t, Package *p);
void licences_print(Package *p);
void page_print(const Text *t);
#endif
