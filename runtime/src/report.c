#include "report.h"
#include <exec/execbase.h>
#include <exec/memory.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>

static void add_version(Text *t, const char *name)
{
    struct Library *l = IExec->OpenLibrary(name, 0);
    if (!l) return;
    text_add(t, "%s %u.%u\n", name, l->lib_Version, l->lib_Revision);
    IExec->CloseLibrary(l);
}

const char *report_write(const Package *p, const Job *job, const char *err)
{
    static char path[200];
    static const char *const libraries[] = {"exec.library", "dos.library", "version.library", "intuition.library", "newlib.library"};
    Text t = {0};
    char v[256];
    snprintf(path, sizeof path, "RAM:%.90s-problem.txt", p->drawer);
    text_add(&t, "Installing %s %s (%s) with Alpaca " VERSION " failed:\n%s\n\nDrawer: %s\n", p->name, p->version, p->id, err, job->drawer);
    if (job->old.version) text_add(&t, "Installed before: %s\n", job->old.version);
    if (volume_of(job->drawer, v, sizeof v)) {
        struct InfoData *id = IDOS->AllocDosObject(DOS_INFODATA, NULL);
        if (id && IDOS->GetDiskInfoTags(GDI_StringNameInput, v, GDI_InfoData, id, TAG_DONE))
            text_add(&t, "Disk: %s type %08lx, %llu MB free\n", v, (unsigned long)id->id_DiskType,
                     ((unsigned long long)(uint32)(id->id_NumBlocks - id->id_NumBlocksUsed) * (uint32)id->id_BytesPerBlock) >> 20);
        if (id) IDOS->FreeDosObject(DOS_INFODATA, id);
    }
    text_add(&t, "Memory: %lu MB, %lu MB free\n", (unsigned long)(IExec->AvailMem(MEMF_TOTAL) >> 20), (unsigned long)(IExec->AvailMem(MEMF_ANY) >> 20));
    for (unsigned i = 0; i < sizeof libraries / sizeof *libraries; i++) add_version(&t, libraries[i]);
    text_add(&t, "\nThe whole log is in " LOGS "/%s.txt. Its last lines:\n%s", p->id, log_text());
    BPTR fh = t.bad ? 0 : IDOS->Open(path, MODE_NEWFILE);
    int ok = fh && IDOS->Write(fh, t.s, (int32)t.len) == (int32)t.len;
    if (fh) IDOS->Close(fh);
    text_free(&t);
    return ok ? path : NULL;
}
