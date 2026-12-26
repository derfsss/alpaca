/* The developer's Lua script. It never changes anything itself: it adds to the plan. docs/SCRIPTS.md describes it. */
#ifndef ALPACA_SCRIPT_H
#define ALPACA_SCRIPT_H
#include "package.h"
#include "record.h"
const char *script_open(Package *p, uint8_t *selected, const Record *old);
const char *script_call(const char *function, const char *drawer);      /* does nothing if the script doesn't have it */
void script_close(void);
#endif
