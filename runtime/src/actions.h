/* Changes outside the drawer: text blocks in S:User-Startup, assigns, variables, and checks of what a package needs. */
#ifndef ALPACA_ACTIONS_H
#define ALPACA_ACTIONS_H
#include "package.h"
#include "util.h"
/* Fills in {drawer} and the form fields. Adds the result to t. */
typedef struct { const char *drawer; const char *(*value)(const char *id); } Fill;
void fill_in(Text *t, const Action *a, const Fill *f);     /* a script has filled in its own texts already */
/* The text of a file with a block for this program: replaced, added at the end, or taken out if lines is NULL. */
void block_edit(Text *out, const char *old, const char *name, const char *lines);
/* The same for a place in the middle: before or after the line that begins with anchor. 0: there is no such line, or more than
   one, or it is between If and EndIf or in the block of another program. The block has to be taken out of old before. */
int block_place(Text *out, const char *old, const char *name, const char *anchor, int after, const char *lines);
/* Only the lines that keep says stay in the blocks of this name, wherever they are. */
void block_filter(Text *out, const char *old, const char *name, int (*keep)(const char *line, const void *of), const void *of);
/* What a script did to the text of others, as lines for the record: "added path<tab>line" and "also line" for new lines that belong
   together, and "edited path" if it changed or removed lines too. Those can't be taken back. */
void lines_added(Text *record, const char *path, const char *old, const char *now);
/* The text without these whole lines, if they are there exactly once. Returns how often they are there. */
int lines_cut(Text *out, const char *text, const char *lines);
void block_lines(Text *out, const char *old, const char *name);      /* the lines in that block, without the marks */
char *read_bytes(const char *path, size_t *n);            /* any file, with a zero after it, or NULL */
char *read_text(const char *path, int *problem);           /* NULL with problem 0: there is no such file */
/* What the package needs and this Amiga doesn't have, or NULL. */
const char *check_requirements(const Package *p);
/* Adds a list item for everything that is missing but can be installed later. How many there are.
   With only_names, the items have no version and no note. */
int missing_files(const Package *p, Text *t, int only_names);
int missing_needed(const Package *p);                      /* is one of them missing that the program can't do without? */
int file_version(const char *path, char out[16]);          /* 1 if it has one */
void assign_now(const char *name, const char *path);       /* path NULL removes it */
void release_assigns(const char *drawer);                 /* removes the assigns to exactly this drawer */
void assign_path(const char *name, char *out, int size);   /* where it points now, or "" */
#endif
