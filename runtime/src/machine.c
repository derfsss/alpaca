#include "machine.h"
#include <exec/exectags.h>
#include <expansion/expansion.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/expansion.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* AmigaOS doesn't say that a processor has SPE. Of the families that it knows, only the e500 of the A1222 has it.
   The builder has the same words in settings.rs, and a test compares them. */
static const struct { const char *word; unsigned type[2]; } machines[] = {
    {"a1222", {MACHINETYPE_A1222}}, {"x5000", {MACHINETYPE_X5000_20, MACHINETYPE_X5000_40}}, {"x1000", {MACHINETYPE_X1000}},
    {"sam460", {MACHINETYPE_SAM460}}, {"sam440", {MACHINETYPE_SAM440}}, {"pegasos2", {MACHINETYPE_PEGASOS2}},
    {"amigaone", {MACHINETYPE_AMIGAONE}},
};

const Machine *machine(void)
{
    static Machine m;
    static char name[64];
    static int known;
    if (known) return &m;
    uint32 type = 0, family = 0, model = 0, vector = 0;
    STRPTR s = NULL;
    struct Library *b = IExec->OpenLibrary("expansion.library", 50);
    struct ExpansionIFace *e = b ? (struct ExpansionIFace *)IExec->GetInterface(b, "main", 1, NULL) : NULL;
    if (e) e->GetMachineInfoTags(GMIT_Machine, &type, GMIT_MachineString, &s, TAG_DONE);
    IExec->GetCPUInfoTags(GCIT_Family, &family, GCIT_Model, &model, GCIT_VectorUnit, &vector, TAG_DONE);
    strlcpy(name, s ? (const char *)s : "", sizeof name);
    if (e) IExec->DropInterface((struct Interface *)e);
    if (b) IExec->CloseLibrary(b);
#ifdef ALPACA_TEST
    char v[40];
    if (IDOS->GetVar("ALPACA_CPU", v, sizeof v, 0) > 0) model = strtoul(v, NULL, 10);
    if (IDOS->GetVar("ALPACA_MACHINE", v, sizeof v, 0) > 0) sscanf(v, "%lu %lu %lu", &type, &family, &vector);
#endif
    IDOS->SetIoErr(0);
    m = (Machine){type, family, model, vector, name};
    known = 1;
    return &m;
}

const char *machine_words(const char *words)
{
    static const char *const shown[][2] = {{"altivec", "AltiVec"}, {"spe", "SPE"}, {"a1222", "A1222"}, {"x5000", "X5000"}, {"x1000", "X1000"}, {"sam460", "Sam460"}, {"sam440", "Sam440"}, {"pegasos2", "Pegasos II"}, {"amigaone", "AmigaOne"}};
    static char t[200];
    size_t k = 0;
    for (*t = 0; *words && k < sizeof t; ) {
        const size_t n = strcspn(words, " ");
        const char *s = NULL;
        for (unsigned i = 0; i < sizeof shown / sizeof *shown && !s; i++) if (strlen(shown[i][0]) == n && !strncmp(words, shown[i][0], n)) s = shown[i][1];
        k += (size_t)snprintf(t + k, sizeof t - k, "%s%.*s", k ? ", " : "", s ? (int)strlen(s) : (int)n, s ? s : words);
        words += n + (words[n] != 0);
    }
    return t;
}

int machine_is(const char *word)
{
    const Machine *m = machine();
    if (!strcmp(word, "altivec")) return m->vector == VECTORTYPE_ALTIVEC;
    if (!strcmp(word, "spe")) return m->family == CPUFAMILY_E500 || m->type == MACHINETYPE_A1222;
    for (unsigned i = 0; i < sizeof machines / sizeof *machines; i++)
        if (!strcmp(word, machines[i].word)) return m->type && (machines[i].type[0] == m->type || machines[i].type[1] == m->type);
    return -1;
}
