/* A text file for the author when an installation went wrong. It never contains the user's answers. */
#ifndef ALPACA_REPORT_H
#define ALPACA_REPORT_H
#include "install.h"
/* Where it is, or NULL if it could not be written. */
const char *report_write(const Package *p, const Job *job, const char *err);
#endif
