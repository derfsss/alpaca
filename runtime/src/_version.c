/* Workbench's Information window and the Version command show the first "$VER:" in a file. For an installer that has to be
   the version of its package, so alpaca build writes it here. The Makefile links this file first. The shared copy belongs to
   no package, and has the text below again. */
#include "package.h"
const char package_version[VERSION_ROOM] = NO_VERSION;
