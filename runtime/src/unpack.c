#include "unpack.h"
#include "sha256.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PATH_MAX_ 2048
static char message[PATH_MAX_ + 200];

static const char *fail(const char *what, const char *path)
{
    char why[128] = "";
    LONG e = IDOS->IoErr();
    if (e) { strlcpy(why, " (", sizeof why); IDOS->Fault(e, NULL, why + 2, sizeof why - 3); strlcat(why, ")", sizeof why); }
    snprintf(message, sizeof message, "%s: %s%s", what, path, why);
    return message;
}

static int exists(const char *path)
{
    BPTR l = IDOS->Lock(path, SHARED_LOCK);
    if (l) IDOS->UnLock(l);
    return l || IDOS->IoErr() == ERROR_OBJECT_IN_USE;
}

static const char *make_drawer(const char *path)
{
    if (exists(path)) return NULL;
    BPTR l = IDOS->CreateDirTree(path);
    if (!l) return fail("Could not make the drawer", path);
    IDOS->UnLock(l);
    return NULL;
}

/* Reads the file again and compares it, then sets its details. The bits come last,
   because they may forbid the other changes. */
static const char *finish(const char *path, const File *f, uint8_t *buf, uint32_t size)
{
    Sha256 h;
    uint8_t got[32];
    int32 n;
    BPTR fh = IDOS->Open(path, MODE_OLDFILE);
    if (!fh) return fail("Could not check", path);
    sha256_init(&h);
    while ((n = IDOS->Read(fh, buf, (int32)size)) > 0) sha256_add(&h, buf, (size_t)n);
    IDOS->Close(fh);
    sha256_end(&h, got);
    IDOS->SetIoErr(0);
    if (n < 0 || memcmp(got, f->sha, 32)) return fail("This file was not written correctly", path);

    struct DateStamp ds;
    IDOS->SecondsToDateStamp(f->date, &ds);
    if (*f->comment && !IDOS->SetComment(path, f->comment)) printf("Warning: this disk did not keep the comment of %s\n", path);
    if (!IDOS->SetDate(path, &ds)) printf("Warning: this disk did not keep the date of %s\n", path);
    int kept = IDOS->SetProtection(path, f->protection) != 0;
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, path, TAG_DONE);
    if (!x) return fail("Could not check", path);
    kept = kept && (x->Protection & 0xff) == f->protection;
    IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    if (!kept) printf("Warning: this disk did not keep the protection bits of %s\n", path);
    return NULL;
}

const char *unpack(Package *p, const char *drawer, int quiet)
{
    static char path[PATH_MAX_];
    const char *err = NULL;
    for (uint32_t i = 0; i < p->nfiles; i++) {                   /* look before touching anything */
        strlcpy(path, drawer, sizeof path);
        if (!IDOS->AddPart(path, p->files[i].name, sizeof path)) return "A file name is too long.";
        IDOS->SetIoErr(0);
        if (exists(path)) { IDOS->SetIoErr(0); return fail("This file already exists, so nothing was installed", path); }
    }
    uint8_t *in = malloc(p->largest_packed + 1), *out = malloc(p->largest_size + 1);
    if (!in || !out) { free(in); free(out); return "There is not enough free memory."; }
    err = make_drawer(drawer);

    uint32_t block = 0, used = 0, have = 0;
    for (uint32_t i = 0; !err && i < p->nfiles; i++) {
        const File *f = &p->files[i];
        uint64_t left = f->size;
        strlcpy(path, drawer, sizeof path);
        IDOS->AddPart(path, f->name, sizeof path);
        char *cut = IDOS->PathPart(path), keep = *cut;
        *cut = 0;
        err = make_drawer(path);
        *cut = keep;
        if (err) break;
        BPTR fh = IDOS->Open(path, MODE_NEWFILE);
        if (!fh) { err = fail("Could not make the file", path); break; }
        while (left && !err) {
            if (IDOS->CheckSignal(SIGBREAKF_CTRL_C)) { err = "Stopped."; break; }
            if (used == have) {
                if ((err = package_block(p, block, in, out))) break;
                have = p->blocks[block++].size;
                used = 0;
            }
            uint32_t n = have - used < left ? have - used : (uint32_t)left;
            if (IDOS->Write(fh, out + used, (int32)n) != (int32)n) { err = fail("Could not write", path); break; }
            used += n; left -= n;
        }
        if (!IDOS->Close(fh) && !err) err = fail("Could not write", path);
        if (!err) err = finish(path, f, in, p->largest_packed);
        if (!err && !quiet) printf("%s\n", f->name);
    }
    free(in); free(out);
    return err;
}
