/* Does the Amiga have to be restarted before what was installed works? And the restart itself. */
#ifndef ALPACA_RESTART_H
#define ALPACA_RESTART_H
#include "install.h"
int restart_kind(const char *word);              /* RESTART_WARM for "warm", RESTART_COLD for "cold", or 0 */
/* What the plan alone says: the settings, the script, and files that AmigaOS loads when it starts. Sets o->restart. */
void restart_plan(Job *o);
/* After job_run(): is an old version of a replaced library still in memory? It can't fail. */
void restart_look(Job *o);
const char *restart_text(const Job *o);          /* for the user, or NULL */
extern int restart_wanted;                       /* main() does it when everything is closed */
int restart_here(int kind);                      /* the same, or RESTART_COLD on a machine that a warm one is not enough for */
void restart_now(int kind);                      /* returns only if it didn't work */
#endif
