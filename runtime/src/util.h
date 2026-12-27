#ifndef ALPACA_UTIL_H
#define ALPACA_UTIL_H
#include <stddef.h>
#include <stdint.h>
#include <dos/dos.h>

#define PATHLEN 2048
#define HOME "SYS:Alpaca"
#define RECORDS HOME "/records"
#define LOGS HOME "/logs"
#define JOURNALS HOME "/journals"
#define DOWNLOADS "RAM:Alpaca-downloads"                   /* a system disk that is nearly full can freeze, see docs/DESIGN.md */
#define DOWNLOADS_ON_DISK HOME "/downloads"                /* only if there isn't enough memory */
#define SHARED HOME "/Alpaca"

/* An error text with the path and AmigaOS's own reason. Valid until the next call. */
const char *fail(const char *what, const char *path);
extern const char NO_MEMORY[], STOPPED[];

enum { NOTHING, IS_FILE, IS_DRAWER };
int look(const char *path, uint32_t *protection);          /* one of the above */
int delete_it(const char *path);                           /* also if it is protected; 1 if it is gone */
int same_name(const char *a, const char *b);               /* as AmigaOS compares names */
int hash_file(const char *path, uint8_t out[32]);          /* 1 if it could be read */
int make_drawer(const char *path);                        /* with all drawers on the way. 1 if it is there now */
int volume_of(const char *path, char *out, size_t size);    /* "Work:" from "Work:A/b", or 0 */
int full_path(const char *path, char *out, int size);      /* works if the end of the path doesn't exist yet */
int stopped(void);                                         /* Ctrl-C, or the Cancel button */

extern const char *(*translate)(const char *text);         /* fail() and tell() use it too */
const char *no_translation(const char *text);

/* How the work talks to the user. The Shell and the window each set their own. */
extern void (*say)(const char *text);                      /* one line */
extern void (*progress)(const char *what, uint64_t done, uint64_t total);
extern int (*poll_user)(void);                             /* called often; 1 to stop */
void tell_nobody(const char *);
void progress_nobody(const char *, uint64_t, uint64_t);
int poll_nobody(void);
extern int before_only;                                    /* set while telling what is of no use after the installation */
void tell(const char *format, ...) __attribute__((format(printf, 1, 2)));

/* The last lines of what was done, for the problem report. tell() and fail() add to it. */
/* From now on each line also goes to this file, until log_end(). The log before this one stays as name.old. */
void log_start(const char *name);
void log_end(void);
void log_line(const char *text);
const char *log_text(void);

/* Text that grows. After a failed allocation bad is set and adding does nothing. */
typedef struct { char *s; size_t len, room; int bad; } Text;
void text_add(Text *t, const char *format, ...) __attribute__((format(printf, 2, 3)));
void text_free(Text *t);

/* Small files that end with their own checksum, so an unfinished one is recognised. */
const char *sealed_write(const char *path, Text *t);
/* The lines after the first. NULL if there is a problem; then *unfinished is 1 only if the whole file was read and its
   checksum is wrong or missing, so not when memory or the disk is the problem. */
#define WRITTEN_BY_NEWER -1
char *sealed_read(const char *path, const char *first_line, int *unfinished);      /* 1 it has no right end, 0 it can't be read */
int flush_volume(const char *name);                        /* what was written so far is on the disk */
void hex(const uint8_t sha[32], char out[65]);
int unhex(const char *s, uint8_t sha[32]);

/* The places where tests make the program fail, crash or wait. 1 means: fail here. */
#ifdef ALPACA_TEST
int step(const char *where);
extern int test_steps;
#else
#define step(where) 0
#endif
int lock_home(void);                                       /* one Alpaca at a time */
void unlock_home(void);
#endif
