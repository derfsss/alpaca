/* Works out what an installation changes, and does it. The same for the Shell and the window. */
#ifndef ALPACA_INSTALL_H
#define ALPACA_INSTALL_H
#include "actions.h"
#include "journal.h"
#include "package.h"
#include "record.h"
/* A small file that Alpaca writes itself. swap is its EDIT_FILE in the plan, or -1 if the file is new. */
typedef struct { char *path, *ready; Text text; int swap, starts; } Edit;    /* starts: a file with lines that the user agrees to in a question of its own */
enum { IS_NEW = 1, REPLACES };
/* A copy of the user's file, made when uninstalling. Both are numbers of changes in the plan. */
typedef struct { uint32_t from, to; uint64_t size; } Copy;
/* A file of this Amiga that the script copies. */
typedef struct { char *from, *to; int replaces; uint64_t size; } Transfer;
/* An entry in the settings of another program, which also gets it in memory at the end. */
typedef struct { int kind, remove; char *name, *program, *submenu, *before, *path; } Live;
typedef struct {
    Package *p;                  /* NULL when uninstalling */
    Record old;                  /* the installed version, if there is one */
    Journal j;
    Text record;
    char **ready;                /* files that the Amiga needs to start are written under this name first, and */
    uint32_t *swap;              /* this is their change in the plan */
    Transfer *transfers;
    uint32_t ntransfers;
    uint8_t *mend_bits;          /* files with the right contents, but with other protection bits */
    uint8_t *todo, *runtime;     /* which files to write, IS_NEW or REPLACES; the new shared copy, if it needs one */
    uint64_t bytes;
    int started;                 /* job_run() was called */
    uint32_t fresh, replaced, removed, nedits;
    int unreadable;              /* a file of the same version can't be read. Repairing would replace it */
    uint32_t changed, mended;    /* files of the same version that are not as they were installed: kept, or to be put right */
    Edit *edits;
    Live *live;
    uint32_t nlive;
    Copy *copies;
    int takes;                   /* the drawer has an installation that was made without Alpaca, and becomes ours */
    char earlier[16];            /* the version of its program, or "" */
    char keep_in[PATHLEN];       /* the new drawer for the files that are replaced, if the user wants one */
    int whole, left;             /* when uninstalling: the program's drawer goes with everything in it, or stays with everything in it */
    uint32_t ninside, nextra;    /* then: how many of nsettings are in it, and how many files that aren't as the installer made them */
    Text extra;                  /* the names of the first of those, a line for each */
    uint32_t ncopies, nsettings; /* when uninstalling: how many files are the user's own, */
    uint64_t settings_size;
    const uint8_t *picks;        /* when uninstalling: 1 for each choice in the record that the user wants removed, or NULL */
    Text variables;              /* names in ENV: that go when all is certain, a line for each */
    Text appdirs;                /* names in ENV:AppDir that go when all is certain, a line for each */
    Text where;                  /* and where they are, a line for each place */
    char copy_to[PATHLEN];
    int has_parts;               /* it can't be uninstalled, because these are in its drawer */
    int restart, must_restart, uninstall_restart;    /* RESTART_WARM, RESTART_COLD or 0. See restart.h */
    Text lines[START_FILES];     /* lines that are added to these files, if the user agrees. Not for S:User-Startup */
    int needs[START_FILES];      /* the program can't do without them */
    Text in_use;                 /* names of libraries whose old version is still in memory */
    const uint8_t *selected;
    Fill fill;
    char drawer[PATHLEN], record_file[256];
} Job;
extern const char IS_OLDER[], NO_PLACE[];
/* Also for unpacking. write_file() reads the file again and compares it, and sets its bits, date and comment. */
void write_start(uint64_t bytes);                                /* how much there will be, for the progress bar */
const char *write_file(Stream *s, const File *f, uint64_t at, const char *path);
const char *check_space(const char *drawer, uint64_t need);
/* The programs that are replaced or removed and are running now. Returns how many. */
int job_running(const Job *o, Text *names);
int place(char *path, const char *drawer, const char *name);     /* the full path of a file of the package. 0: too long */
void default_selection(const Package *p, const Record *old, uint8_t *selected);
/* Nothing is changed before job_run(). Call job_free() after each, also after an error. */
enum { OLDER_TOO = 1, REPAIR_IT = 2, NO_LINES = 4, ONLY_UPDATE = 8 };              /* NO_LINES: without those in Job.lines, except what is needed. ONLY_UPDATE: not if it isn't installed yet */
/* 1 if the program whose drawer this package goes into was installed with Alpaca, and its drawer. */
int find_home(const Package *p, char *drawer);
const char *job_install(Job *o, Package *p, const char *to, const uint8_t *selected, int how);
/* What happens to the user's own files: settings that Alpaca wrote, and what the package calls [[settings]]. */
enum { KEEP_SETTINGS, REMOVE_SETTINGS, COPY_SETTINGS, KEEP_DRAWER = 8 };         /* COPY_SETTINGS copies them to a new drawer, then removes them. KEEP_DRAWER can be added: the user deletes the program's drawer, so nothing in it is touched */
/* Files in C:, LIBS: and so on. The user decides about each, because other programs may need them. */
typedef struct { const char *path; int before, changed; Text others; } Shared;    /* there before the installation; changed since; who else has it */
int by_hand_list(const Record *r, Text *t);                       /* what is outside the drawer, a line for each. Returns how many */
int job_shared(const Job *o, const char *id, uint32_t i, Shared *s);    /* i counts from 0 to old.nshared + old.nfound. 0: nothing to ask about this one */
extern const uint8_t REMOVE_SHARED[];                            /* all that nothing speaks against */
/* The things that the package has a choice for. i counts from 0 to old.nchoices. */
typedef struct {
    char what;                   /* as in the record */
    int question;                /* the user is asked: always for a and x, and for r if it is in a place that all programs use */
    int before, changed;         /* as in Shared */
    const char *reason;          /* the developer's, or "" */
    Text name, others;
} Asked;
int job_choice(const Job *o, const char *id, uint32_t i, Asked *a);      /* 0: it isn't there. Free name and others in any case */
int job_question(const Record *r, uint32_t i);                    /* only whether it is one */
/* For UNINSTALL in the Shell: "ALL" that nothing speaks against, or numbers as job_uninstall() shows them. picks is for the caller to free. */
const char *job_picks(const char *id, const char *list, uint8_t **picks);
/* remove: for each of the shared files, 1 to remove it; or REMOVE_SHARED; or NULL, and they stay. Those with a choice don't count.
   picks: the same for the choices. It has to stay until job_run(). */
const char *job_uninstall(Job *o, const char *id, int settings, const char *copy_to, const uint8_t *remove, const uint8_t *picks);
/* Compares what was installed with its record. Says which files are missing or changed, and returns NULL if none is. */
const char *verify(const char *id);
void job_show(const Job *o);
const char *job_run(Job *o);     /* on an error everything was put back */
void job_free(Job *o);
#endif
