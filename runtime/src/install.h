/* Works out what an installation changes, and does it. The same for the Shell and the window. */
#ifndef ALPACA_INSTALL_H
#define ALPACA_INSTALL_H
#include "actions.h"
#include "journal.h"
#include "package.h"
#include "record.h"
/* A small file that Alpaca writes itself. swap is its EDIT_FILE in the plan, or -1 if the file is new. */
typedef struct { char *path, *ready; Text text; int swap; } Edit;
typedef struct {
    Package *p;                  /* NULL when uninstalling */
    Record old;                  /* the installed version, if there is one */
    Journal j;
    Text record;
    uint8_t *todo, *runtime;     /* which files to write; the new shared copy, if it needs one */
    uint64_t bytes;
    int started;                 /* job_run() was called */
    uint32_t fresh, replaced, removed, nedits;
    int unreadable;              /* a file of the same version can't be read. Repairing would replace it */
    uint32_t changed, mended;    /* files of the same version that are not as they were installed: kept, or to be put right */
    Edit *edits;
    const uint8_t *selected;
    Fill fill;
    char drawer[PATHLEN], record_file[256];
} Job;
extern const char IS_OLDER[];
void default_selection(const Package *p, const Record *old, uint8_t *selected);
/* Nothing is changed before job_run(). Call job_free() after each, also after an error. */
enum { OLDER_TOO = 1, REPAIR_IT = 2 };
const char *job_install(Job *o, Package *p, const char *to, const uint8_t *selected, int how);
const char *job_uninstall(Job *o, const char *id);
/* Compares what was installed with its record. Says which files are missing or changed, and returns NULL if none is. */
const char *verify(const char *id);
void job_show(const Job *o);
const char *job_run(Job *o);     /* on an error everything was put back */
void job_free(Job *o);
#endif
