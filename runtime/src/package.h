/* The package attached to the end of this program. The layout is in docs/FORMAT.md. */
#ifndef ALPACA_PACKAGE_H
#define ALPACA_PACKAGE_H
#include <stdint.h>
#include <dos/dos.h>

typedef struct { uint64_t offset; uint32_t packed, size; uint8_t method; uint8_t sha[32]; } Block;
typedef struct { const char *name, *comment; uint64_t size; uint32_t protection, date, component; uint8_t sha[32]; } File;
typedef struct { const char *id, *name, *about; int required, selected; } Component;
typedef struct { int picture; uint32_t w, h, size; uint64_t at; } Resource;       /* a page text or a picture */
enum { PAGE_TEXT = 1, PAGE_LICENCE, PAGE_FINISH };
typedef struct { int kind; const char *title; uint32_t text; } Page;
typedef struct {
    BPTR fh;
    uint8_t *index;                 /* the strings below point into this */
    const char *id, *name, *version, *drawer;
    uint64_t start, total;          /* where the package begins; size of all files */
    uint8_t runtime_sha[32];
    uint32_t nblocks, nfiles, largest_packed, largest_size;
    Block *blocks;
    File *files;
    Component *components;
    Resource *resources;
    Page *pages;
    uint32_t ncomponents, nresources, npages, banner;    /* banner is 1 more than its resource, or 0 */
    uint64_t files_at;              /* the resources come before the files */
} Package;

/* 0 if all is well, otherwise a message for the user. */
const char *package_open(Package *p, const char *path);
/* Reads the whole file and compares every checksum. */
const char *package_check(Package *p);
/* Puts block n, unpacked, into out. in must hold largest_packed bytes. */
const char *package_block(Package *p, uint32_t n, uint8_t *in, uint8_t *out);
void package_close(Package *p);

/* Walks forward through the unpacked data. Only the blocks that are asked for are read. */
typedef struct { Package *p; uint8_t *in, *out; uint32_t block; uint64_t begin; int ready; } Stream;
const char *stream_open(Stream *s, Package *p);
const char *stream_get(Stream *s, uint64_t at, const uint8_t **data, uint32_t *n);
void stream_close(Stream *s);
/* A resource with a zero byte after it, or NULL. */
uint8_t *package_resource(Package *p, uint32_t n);
#endif
