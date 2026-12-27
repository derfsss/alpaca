#include "download.h"
#include "actions.h"
#include "fetching.h"
#include "language.h"
#include "record.h"
#include <exec/memory.h>
#include <interfaces/xadmaster.h>
#include <libraries/xadmaster.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char *at = DOWNLOADS;                               /* or on the disk */
static char program[64];
static const char OTHER_FILE[] = "The server has another file than the one that this installer expects, so it was not used";

/* The second text of DO_FETCH: lines with the address, the checksum, the size, the name in the archive or "", and the target. */
typedef struct { char address[600], sha[65], file[256], to[256], server[80]; uint32_t size; } Source;
static uint8_t *here;                                            /* for each action: its file was downloaded */

static int source_of(const Action *a, Source *s)
{
    char size[16], *part[] = {s->address, s->sha, size, s->file, s->to};
    const size_t room[] = {sizeof s->address, sizeof s->sha, sizeof size, sizeof s->file, sizeof s->to};
    const char *b = a->b;
    for (int i = 0; i < 5; i++) {
        size_t n = strcspn(b, "\n");
        if (n >= room[i] || (i < 4 && !b[n])) return 0;
        memcpy(part[i], b, n); part[i][n] = 0;
        b += n + (b[n] != 0);
    }
    uint8_t sha[32];
    const char *host = strstr(s->address, "://");
    s->size = strtoul(size, NULL, 10);
    /* It goes into a command, so nothing in it may have a meaning there. */
    if (!host || strncmp(s->address, "http", 4) || strpbrk(s->address, "\"*' \t`$;<>|") || !unhex(s->sha, sha) || !s->size || !*s->to) return 0;
    snprintf(s->server, sizeof s->server, "%.*s", (int)strcspn(host + 3, "/?#"), host + 3);
    return 1;
}

static void archive_path(const Source *s, char *out, size_t size) { snprintf(out, size, "%s/%.16s", at, s->sha); }
/* What is installed: a file from the archive, or the download itself. */
static void file_path(const Source *s, uint32_t i, char *out, size_t size)
{
    if (*s->file) snprintf(out, size, "%s/file%lu", at, (unsigned long)i); else archive_path(s, out, size);
}

static int is_missing(const Package *p, const char *name)
{
    Text t = {0};
    char want[300];
    missing_files(p, &t, 1);
    snprintf(want, sizeof want, "l%s\n", name);
    const char *found = t.s ? strstr(t.s, want) : NULL;
    int r = found && (found == t.s || found[-1] == '\n');
    text_free(&t);
    return r;
}

int downloaded(const Package *p, const char *name)
{
    for (uint32_t i = 0; here && i < p->nactions; i++) if (p->actions[i].kind == DO_FETCH && here[i] && same_name(p->actions[i].a, name)) return 1;
    return 0;
}

int download_offer(const Package *p, Text *t)
{
    static Source s;
    int n = 0;
    for (uint32_t i = 0; i < p->nactions; i++) {
        if (p->actions[i].kind != DO_FETCH || !source_of(&p->actions[i], &s) || !is_missing(p, p->actions[i].a)) continue;
        char line[400];
        snprintf(line, sizeof line, tr("%.200s: %lu KB from %.80s"), p->actions[i].a, (unsigned long)(s.size + 1023) >> 10, s.server);
        if (t) text_add(t, "l%s\n", line);
        n++;
    }
    return n;
}

static const char *put_program(Package *p)
{
    if (look(program, NULL)) return NULL;
    uint32_t n = 0;
    while (n < p->nresources && p->resources[n].kind != RESOURCE_FETCHER) n++;
    uint8_t *b = n < p->nresources ? package_resource(p, n) : NULL;
    if (!b) return NO_MEMORY;
    BPTR fh = IDOS->Open(program, MODE_NEWFILE);
    int32 size = (int32)p->resources[n].size;
    int ok = fh && IDOS->Write(fh, b, size) == size;
    if (fh) ok = IDOS->Close(fh) && ok;
    free(b);
    return ok ? NULL : fail("Could not write", program);
}

/* Runs the downloader, which is a program of its own, and looks after the user meanwhile. */
static const char *fetch(const Source *s, const char *to)
{
    static char line[1000], why[900];
    Fetching *f = IExec->AllocVecTags(sizeof *f, AVT_Type, MEMF_SHARED, AVT_ClearWithValue, 0, TAG_DONE);
    if (!f) return NO_MEMORY;
    f->magic = FETCHING;
    snprintf(line, sizeof line, "%s \"%s\" %s %lu %lx", program, s->address, to, (unsigned long)s->size, (unsigned long)f);
    log_line(s->address);
    BPTR in = IDOS->Open("NIL:", MODE_OLDFILE), out = IDOS->Open("NIL:", MODE_NEWFILE);
    if (!in || !out || IDOS->SystemTags(line, SYS_Input, in, SYS_Output, out, SYS_Asynch, TRUE, NP_StackSize, 262144, TAG_DONE) == -1) {
        if (in) IDOS->Close(in);
        if (out) IDOS->Close(out);
        IExec->FreeVec(f);
        return fail("The download failed", s->address);
    }
    uint32_t beat = 0, quiet = 0;
    while (!f->done && quiet < 60 * 10) {                        /* a minute without a sign of life: it has crashed */
        progress("Downloading the missing files", f->now, s->size);
        if (stopped()) f->cancel = 1;
        IDOS->Delay(5);
        quiet = f->beat == beat ? quiet + 1 : 0;
        beat = f->beat;
    }
    int result = f->done ? f->result : FETCH_FAILED;
    strlcpy(line, f->done ? f->text : "?", sizeof line);
    if (f->done) IExec->FreeVec(f);                              /* otherwise it may still write there */
    log_line(line);
    IDOS->SetIoErr(0);
    switch (result) {
    case FETCH_OK: return NULL;
    case FETCH_CANCELLED: return STOPPED;
    case FETCH_NO_SERVER: return fail("This server can't be reached. Is this Amiga connected to the internet?", s->server);
    case FETCH_GONE: return fail("The server doesn't have this file any more", s->address);
    case FETCH_BROKEN: return fail("The connection was interrupted. Please try again", s->server);
    case FETCH_OTHER_FILE: return fail(OTHER_FILE, s->address);
    case FETCH_DISK: return fail("Could not write", to);
    }
    snprintf(why, sizeof why, "%s\n%.200s", s->address, line);
    return fail("The download failed", why);
}

