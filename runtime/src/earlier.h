/* An installation of the program that has no record: one that was made without Alpaca. And one that has a record, but whose
   drawer was moved or renamed. */
#ifndef ALPACA_EARLIER_H
#define ALPACA_EARLIER_H
#include "package.h"
#include "record.h"
#include "util.h"
typedef struct { char drawer[PATHLEN], version[16]; } Found;
enum { MOST_FOUND = 3 };
/* Is it in this drawer? All the files that [earlier] names have to be there. version is that of the program, or "". */
int earlier_in(const Package *p, const char *drawer, char version[16]);
/* Looks for it. APPDIR: knows where a program of this name was started last, so that comes first. It's a guess: two programs
   can have the same name, so the user always sees it and decides. How many there are. */
int earlier_find(const Package *p, Found found[MOST_FOUND]);
const char *earlier_ours(const Package *p);                      /* the version of the program in this package, or "" */
int earlier_is_newer(const Package *p, const char *version);     /* than the program in this package */
/* Are the files of this record in another drawer? By their contents, not only by their names. */
int moved_in(const Record *r, const char *drawer);
int moved_find(const Record *r, char drawer[PATHLEN]);
/* The programs among these files that are running now, with ", " between them. Returns how many. */
typedef struct { const char **paths; uint32_t n; } Paths;
int running(const Paths *files, Text *names);
#endif
