/* Files that a package needs but doesn't contain: downloaded, if the user wants that, and installed with the program. */
#ifndef ALPACA_DOWNLOAD_H
#define ALPACA_DOWNLOAD_H
#include "package.h"
#include "util.h"
/* For each missing file that can be downloaded a list item with its size and server. How many there are. t may be NULL. */
int download_offer(const Package *p, Text *t);
/* Downloads and unpacks them to a place of Alpaca's own. Nothing else is changed. NULL if all of them are there. */
const char *download_all(Package *p);
/* Was this file, by its name in [[requires]], downloaded? Then it isn't missing any more. */
int downloaded(const Package *p, const char *name);
/* Adds them to what the installation does. */
const char *download_plan(Package *p);
int is_download(const char *path);                         /* a file that download_plan() copies from */
void download_end(void);                                   /* forgets them. unlock_home() deletes the files */
#endif
