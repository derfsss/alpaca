#include "record.h"
#include "package.h"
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
    if (!(r->text = sealed_read(path, FIRST, &unfinished))) return unfinished == WRITTEN_BY_NEWER ? -2 : -1;
    size_t lines = 1;
    for (char *s = r->text; *s; s++) lines += *s == '\n';
    r->files = calloc(lines, sizeof *r->files);
    r->drawers = calloc(lines, sizeof *r->drawers);
    r->parts = calloc(lines, sizeof *r->parts);
    r->assigns = calloc(lines, sizeof *r->assigns);
    r->shared = calloc(lines, sizeof *r->shared);
    r->found = calloc(lines, sizeof *r->found);
    r->values = calloc(lines, sizeof *r->values);
    r->settings = calloc(lines, sizeof *r->settings);
    r->entries = calloc(lines, sizeof *r->entries);
    r->owns = calloc(lines, sizeof *r->owns);
    r->choices = calloc(lines, sizeof *r->choices);
    r->added = calloc(lines, sizeof *r->added);
    r->copied = calloc(lines, sizeof *r->copied);
    int ok = r->added && r->copied && r->choices && r->found && r->owns && r->entries && r->settings && r->values && r->files && r->drawers && r->parts && r->assigns && r->shared;
    for (char *line = r->text, *next; ok && *line; line = next) {
        next = line + strcspn(line, "\n");
        if (*next) *next++ = 0;
        if ((!strncmp(line, "menu ", 5) || !strncmp(line, "dock ", 5) || !strncmp(line, "link ", 5) || !strncmp(line, "auto ", 5)) && strchr(line, '\t')) { r->entries[r->nentries++] = line; continue; }
        if (!strncmp(line, "choice ", 7)) {
            char *reason = strchr(line, '\t'), *key = reason ? strchr(reason + 1, '\t') : NULL;
            if (!key || reason != line + 8 || !strchr("arkx", line[7]) || !key[1]) { ok = 0; break; }
            *reason++ = 0; *key++ = 0;
            r->choices[r->nchoices++] = (Choice){line[7], reason, key};
            continue;
        }
        if (!strncmp(line, "added ", 6) || !strncmp(line, "also ", 5) || !strncmp(line, "edited ", 7)) {
            char *text = *line == 'e' || line[1] == 'l' ? NULL : strchr(line, '\t');
            if (text) *text++ = 0;
            if (line[1] == 'd' && *line == 'a' ? !text : line[1] == 'l' && !r->nadded) { ok = 0; break; }
            r->added[r->nadded] = line[1] == 'l' ? (Added){'+', r->added[r->nadded - 1].path, line + 5} : (Added){*line, line + (*line == 'e' ? 7 : 6), text};
            r->nadded++;
            continue;
        }
        char *v = strchr(line, ' ');
        if (!v) { ok = 0; break; }
        *v++ = 0;
        if (!strcmp(line, "name")) r->name = v;
        else if (!strcmp(line, "version")) r->version = v;
        else if (!strcmp(line, "drawer")) r->drawer = v;
        else if (!strcmp(line, "made")) r->drawers[r->ndrawers++] = v;
        else if (!strcmp(line, "assign")) r->assigns[r->nassigns++] = v;
        else if (!strcmp(line, "home")) r->home = v;
        else if (!strcmp(line, "startup")) r->starts[START_USER] = v;
        else if (!strcmp(line, "startnet")) r->starts[START_NET] = v;
        else if (!strcmp(line, "startseq")) r->starts[START_SEQ] = v;
        else if (!strcmp(line, "restart")) r->restart = !strcmp(v, "cold") ? RESTART_COLD : RESTART_WARM;
        else if (!strcmp(line, "permanent")) r->permanent = 1;
        else if (!strcmp(line, "byhand")) r->by_hand = 1;
        else if (!strcmp(line, "settings")) r->settings[r->nsettings++] = v;
        else if (!strcmp(line, "own") && strchr(v, ' ')) r->owns[r->nowns++] = v;
        else if (!strcmp(line, "backups")) r->backups = v;
        else if (!strcmp(line, "value")) r->values[r->nvalues++] = v;
        else if (!strcmp(line, "shared") && strlen(v) > 65) r->shared[r->nshared++] = v;
        else if (!strcmp(line, "copied") && strlen(v) > 65) r->copied[r->ncopied++] = r->shared[r->nshared++] = v;
        else if (!strcmp(line, "found") && strlen(v) > 65) r->found[r->nfound++] = v;
        else if (!strcmp(line, "part") && strlen(v) > 2) r->parts[r->nparts++] = v;
        else if ((!strcmp(line, "file") || !strcmp(line, "written")) && strlen(v) > 65 && unhex(v, r->files[r->nfiles].sha)) {
            r->files[r->nfiles].written = *line == 'w';
            r->files[r->nfiles++].name = v + 65;
        }
        else ok = 0;
    }
    if (ok && r->name && r->version && r->drawer) return 1;
    int out = r->text && r->added && r->copied && r->choices && r->found && r->owns && r->entries && r->settings && r->values && r->files && r->drawers && r->parts && r->assigns && r->shared ? -2 : -1;
    record_free(r);
    return out;                                                  /* its checksum is right, so it has lines that this version doesn't know */
}

