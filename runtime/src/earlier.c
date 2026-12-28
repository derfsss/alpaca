#include "earlier.h"
#include "actions.h"
#include <dos/dosextens.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <utility/hooks.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Does another Alpaca package have this drawer? A pack for this program may. */
static struct { const char *id, *drawer; int taken; } owner;
static void is_owner(const char *id, const Record *r)
{
    if (r && strcmp(id, owner.id) && same_name(r->drawer, owner.drawer) && !(r->home && !strcmp(r->home, owner.id))) owner.taken = 1;
}

int earlier_in(const Package *p, const char *drawer, char version[16])
{
    static char path[PATHLEN];
    int n = 0;
    version[0] = 0;
    for (uint32_t i = 0; i < p->nactions; i++) {
        if (p->actions[i].kind != DO_EARLIER) continue;
        if (strlcpy(path, drawer, sizeof path) >= sizeof path || !IDOS->AddPart(path, p->actions[i].a, sizeof path) || look(path, NULL) != IS_FILE) { IDOS->SetIoErr(0); return 0; }
        if (!n++) file_version(path, version);
    }
    IDOS->SetIoErr(0);
    if (!n) return 0;
    owner.id = p->id; owner.drawer = drawer; owner.taken = 0;
    record_each(is_owner);
    IDOS->SetIoErr(0);
    return !owner.taken;
}

const char *earlier_ours(const Package *p)
{
    for (uint32_t i = 0; i < p->nactions; i++) if (p->actions[i].kind == DO_EARLIER) return p->actions[i].b;     /* the first is the program */
    return "";
}
int earlier_is_newer(const Package *p, const char *version) { return *version && *earlier_ours(p) && version_compare(version, earlier_ours(p)) > 0; }

/* Where APPDIR: says that the program "tools/x" is, without "tools/x". It must not be loaded for that, not even by the command
   Version, because then APPDIR: would only know this one from now on. */
static int appdir(const char *program, char *out)
{
    char name[300];
    snprintf(name, sizeof name, "APPDIR:%.250s", IDOS->FilePart(program));
    BPTR l = IDOS->Lock(name, SHARED_LOCK);
    int ok = l && IDOS->NameFromLock(l, out, PATHLEN);
    if (l) IDOS->UnLock(l);
    IDOS->SetIoErr(0);
    size_t n = strlen(out), k = strlen(program);
    if (!ok || n <= k + 1 || !same_name(out + n - k, program) || (out[n - k - 1] != '/' && out[n - k - 1] != ':')) return 0;
    out[n - k - (out[n - k - 1] == '/')] = 0;
    return 1;
}

int earlier_find(const Package *p, Found found[MOST_FOUND])
{
    static const char *const places[] = {"Work:", "SYS:", "SYS:Utilities"};
    static char at[PATHLEN], full[PATHLEN];
    const char *program = NULL;
    int n = 0;
    for (uint32_t i = 0; i < p->nactions && !program; i++) if (p->actions[i].kind == DO_EARLIER) program = p->actions[i].a;
    for (int k = -1; program && n < MOST_FOUND && k < (int)(sizeof places / sizeof *places); k++) {
        int twice = 0;
        at[0] = 0;
        if (k < 0) { if (!appdir(program, at)) continue; }
        else if (strlcpy(at, places[k], sizeof at) >= sizeof at || !IDOS->AddPart(at, p->drawer, sizeof at)) continue;
        if (look(at, NULL) != IS_DRAWER || !full_path(at, full, sizeof full)) continue;
        for (int i = 0; i < n && !twice; i++) twice = same_name(found[i].drawer, full);
        if (twice || !earlier_in(p, full, found[n].version)) continue;
        strlcpy(found[n++].drawer, full, PATHLEN);
    }
    IDOS->SetIoErr(0);
    return n;
}

