/* Gets the files out of the installer without installing anything: no script, no checks of this Amiga, no record. */
#ifndef ALPACA_EXTRACT_H
#define ALPACA_EXTRACT_H
#include "package.h"
#include "util.h"
/* The name of file f below the drawer it is unpacked to: "MyGame/data/x", "System/LIBS/x.library" or "Components/sdk/x". */
/* The builder's icon that uninstalls is left out: it needs a record. */
int extract_has(const File *f);
int extract_name(const Package *p, const File *f, char *out, size_t size);
/* Marks the files whose name or path fits an AmigaDOS pattern. How many, or -1 if the pattern is wrong. */
int extract_match(const Package *p, const char *pattern, uint8_t *chosen);
/* A single file goes straight into the drawer. All of them (chosen NULL) need a new or empty one, and get a text that says
   where each belongs. Nothing is ever replaced. On an error, what was unpacked is deleted again. */
const char *extract(Package *p, const char *to, const uint8_t *chosen);
#endif
