/* RESULT <file> in the Shell: what happened, for a program that started the installer. The user never needs it. */
#ifndef ALPACA_RESULT_H
#define ALPACA_RESULT_H
#include "install.h"
/* What the user would have to add. In the order in which the file names them. */
enum { NEED_AGREE = 1, NEED_LATER = 2, NEED_RUNNING = 4, NEED_OLDER = 8, NEED_SET = 16, NEED_TO = 32 };
void result_need(int what);
int result_wanted(void);
/* Makes the file, still empty, before anything is changed. An empty file later means that the installer didn't get to its end. */
const char *result_start(const char *path, int dry_run);
void result_plan(const Job *o, const Record *was);       /* after the plan was made, or couldn't be made. was: what is installed, if the plan doesn't know it */
void result_run(const Job *o);                   /* after job_run(), and after restart_look() */
void result_write(const Package *p, const char *id, const char *err);    /* id: of what is uninstalled, or NULL */
#endif