/* Is this exactly the file that the author of the package meant? */
static int is_right(const Source *s, const char *path)
{
    uint8_t want[32], got[32];
    return look(path, NULL) == IS_FILE && unhex(s->sha, want) && hash_file(path, got) && !memcmp(want, got, 32);
}

/* Takes one file out of an archive. xadmaster.library is part of AmigaOS, but only this needs it. */
static const char *unpack(const char *archive, const char *name, const char *to)
{
    struct Library *l = IExec->OpenLibrary("xadmaster.library", 12);
    struct XadMasterIFace *x = l ? (struct XadMasterIFace *)IExec->GetInterface(l, "main", 1, NULL) : NULL;
    struct xadArchiveInfo *ai = x ? x->xadAllocObjectA(XADOBJ_ARCHIVEINFO, NULL) : NULL;
    int found = 0;
    xadERROR e = -1;
    if (ai && !(e = x->xadGetInfo(ai, XAD_INFILENAME, archive, TAG_DONE))) {
        for (struct xadFileInfo *f = ai->xai_FileInfo; f && !found; f = f->xfi_Next) {
            if ((f->xfi_Flags & (XADFIF_DIRECTORY | XADFIF_LINK)) || !same_name(f->xfi_FileName, name)) continue;
            found = 1;
            e = x->xadFileUnArc(ai, XAD_OUTFILENAME, to, XAD_ENTRYNUMBER, f->xfi_EntryNumber, XAD_OVERWRITE, TRUE, TAG_DONE);
        }
        x->xadFreeInfo(ai);
    }
    if (ai) x->xadFreeObjectA(ai, NULL);
    if (x) IExec->DropInterface((struct Interface *)x);
    if (l) IExec->CloseLibrary(l);
    IDOS->SetIoErr(0);
    return found && !e && look(to, NULL) == IS_FILE ? NULL : fail("This file could not be unpacked from what was downloaded", name);
}

static const char *get(Package *p, uint32_t i, const Source *s)
{
    char archive[80], file[80], v[16], need[16];
    const char *err = NULL;
    archive_path(s, archive, sizeof archive);
    file_path(s, i, file, sizeof file);
    if (!is_right(s, archive)) {                                 /* two files may come from one archive */
        delete_it(archive);
        IDOS->SetIoErr(0);
        if (!(err = put_program(p)) && !(err = fetch(s, archive)) && !is_right(s, archive)) { IDOS->SetIoErr(0); err = fail(OTHER_FILE, s->address); }
        if (err) { delete_it(archive); IDOS->SetIoErr(0); return err; }
    }
    if (*s->file && (err = unpack(archive, s->file, file))) return err;
    for (uint32_t k = 0; k < p->nactions; k++) {                 /* the author may have named the wrong archive */
        const Action *a = &p->actions[k];
        if (a->kind != DO_LATER || !same_name(a->a, p->actions[i].a)) continue;
        snprintf(need, sizeof need, "%.*s", (int)strcspn(a->b, " "), a->b);
        if (version_compare(need, "0.0") && file_version(file, v) && version_compare(v, need) < 0) return fail("The downloaded file is older than the version that is needed", p->actions[i].a);
    }
    here[i] = 1;
    return NULL;
}

const char *download_all(Package *p)
{
    static Source s;
    const char *err = NULL;
    if (!here && !(here = calloc(p->nactions + 1, 1))) return NO_MEMORY;
    uint64_t need = 64 << 20;                                    /* the download, what is unpacked, the downloader, and some to spare */
    for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_FETCH && source_of(&p->actions[i], &s)) need += 5ULL * s.size;
    at = IExec->AvailMem(MEMF_ANY) > need ? DOWNLOADS : DOWNLOADS_ON_DISK;
    snprintf(program, sizeof program, "%s/fetch", at);
    if (!make_drawer(at)) return fail("Could not make the drawer", at);
    IDOS->SetIoErr(0);
    for (uint32_t i = 0; i < p->nactions && !err; i++)
        if (p->actions[i].kind == DO_FETCH && !here[i] && source_of(&p->actions[i], &s) && is_missing(p, p->actions[i].a)) err = get(p, i, &s);
    return err;
}

const char *download_plan(Package *p)
{
    static Source s;
    char file[80];
    for (uint32_t i = 0, n = p->nactions; here && i < n; i++) {
        if (p->actions[i].kind != DO_FETCH || !here[i] || !source_of(&p->actions[i], &s)) continue;
        file_path(&s, i, file, sizeof file);
        if (!package_add(p, DO_COPY, s.to, file)) return NO_MEMORY;
    }
    return NULL;
}

int is_download(const char *path) { size_t n = strlen(at); return !strncmp(path, at, n) && path[n] == '/'; }
void download_end(void) { free(here); here = NULL; }
