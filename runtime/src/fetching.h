/* What the runtime and its downloader, tools/fetch.c, tell each other. The runtime allocates it as shared memory, and frees
   it when done is set, or never. */
#ifndef ALPACA_FETCHING_H
#define ALPACA_FETCHING_H
#include <stdint.h>
#define FETCHING 0x414C5046
enum { FETCH_OK, FETCH_CANCELLED, FETCH_NO_SERVER, FETCH_GONE, FETCH_BROKEN, FETCH_OTHER_FILE, FETCH_DISK, FETCH_FAILED };
typedef struct {
    uint32_t magic;
    volatile uint32_t now, beat, cancel, done;                   /* bytes so far; beat goes on while it is alive */
    int32_t result;
    char text[200];                                              /* curl's own words */
} Fetching;
#endif
