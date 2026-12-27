/* Texts are UTF-8 in the package and in this program. They are converted to the character set of this Amiga when loaded. */
#ifndef ALPACA_LANGUAGE_H
#define ALPACA_LANGUAGE_H
#include "package.h"
#define tr(s) translate(s)                      /* util.h: the text in the user's language, or the same text */
void to_local(char *s);                         /* in place. A sign this Amiga can't show becomes a similar one, or ? */
/* Takes the user's language, or the one named, and translates the package's own texts. Alpaca.catalog comes before the
   words that are built in, see DESIGN.md. */
void choose_language(Package *p, const char *name);
/* The same without a package: for the copy in SYS:Alpaca, and when the package can't be read. */
void choose_own_language(const char *name);
void close_language(void);                      /* at the end */
#endif
