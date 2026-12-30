/* What Alpaca installed: one file for each package in SYS:Alpaca/records. */
#ifndef ALPACA_RECORD_H
#define ALPACA_RECORD_H
#include "util.h"
enum { START_USER, START_NET, START_SEQ, START_FILES };
extern const char *const start_files[START_FILES], *const start_keys[START_FILES];
int start_key(const char *key);                                /* which of start_files a choice is about, or -1 */
typedef struct { const char *name; uint8_t sha[32]; int written; } Had;    /* written: by Alpaca, with settings in it. Changing it is normal */
/* What uninstalling does with one thing. what: a ask the user, k keep it, r remove it, x ask about something that Alpaca didn't
   install. key: a name as in "shared" or "written", "line ", "nets " or "seqs " and a line in one of start_files, or a whole line of entries (for "link"
   without the protocol). A record only has these lines if the package uses them, because an older Alpaca doesn't know them. */
typedef struct { char what; const char *reason, *key; } Choice;
/* What a script changed in texts of others. what: a new line, + the line after it, or e if it changed other lines too. */
typedef struct { char what; const char *path, *line; } Added;
typedef struct {
    char *text, *moved;          /* moved: the names that record_move() changed */
    const char *name, *version, *drawer;
    Had *files;                  /* names inside the drawer */
    const char **drawers;        /* full paths of the drawers Alpaca made, outer ones first */
    const char **parts;          /* "1 id" for each component that was chosen, "0 id" for the others */
    const char **values;         /* "field answer" */
    const char **assigns, **shared, **found;   /* names of assigns; "sha path" of shared files: ours, and the same as ours but there before */
    const char **entries;        /* "menu program\tname" and "dock program\tname", "link program\tname\tprotocol": ours in other programs' settings */
    const char **settings;       /* files and drawers that are the user's own, named like files */
    const char **owns;           /* "component drawer" */
    Choice *choices;
    Added *added;
    const char **copied;         /* those of shared that a script copied */
    const char *backups;         /* what the user chose: beside, none or a drawer. Or NULL */
    const char *home;            /* the id of the program whose drawer it is in, or NULL */
    int permanent;               /* it can't be uninstalled */
    int by_hand;                 /* it has no uninstaller: the user deletes it */
    int restart;                 /* what the package asks for, also after uninstalling, or 0 */
    const char *starts[START_FILES];     /* the name of its blocks in each of start_files, or NULL */
    uint32_t nfiles, ndrawers, nparts, nassigns, nshared, nfound, nvalues, nsettings, nentries, nowns, nchoices, nadded, ncopied;
} Record;
void record_path(const char *id, char *out, int size);
int record_read(const char *id, Record *r);                    /* 1 found, 0 none, -1 damaged, -2 made by a newer Alpaca */
const char *record_bad(int had, const char *id);               /* the text for -1 and -2 */
int record_part(const Record *r, const char *id);              /* 1 chosen, 0 not, -1 this version did not have it */
const Had *record_find(const Record *r, const char *name);
int same_key(const char *key, const char *thing);              /* does this key of a choice mean that thing? */
int record_choice(const Record *r, const char *thing);         /* the number of its choice, or -1. Not those with x */
int record_shared(const Record *r, const char *name);          /* the number in shared, or behind them in found; or -1 */
int record_move(Record *r, const char *to);                    /* the user has moved its drawer there. 0: no memory */
uint32_t record_lines(const Record *r, uint32_t i, Text *t);      /* the lines from added[i] on that belong together. Returns the number after them */
void record_free(Record *r);
void record_start(Text *t, const char *name, const char *version, const char *drawer);
void record_list(void);
int record_each(void (*use)(const char *id, const Record *r));    /* r is NULL if it is damaged. Returns how many */
int record_count(void);                                        /* those that Alpaca can uninstall */
int record_gone(const Record *r);                              /* the user has deleted it by hand */
int version_compare(const char *a, const char *b);             /* major.minor or major.minor.patch, as numbers */
#endif
