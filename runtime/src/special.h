/* Files that go to drawers of AmigaOS itself. The user has to agree to these. */
#ifndef ALPACA_SPECIAL_H
#define ALPACA_SPECIAL_H
#include "install.h"
/* Calls agree for each special drawer that this installation writes to: the drawer, why it is special, and a line for each file, but not for more
   than most files, unless that is 0.
   Stops when that returns 0. Returns 1 if all were agreed to, 0 if not, and -1 if there isn't enough memory. */
int special_ask(const Job *o, uint32_t most, int (*agree)(const char *drawer, const char *why, const char *files));
#endif
