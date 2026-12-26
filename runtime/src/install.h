#ifndef ALPACA_INSTALL_H
#define ALPACA_INSTALL_H
#include "package.h"
typedef struct { const char *to; int dry, older, quiet; } Options;
const char *install(Package *p, const Options *o);
const char *uninstall(const char *id, const Options *o);
#endif
