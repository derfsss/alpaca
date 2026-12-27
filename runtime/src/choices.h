/* Where things go, as the user chooses: the drawers of components that have one of their own, and the files that are replaced. */
#ifndef ALPACA_CHOICES_H
#define ALPACA_CHOICES_H
#include "package.h"
#include "record.h"
void choices_start(Package *p, const Record *old);              /* the suggestions, or what was chosen last time */
const char *choices_drawers(Package *p, const char *list);     /* "id=drawer;id=drawer" from the Shell */
const char *choices_backups(Package *p, const char *what);     /* BESIDE, NONE or a drawer */
void choices_record(const Package *p, const uint8_t *selected, Text *t);
/* Gives the files of components with an own drawer their full names. The names have to be given back afterwards. */
const char *choices_place(Package *p, const uint8_t *selected, const char *drawer);
void choices_unplace(Package *p);
#endif
