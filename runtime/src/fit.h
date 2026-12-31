/* Which files, components and requirements of a package are for this Amiga? */
#ifndef ALPACA_FIT_H
#define ALPACA_FIT_H
#include "package.h"
/* Leaves out what is for others. Before anything is chosen, and not for LIST and EXTRACT, which have everything. */
const char *package_fit(Package *p);
/* 's': a program or library with the SPE instructions of the A1222. 'f': with the usual ones for numbers with a fraction. 0: neither, or unknown. */
int file_code(const char *path);
#endif