/* Icons and texts may be different, so only the others count. A few are enough, because hashing a large game takes long. */
static int counts(const Had *f) { size_t n = strlen(f->name); return !f->written && !strpbrk(f->name, ":{") && !(n > 5 && same_name(f->name + n - 5, ".info")); }
int moved_in(const Record *r, const char *drawer)
{
    static char path[PATHLEN];
    uint8_t sha[32];
    int seen = 0, same = 0;
    if (look(drawer, NULL) != IS_DRAWER) { IDOS->SetIoErr(0); return 0; }
    for (uint32_t i = 0; i < r->nfiles && seen < 8; i++) {
        if (!counts(&r->files[i])) continue;
        seen++;
        if (strlcpy(path, drawer, sizeof path) < sizeof path && IDOS->AddPart(path, r->files[i].name, sizeof path) && look(path, NULL) == IS_FILE && hash_file(path, sha)) same += !memcmp(sha, r->files[i].sha, 32);
    }
    IDOS->SetIoErr(0);
    return same * 2 > seen;
}
int moved_find(const Record *r, char drawer[PATHLEN])
{
    for (uint32_t i = 0, tried = 0; i < r->nfiles && tried < 50; i++) {     /* any of its programs, which have no dot in their name */
        if (!counts(&r->files[i]) || strchr(IDOS->FilePart(r->files[i].name), '.')) continue;
        tried++;
        if (appdir(r->files[i].name, drawer) && !same_name(drawer, r->drawer) && moved_in(r, drawer)) return 1;
    }
    drawer[0] = 0;
    return 0;
}

/* ---- running programs ---- */

/* A process has the name of its program if Workbench started it. In a Shell, the program is the command it runs now. */
typedef struct { const Paths *files; struct { char name[108]; BPTR home; } seen[32]; int n; struct Process *me; } Scan;
static int is_one(const Paths *files, const char *name)
{
    for (uint32_t i = 0; i < files->n; i++) if (same_name(IDOS->FilePart(files->paths[i]), name)) return 1;
    return 0;
}
static int32 scan_one(struct Hook *h, APTR data, struct Process *pr)
{
    Scan *s = data;
    char name[256];
    (void)h;
    if (pr == s->me || !pr->pr_ProgramDir || s->n == 32) return 0;
    strlcpy(name, pr->pr_Task.tc_Node.ln_Name ? pr->pr_Task.tc_Node.ln_Name : "", sizeof name);
    const struct CommandLineInterface *cli = BADDR(pr->pr_CLI);
    const uint8_t *command = cli && cli->cli_Module ? BADDR(cli->cli_CommandName) : NULL;
    if (command && *command) { memcpy(name, command + 1, *command); name[*command] = 0; }
    const char *file = IDOS->FilePart(name);
    if (!*file || !is_one(s->files, file)) return 0;
    strlcpy(s->seen[s->n].name, file, sizeof s->seen[0].name);
    if ((s->seen[s->n].home = IDOS->DupLock(pr->pr_ProgramDir))) s->n++;
    return 0;
}
int running(const Paths *files, Text *names)
{
    static char path[PATHLEN];
    Scan *s = calloc(1, sizeof *s);
    struct Hook hook = {.h_Entry = (HOOKFUNC)scan_one};
    int n = 0;
    if (!s) return 0;
    s->files = files;
    s->me = (struct Process *)IExec->FindTask(NULL);
    IDOS->ProcessScan(&hook, s, 0);
    for (int i = 0; i < s->n; i++) {
        int ours = 0;
        if (IDOS->NameFromLock(s->seen[i].home, path, sizeof path) && IDOS->AddPart(path, s->seen[i].name, sizeof path))
            for (uint32_t k = 0; k < files->n && !ours; k++) ours = same_name(files->paths[k], path);
        for (int k = 0; k < i && ours; k++) if (same_name(s->seen[k].name, s->seen[i].name)) ours = 0;     /* started twice */
        if (ours) text_add(names, "%s%s", n++ ? ", " : "", s->seen[i].name);
        IDOS->UnLock(s->seen[i].home);
    }
    free(s);
    IDOS->SetIoErr(0);
    return n;
}
