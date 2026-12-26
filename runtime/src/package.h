/* The package attached to the end of this program. The layout is in docs/FORMAT.md. */
#ifndef ALPACA_PACKAGE_H
#define ALPACA_PACKAGE_H
#include <stdint.h>
#include <dos/dos.h>

typedef struct { uint64_t offset; uint32_t packed, size; uint8_t method; uint8_t sha[32]; } Block;
typedef struct { const char *name, *comment; uint64_t size; uint32_t protection, date; uint8_t sha[32]; } File;
typedef struct {
    BPTR fh;
    uint8_t *index;                 /* the strings below point into this */
    const char *id, *name, *version, *drawer;
    uint64_t start, total;          /* where the package begins; size of all files */
    uint8_t runtime_sha[32];
    uint32_t nblocks, nfiles, largest_packed, largest_size;
    Block *blocks;
    File *files;
} Package;

/* 0 if all is well, otherwise a message for the user. */
const char *package_open(Package *p, const char *path);
/* Reads the whole file and compares every checksum. */
const char *package_check(Package *p, int quiet);
/* Puts block n, unpacked, into out. in must hold largest_packed bytes. */
const char *package_block(Package *p, uint32_t n, uint8_t *in, uint8_t *out);
void package_close(Package *p);
#endif
