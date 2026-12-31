/* The package attached to the end of this program. The layout is in docs/FORMAT.md. */
#ifndef ALPACA_PACKAGE_H
#define ALPACA_PACKAGE_H
#include <stdint.h>
#include <dos/dos.h>

typedef struct { uint64_t offset; uint32_t packed, size; uint8_t method; uint8_t sha[32]; } Block;
/* A name with a colon is a shared file outside the drawer. */
typedef struct { const char *name, *comment, *version; uint64_t size; uint32_t protection, date, component; int restart, replace; uint8_t sha[32]; const char *packed; int placed; uint32_t part; const char *only_on; int code; } File;     /* part: its component in the package. component is ncomponents, which is never chosen, if the file isn't for this Amiga. only_on: words of machine.h, or NULL. code: as file_code() */     /* placed: it goes into the drawer of its component, and then name is the full path */
enum { REPLACE_OLDER, REPLACE_ALWAYS, REPLACE_NEVER };           /* what happens to somebody else's file with this name */
enum { RESTART_AUTO, RESTART_NONE, RESTART_WARM, RESTART_COLD };              /* the stronger, the higher */
typedef struct { const char *id, *name, *about; int required, selected, locked; char note[200]; const char *own; char where[1024]; const char *only_on; int unfit; } Component;     /* own: what the package suggests for its own drawer, or "". where: what the user chose */   /* the script sets the last two */
enum { RESOURCE_TEXT, RESOURCE_PICTURE, RESOURCE_FETCHER, RESOURCE_NOTICES };    /* the last two: the downloader and the licences of what is in it */
typedef struct { int picture, kind; uint32_t w, h, size; uint64_t at; } Resource;       /* a page text or a picture */
enum { PAGE_TEXT = 1, PAGE_LICENCE, PAGE_FINISH, PAGE_FORM, PAGE_NOTICE, PAGE_PROGRESS };    /* a notice is only shown with the licences, the text for the progress page there too */
enum { FIELD_TEXT = 1, FIELD_CHECK, FIELD_CHOICE };
typedef struct {
    int kind, required;
    const char *id, *label, *start, **choices;
    uint32_t nchoices;
    char *value;                    /* form.c */
    void *gadget;                   /* window.c */
} Field;
typedef struct { int kind; const char *title, *intro; uint32_t text, nfields; Field *fields; int skip; } Page;    /* skip: the script leaves this form out */
typedef struct {
    const char *names, **keys, **values;
    struct { uint32_t from, to; } *pages;
    uint32_t n, npages;
} Language;
enum { DO_ASSIGN = 1, DO_STARTUP, DO_VARIABLE, DO_RUN, DO_LIBRARY, DO_MEMORY, DO_FILE, DO_SETTINGS, DO_RESTART, DO_DRAWER, DO_LATER, DO_MENU, DO_DOCK, DO_NAMES, DO_FETCH, DO_OPTIONAL, DO_URL, DO_EARLIER, DO_OLD_FILE, DO_OLD_STARTUP, DO_MANUAL, DO_AUTOSTART, DO_CHOICE, DO_LINE, DO_ONLY_ON, DO_CODE, DO_LAST = DO_CODE, DO_CONVERT, DO_EDIT, DO_REMOVE, DO_COPY, DO_REPLACE, DO_NO_BACKUP, DO_BACKUP };   /* from DO_CONVERT on: only from a script */   /* DO_SETTINGS: a file or drawer that is the user's own. DO_EARLIER and after: an installation made without Alpaca. DO_MANUAL: a text that is only there after unpacking. DO_CHOICE: what uninstalling does with one thing, see record.h. DO_LINE: a line for another file that starts the Amiga, see docs/FORMAT.md */
#define VERSION_ROOM 128
#define NO_VERSION "alpaca: the version of the package"
extern const char package_version[VERSION_ROOM];                 /* see _version.c */
typedef struct { int kind, script; uint32_t component; const char *a, *b; int needed, was; const char *only_on; } Action;     /* kind is 0 if it isn't for this Amiga, and was what the package has */   /* component 0xffff: always. needed: for DO_LATER, what a script says: 1 yes, -1 no. For DO_EDIT: 1 if uninstalling leaves the change */
typedef struct {
    BPTR fh;
    uint8_t *index;                 /* the strings below point into this */
    const char *id, *name, *version, *drawer;
    const char *place;              /* its drawer always goes here, or "" */
    const char *suggest;            /* the place that the window suggests for its drawer, or "" */
    int flags;                      /* of the following */
    const char *home_id, *home_name, *home_file;   /* the program whose drawer this goes into, and a file it has there; or "" */
    uint64_t start, total;          /* where the package begins; size of all files */
    uint8_t runtime_sha[32];
    uint32_t nblocks, nfiles, largest_packed, largest_size;
    Block *blocks;
    File *files;
    Component *components;
    Resource *resources;
    Page *pages;
    Action *actions;                /* those of the script come last */
    Language *languages;
    uint32_t ncomponents, nresources, npages, nactions, nlanguages, banner, script;    /* the last two are 1 more than their resource, or 0 */
    uint64_t files_at;              /* the resources come before the files */
    const char *only_on;            /* the Amigas that the whole package is for, or NULL */
    int fitted;
    int keep;                       /* what the user wants with replaced files, */
    char keep_in[1024];             /* and for IN_DRAWER where */
} Package;
enum { BESIDE, IN_DRAWER, NOT_KEPT };

enum { BACKUPS = 1, PERMANENT = 2, ASK_BACKUPS = 4, SUGGESTED = 8, BY_HAND = 16, ONLY_DRAWER = 32 };                            /* keep replaced files of others; it can't be uninstalled; the user removes it by hand; everything is in its drawer */

/* Files and actions with component 0xffff are always installed. */
static inline int is_chosen(const uint8_t *selected, uint32_t component) { return component == 0xffff || selected[component]; }

/* 0 if all is well, otherwise a message for the user. */
const char *package_open(Package *p, const char *path);
/* Reads the whole file and compares every checksum. */
const char *package_check(Package *p);
/* Puts block n, unpacked, into out. in must hold largest_packed bytes. */
const char *package_block(Package *p, uint32_t n, uint8_t *in, uint8_t *out);
int package_name_ok(const char *name);             /* inside the drawer, or in a system place */
int package_add(Package *p, int kind, const char *a, const char *b);        /* an action of the script */
void package_drop_added(Package *p);
void package_close(Package *p);

/* Walks forward through the unpacked data. Only the blocks that are asked for are read. */
typedef struct { Package *p; uint8_t *in, *out; uint32_t block; uint64_t begin; int ready; } Stream;
const char *stream_open(Stream *s, Package *p);
const char *stream_get(Stream *s, uint64_t at, const uint8_t **data, uint32_t *n);
void stream_close(Stream *s);
/* A resource with a zero byte after it, or NULL. */
uint8_t *package_resource(Package *p, uint32_t n);
#endif
