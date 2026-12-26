#include "record.h"
#include <proto/dos.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FIRST "ALPACA-RECORD 1"

void record_path(const char *id, char *out, int size) { snprintf(out, size, RECORDS "/%s", id); }

int record_read(const char *id, Record *r)
{
    char path[256];
    memset(r, 0, sizeof *r);
    record_path(id, path, sizeof path);
    if (strpbrk(id, "/:") || !look(path, NULL)) return 0;
    int unfinished;
    if (!(r->text = sealed_read(path, FIRST, &unfinished))) return -1;
    size_t lines = 1;
    for (char *s = r->text; *s; s++) lines += *s == '\n';
    r->files = calloc(lines, sizeof *r->files);
    r->drawers = calloc(lines, sizeof *r->drawers);
    r->parts = calloc(lines, sizeof *r->parts);
    int ok = r->files && r->drawers && r->parts;
    for (char *line = r->text, *next; ok && *line; line = next) {
        next = line + strcspn(line, "\n");
        if (*next) *next++ = 0;
        char *v = strchr(line, ' ');
        if (!v) { ok = 0; break; }
        *v++ = 0;
        if (!strcmp(line, "name")) r->name = v;
        else if (!strcmp(line, "version")) r->version = v;
        else if (!strcmp(line, "drawer")) r->drawer = v;
        else if (!strcmp(line, "made")) r->drawers[r->ndrawers++] = v;
        else if (!strcmp(line, "part") && strlen(v) > 2) r->parts[r->nparts++] = v;
        else if (!strcmp(line, "file") && strlen(v) > 65 && unhex(v, r->files[r->nfiles].sha)) r->files[r->nfiles++].name = v + 65;
        else ok = 0;
    }
    if (ok && r->name && r->version && r->drawer) return 1;
    record_free(r);
    return -1;
}

int record_part(const Record *r, const char *id)
{
    for (uint32_t i = 0; i < r->nparts; i++)
        if (!strcmp(r->parts[i] + 2, id)) return r->parts[i][0] == '1';
    return -1;
}

const Had *record_find(const Record *r, const char *name)
{
    for (uint32_t i = 0; i < r->nfiles; i++)
        if (same_name(r->files[i].name, name)) return &r->files[i];
    return NULL;
}

void record_free(Record *r)
{
    free(r->text); free(r->files); free(r->drawers); free(r->parts);
    memset(r, 0, sizeof *r);
}

void record_start(Text *t, const char *name, const char *version, const char *drawer)
{
    text_add(t, FIRST "\nname %s\nversion %s\ndrawer %s\n", name, version, drawer);
}

static int each(int print)
{
    int n = 0;
    struct ExamineData *x;
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, RECORDS, TAG_DONE);
    while (d && (x = IDOS->ExamineDir(d))) {
        Record r;
        if (strncmp(x->Name, "alpaca-old-", 11) == 0) continue;
        n++;
        if (!print) continue;
        if (record_read(x->Name, &r) == 1) printf("%-30s %s %s in %s\n", x->Name, r.name, r.version, r.drawer);
        else printf("%-30s (its record is damaged)\n", x->Name);
        record_free(&r);
    }
    if (d) IDOS->ReleaseDirContext(d);
    return n;
}
void record_list(void) { if (!each(1)) puts("Alpaca has installed nothing."); }
int record_count(void) { return each(0); }

int version_compare(const char *a, const char *b)
{
    unsigned long a1 = 0, a2 = 0, b1 = 0, b2 = 0;
    sscanf(a, "%lu.%lu", &a1, &a2);
    sscanf(b, "%lu.%lu", &b1, &b2);
    return a1 != b1 ? (a1 > b1) - (a1 < b1) : (a2 > b2) - (a2 < b2);
}
