#ifndef ALPACA_UNPACK_H
#define ALPACA_UNPACK_H
#include "package.h"
/* Unpacks every file into the drawer. Never replaces an existing file. 0 if all is well. */
const char *unpack(Package *p, const char *drawer, int quiet);
#endif
