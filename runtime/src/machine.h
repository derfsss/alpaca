/* Which Amiga is this? For files that only fit some machines. */
#ifndef ALPACA_MACHINE_H
#define ALPACA_MACHINE_H
typedef struct { unsigned type, family, model, vector; const char *name; } Machine;     /* the first four as in expansion/expansion.h and exec/exectags.h */
const Machine *machine(void);
/* One of the words of only_on: what the processor can do, or the name of a machine. -1: there is no such word. */
int machine_is(const char *word);
/* "A1222, AltiVec" from "a1222 altivec". */
const char *machine_words(const char *words);
#endif
