/* The answers to the developer's questions. */
#ifndef ALPACA_FORM_H
#define ALPACA_FORM_H
#include "package.h"
#include "record.h"
void form_start(Package *p, const Record *old);       /* the answers of last time, or the defaults */
void form_end(void);
Field *form_field(const char *id);
const char *form_value(const char *id);               /* NULL if there is no such field */
const char *form_set(Field *f, const char *value);    /* a message if the answer can't be used */
const char *form_set_all(const char *list);           /* "id=value;id=value" */
const char *form_missing(void);                       /* a message if a required answer is empty */
const char *form_missing_in(const Page *g);
void form_record(Text *t);
#endif
