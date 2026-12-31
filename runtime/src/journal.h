/* Changes that can be undone, also after a crash or a power cut. How it works is in docs/JOURNAL.md. */
#ifndef ALPACA_JOURNAL_H
#define ALPACA_JOURNAL_H
#include "util.h"

typedef enum {
    MAKE_DRAWER = 'd',      /* path doesn't exist yet and will be a drawer */
    MAKE_FILE = 'n',        /* path doesn't exist yet and will be a file */
    EDIT_FILE = 'e',        /* path exists, and will be renamed to backup when its new text is ready beside it */
    MOVE_AWAY = 'o',        /* path exists, and is renamed to backup. A new file may take its place */
    DROP_DRAWER = 'r',      /* at the very end, delete this drawer if it is empty */
    DROP_LINK = 'l'         /* at the very end, delete this link, and not what it leads to */
} Kind;
typedef struct { Kind kind; uint32_t protection; char *path, *backup; int late; } Change;    /* late: not before the new files are in place */
typedef struct { Change *list; uint32_t n, room, names; int bad; char file[64]; } Journal;

void journal_add(Journal *j, Kind kind, const char *path);   /* finds backup name and protection itself */
/* The same for MOVE_AWAY and EDIT_FILE, but the old file stays for the user: "x.library" becomes for example "x.library.bak-20261227". */
void journal_keep(Journal *j, Kind kind, const char *path, const char *suffix);
const char *journal_begin(Journal *j);                       /* the plan is on the disk when this returns */
const char *journal_apply(Change *c);                        /* makes a drawer, or moves a file away */
const char *journal_swap(const Change *c, const char *ready, uint32_t protection);    /* for EDIT_FILE: puts the new file in place */
const char *journal_commit(Journal *j);                      /* after this it can't be undone any more */
const char *journal_undo(Journal *j);
void journal_free(Journal *j);
/* Undoes or finishes what an earlier start left behind. With forget, what can't be undone is given up. */
const char *journal_recover(int forget);
#endif
