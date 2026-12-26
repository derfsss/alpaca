#ifndef ALPACA_WINDOW_H
#define ALPACA_WINDOW_H
#include "package.h"
/* The installer with a window. Returns the exit code. */
int window_install(Package *p, const char *to);
/* Lists what Alpaca installed, to uninstall it. */
int window_uninstall(const char *id);                /* id NULL: the user chooses one */
void window_message(const char *text);
#endif