const char *const start_files[START_FILES] = {"S:User-Startup", "S:Network-Startup", "S:Startup-Sequence"};
const char *const start_keys[START_FILES] = {"line ", "nets ", "seqs "};
int start_key(const char *key)
{
    for (int i = 0; i < START_FILES; i++) if (!strncmp(key, start_keys[i], 5)) return i;
    return -1;
}

const char *record_bad(int had, const char *id)
{
    char path[256];
    record_path(id, path, sizeof path);
    return fail(had == -2 ? "This was installed by a newer version of Alpaca, so this version can't change it" : "The record of the installed version is damaged", path);
}

uint32_t record_lines(const Record *r, uint32_t i, Text *t)
{
    do text_add(t, "%s\n", r->added[i].line); while (++i < r->nadded && r->added[i].what == '+');
    return i;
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

int same_key(const char *key, const char *thing)
{
    const size_t n = strlen(key);
    return same_name(key, thing) || (!strncmp(key, "link ", 5) && !strncmp(key, thing, n) && thing[n] == '\t');
}
int record_choice(const Record *r, const char *thing)
{
    for (uint32_t i = 0; i < r->nchoices; i++) if (r->choices[i].what != 'x' && same_key(r->choices[i].key, thing)) return (int)i;
    return -1;
}
int record_shared(const Record *r, const char *name)
{
    for (uint32_t i = 0; i < r->nshared + r->nfound; i++)
        if (same_name((i < r->nshared ? r->shared[i] : r->found[i - r->nshared]) + 65, name)) return (int)i;
    return -1;
}

int record_move(Record *r, const char *to)
{
    size_t old = strlen(r->drawer), room = strlen(to) + 1;
    for (uint32_t i = 0; i < r->ndrawers; i++) room += strlen(r->drawers[i]) + strlen(to) + 2;
    char *s = malloc(room), part[PATHLEN];
    if (!s) return 0;
    const char *was = r->drawer;
    r->moved = s;
    r->drawer = strcpy(s, to);
    s += strlen(s) + 1;
    for (uint32_t i = 0; i < r->ndrawers; i++) {                 /* those around it stay as they are */
        const char *d = r->drawers[i];
        if (strlen(d) < old || (d[old] && d[old] != '/') || strlcpy(part, d, old + 1 < sizeof part ? old + 1 : sizeof part) < old || !same_name(part, was)) continue;
        sprintf(s, "%s%s", to, d + old);
        r->drawers[i] = s;
        s += strlen(s) + 1;
    }
    return 1;
}

void record_free(Record *r)
{
    free(r->text); free(r->moved); free(r->files); free(r->drawers); free(r->parts); free(r->assigns); free(r->shared); free(r->found); free(r->values); free(r->settings); free(r->entries); free(r->owns); free(r->choices); free(r->added); free(r->copied);
    memset(r, 0, sizeof *r);
}

void record_start(Text *t, const char *name, const char *version, const char *drawer)
{
    text_add(t, FIRST "\nname %s\nversion %s\ndrawer %s\n", name, version, drawer);
}

static int record_state;                                         /* of the one that record_each hands over */
int record_each(void (*use)(const char *, const Record *))
{
    int n = 0;
    struct ExamineData *x;
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, RECORDS, TAG_DONE);
    while (d && (x = IDOS->ExamineDir(d))) {
        Record r;
        if (strncmp(x->Name, "alpaca-old-", 11) == 0) continue;
        n++;
        if (!use) continue;
        record_state = record_read(x->Name, &r);
        use(x->Name, record_state == 1 ? &r : NULL);
        record_free(&r);
    }
    if (d) IDOS->ReleaseDirContext(d);
    return n;
}
static void list_one(const char *id, const Record *r)
{
    if (r) printf("%-30s %s %s: %s\n", id, r->name, r->version, r->drawer);
    else printf("%-30s (%s)\n", id, translate(record_state == -2 ? "installed by a newer version of Alpaca" : "its record is damaged"));
}
void record_list(void) { if (!record_each(list_one)) puts(translate("Alpaca has installed nothing.")); }
static int need_alpaca;
static void count_one(const char *id, const Record *r) { (void)id; need_alpaca += !r || !r->by_hand; }
int record_count(void) { need_alpaca = 0; record_each(count_one); return need_alpaca; }
/* Only if its disk is there: otherwise the drawer may be on a disk that isn't in the drive. */
int record_gone(const Record *r)
{
    char v[256];
    int gone = r->by_hand && !look(r->drawer, NULL) && volume_of(r->drawer, v, sizeof v) && look(v, NULL) != NOTHING;
    IDOS->SetIoErr(0);
    return gone;
}

int version_compare(const char *a, const char *b)
{
    unsigned long x[3] = {0}, y[3] = {0};
    sscanf(a, "%lu.%lu.%lu", &x[0], &x[1], &x[2]);
    sscanf(b, "%lu.%lu.%lu", &y[0], &y[1], &y[2]);
    for (int i = 0; i < 3; i++) if (x[i] != y[i]) return x[i] > y[i] ? 1 : -1;
    return 0;
}
