/* AlpacaTrace: starts a command and writes down which files, libraries, classes and shared objects it opens, also when that
   fails. "alpaca check --trace" on the PC compares the list with the package. A tool for developers, for a test Amiga: it
   puts its own functions in front of AmigaOS's, so a fault in it can stop the whole system.
   With WATCH it starts nothing, and notes what every process opens that begins after it, until Ctrl-C. */
#include <proto/dos.h>
#include <proto/elf.h>
#include <proto/exec.h>
#include <proto/intuition.h>
#include <dos/dostags.h>
#include <exec/exectags.h>
#include <exec/interfaces.h>
#include <signal.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char version[] __attribute__((used)) = "$VER: AlpacaTrace " VERSION " (" DATE ")";
static const char stack[] __attribute__((used)) = "$STACK: 65536";

enum { ROOM = 4 << 20, TASKS = 1000, NESTED = 64, NAME = 600 };
static char *log_;                                               /* lines, filled from the front */
static uint32 used, lost, inside;                                /* inside: how many calls are in our functions now */
static volatile int on;
static int watch;
static struct Task *noting[NESTED];                              /* those that are in note() now */
static uint32 before[TASKS], ours[TASKS], myself;                /* process IDs, as addresses are used again: those that ran already, and the command with all it starts */
static int nbefore, nours;

static int is_in(const uint32 *list, int n, uint32 pid) { while (n > 0 && list[n - 1] != pid) n--; return n > 0; }
/* Has the command started this process, directly or not? Call it in Forbid(). */
static int is_ours(const struct Process *p)
{
    if (is_in(ours, nours, p->pr_ProcessID)) return 1;
    if ((p->pr_ParentID != myself && !is_in(ours, nours, p->pr_ParentID)) || nours == TASKS) return 0;
    ours[nours++] = p->pr_ProcessID;
    return 1;
}

/* The start of an entry in note(): 0 if this task isn't ours, or this call comes from note() itself. */
static int begin(void)
{
    struct Task *me = IExec->FindTask(NULL);
    int ok = on, slot = -1;
    if (me->tc_Node.ln_Type != NT_PROCESS) return 0;
    IExec->Forbid();
    if (ok && is_in(before, nbefore, ((struct Process *)me)->pr_ProcessID)) ok = 0;
    for (int i = 0; i < NESTED && ok; i++) { if (noting[i] == me) ok = 0; if (!noting[i] && slot < 0) slot = i; }
    if (ok && slot < 0) { lost++; ok = 0; }
    if (ok) noting[slot] = me;
    IExec->Permit();
    return ok;
}
static void end(void)
{
    struct Task *me = IExec->FindTask(NULL);
    IExec->Forbid();
    for (int i = 0; i < NESTED; i++) if (noting[i] == me) noting[i] = NULL;
    IExec->Permit();
}
static uint32 put(uint32 at, const char *s)                      /* only visible signs, so that each entry stays one line */
{
    for (; *s; s++) log_[at++] = (unsigned char)*s < 32 ? '?' : *s;
    return at;
}
/* Where a file would have been that wasn't found under a name without a volume. */
static void sought(const char *name, char *full, uint32 size)
{
    *full = 0;
    if (!name || !*name || strchr(name, ':')) return;
    if (!IDOS->NameFromLock(IDOS->GetCurrentDir(), full, size) || !IDOS->AddPart(full, name, size)) *full = 0;
}
/* One line: what, "ok" or "no", name as the program gave it, full name if it is known, and who did it if the command
   has not started them: perhaps something else that began meanwhile, perhaps a program that Workbench started for it. */
static void note(const char *what, int ok, const char *name, const char *full)
{
    if (!name) name = "";
    char who[100] = "";
    struct Process *me = (struct Process *)IExec->FindTask(NULL);
    IExec->Forbid();
    int foreign = !is_ours(me);
    IExec->Permit();
    if ((foreign || watch) && (!me->pr_CLI || !IDOS->GetCliProgramName(who, sizeof who) || !*who)) strlcpy(who, me->pr_Task.tc_Node.ln_Name ? me->pr_Task.tc_Node.ln_Name : "?", sizeof who);
    char ids[30] = "";
    if (watch) snprintf(ids, sizeof ids, "%lu\t%lu", (unsigned long)me->pr_ProcessID, (unsigned long)me->pr_ParentID);
    size_t n = strlen(what) + strlen(name) + strlen(full) + strlen(who) + strlen(ids) + 10;
    IExec->Forbid();
    if (used + n > ROOM) lost++;
    else {
        uint32 at = put(used, what);
        log_[at++] = '\t';
        at = put(at, ok ? "ok" : "no"); log_[at++] = '\t';
        at = put(at, name); log_[at++] = '\t';
        at = put(at, full); log_[at++] = '\t';
        at = put(at, who);
        if (watch) { log_[at++] = '\t'; memcpy(log_ + at, ids, strlen(ids)); at += strlen(ids); }
        log_[at++] = '\n';
        used = at;
    }
    IExec->Permit();
}
static void enter(void) { IExec->Forbid(); inside++; IExec->Permit(); }
static void leave(void) { IExec->Forbid(); inside--; IExec->Permit(); }

static BPTR (*old_Open)(struct DOSIFace *, CONST_STRPTR, LONG);
static BPTR (*old_FOpen)(struct DOSIFace *, CONST_STRPTR, LONG, LONG);
static BPTR (*old_Lock)(struct DOSIFace *, CONST_STRPTR, LONG);
static BPTR (*old_LoadSeg)(struct DOSIFace *, CONST_STRPTR);
static struct Library *(*old_OpenLibrary)(struct ExecIFace *, CONST_STRPTR, ULONG);
static LONG (*old_OpenDevice)(struct ExecIFace *, CONST_STRPTR, ULONG, struct IORequest *, ULONG);
static struct ClassLibrary *(*old_OpenClass)(struct IntuitionIFace *, CONST_STRPTR, uint32, Class **);
static APTR (*old_DLOpen)(struct ElfIFace *, Elf32_Handle, CONST_STRPTR, uint32);

static void opened(BPTR f, CONST_STRPTR name, LONG mode)
{
    LONG e = IDOS->IoErr();
    char full[NAME] = "";
    if (begin()) {
        if (f && !IDOS->NameFromFH(f, full, sizeof full)) full[0] = 0;
        if (!f) sought(name, full, sizeof full);
        note(mode == MODE_OLDFILE ? "file" : "write", f != 0, name, full);
        end();
    }
    IDOS->SetIoErr(e);
}
static BPTR my_Open(struct DOSIFace *I, CONST_STRPTR name, LONG mode)
{
    enter();
    BPTR f = old_Open(I, name, mode);
    opened(f, name, mode);
    leave();
    return f;
}
static BPTR my_FOpen(struct DOSIFace *I, CONST_STRPTR name, LONG mode, LONG size)
{
    enter();
    BPTR f = old_FOpen(I, name, mode, size);
    opened(f, name, mode);
    leave();
    return f;
}
static BPTR my_Lock(struct DOSIFace *I, CONST_STRPTR name, LONG type)
{
    enter();
    BPTR l = old_Lock(I, name, type);
    LONG e = IDOS->IoErr();
    if (begin()) {
        char full[NAME] = "";
        if (l && !IDOS->NameFromLock(l, full, sizeof full)) full[0] = 0;
        if (!l) sought(name, full, sizeof full);
        note("lock", l != 0, name, full);
        end();
    }
    IDOS->SetIoErr(e);
    leave();
    return l;
}
static BPTR my_LoadSeg(struct DOSIFace *I, CONST_STRPTR name)
{
    enter();
    BPTR s = old_LoadSeg(I, name);
    LONG e = IDOS->IoErr();
    if (begin()) {
        char full[NAME] = "";
        BPTR l = s ? old_Lock(IDOS, name, SHARED_LOCK) : 0;
        if (l && !IDOS->NameFromLock(l, full, sizeof full)) full[0] = 0;
        if (l) IDOS->UnLock(l);
        if (!s) sought(name, full, sizeof full);
        note("program", s != 0, name, full);
        end();
    }
    IDOS->SetIoErr(e);
    leave();
    return s;
}
static struct Library *my_OpenLibrary(struct ExecIFace *I, CONST_STRPTR name, ULONG v)
{
    enter();
    struct Library *b = old_OpenLibrary(I, name, v);
    if (begin()) { note("library", b != NULL, name, ""); end(); }
    leave();
    return b;
}
static LONG my_OpenDevice(struct ExecIFace *I, CONST_STRPTR name, ULONG unit, struct IORequest *io, ULONG flags)
{
    enter();
    LONG err = old_OpenDevice(I, name, unit, io, flags);
    if (begin()) { note("device", !err, name, ""); end(); }
    leave();
    return err;
}
static struct ClassLibrary *my_OpenClass(struct IntuitionIFace *I, CONST_STRPTR name, uint32 v, Class **c)
{
    enter();
    struct ClassLibrary *b = old_OpenClass(I, name, v, c);
    if (begin()) { note("class", b != NULL, name, ""); end(); }
    leave();
    return b;
}
static APTR my_DLOpen(struct ElfIFace *I, Elf32_Handle h, CONST_STRPTR name, uint32 flags)
{
    enter();
    APTR p = old_DLOpen(I, h, name, flags);
    if (name && begin()) { note("object", p != NULL, name, ""); end(); }
    leave();
    return p;
}

static struct { struct Interface **of; LONG at; APTR ours, *old; const char *name; int set; } calls[] = {
#define DOS(f) {(struct Interface **)&IDOS, offsetof(struct DOSIFace, f), my_##f, (APTR *)&old_##f, #f, 0}
    DOS(Open), DOS(FOpen), DOS(Lock), DOS(LoadSeg),
    {(struct Interface **)&IIntuition, offsetof(struct IntuitionIFace, OpenClass), my_OpenClass, (APTR *)&old_OpenClass, "OpenClass", 0},
    {(struct Interface **)&IElf, offsetof(struct ElfIFace, DLOpen), my_DLOpen, (APTR *)&old_DLOpen, "DLOpen", 0},
    {(struct Interface **)&IExec, offsetof(struct ExecIFace, OpenDevice), my_OpenDevice, (APTR *)&old_OpenDevice, "OpenDevice", 0},
    {(struct Interface **)&IExec, offsetof(struct ExecIFace, OpenLibrary), my_OpenLibrary, (APTR *)&old_OpenLibrary, "OpenLibrary", 0},
};
enum { CALLS = sizeof calls / sizeof *calls };
static APTR current(int i) { return *(APTR *)((char *)*calls[i].of + calls[i].at); }

/* Puts AmigaOS's functions back. 0 if somebody else has put theirs in front of ours meanwhile. */
static int restore(void)
{
    int ok = 1;
    IExec->Forbid();
    for (int i = 0; i < CALLS; i++) if (calls[i].set && current(i) != calls[i].ours) ok = 0;
    for (int i = 0; i < CALLS && ok; i++) if (calls[i].set) { IExec->SetMethod(*calls[i].of, calls[i].at, *calls[i].old); calls[i].set = 0; }
    IExec->Permit();
    return ok;
}
static int replace(void)
{
    for (int i = 0; i < CALLS; i++) {
        IExec->Forbid();
        *calls[i].old = current(i);                              /* before ours can be called */
        APTR old = IExec->SetMethod(*calls[i].of, calls[i].at, calls[i].ours);
        calls[i].set = old != NULL;
        IExec->Permit();
        if (!old || current(i) != calls[i].ours) { printf("AmigaOS doesn't let me watch %s.\n", calls[i].name); return 0; }
    }
    return 1;
}
static int32 remember(struct Hook *h, APTR data, struct Process *p)
{
    (void)h; (void)data;
    if (nbefore < TASKS) before[nbefore] = p->pr_ProcessID;
    nbefore++;
    return 0;
}
static int32 stop_it(struct Hook *h, APTR pid, struct Process *p)
{
    (void)h;
    if (p->pr_ProcessID != (uint32)pid) return 0;
    IExec->Signal(&p->pr_Task, SIGBREAKF_CTRL_C);
    return 1;
}
static int32 is_it(struct Hook *h, APTR pid, struct Process *p)
{
    (void)h;
    return p->pr_ProcessID == (uint32)pid;
}
/* Ctrl-C goes on to the command. Nothing tells us when a crashed program has been removed, so we look. */
static void wait_for(uint32 pid)
{
    struct Hook h = {.h_Entry = (HOOKFUNC)is_it};
    for (;; IDOS->Delay(5)) {
        IExec->Forbid();
        int there = IDOS->ProcessScan(&h, (APTR)pid, 0) != 0;
        IExec->Permit();
        if (!there) return;
        if (IExec->SetSignal(0, SIGBREAKF_CTRL_C) & SIGBREAKF_CTRL_C) IDOS->ProcessScan(&(struct Hook){.h_Entry = (HOOKFUNC)stop_it}, (APTR)pid, 0);
    }
}

int main(void)
{
    enum { TO, WAIT, WATCH, COMMAND, ARGS };
    LONG a[ARGS] = {0};
    char program[NAME] = "", word[NAME], home[NAME] = "";
    int rc = RETURN_FAIL;
    signal(SIGINT, SIG_IGN);                                     /* Ctrl-C is for the command */
    struct RDArgs *rd = IDOS->ReadArgs("TO/K/A,WAIT/K/N,WATCH/S,COMMAND/F", a, NULL);
    if (!rd) { IDOS->PrintFault(IDOS->IoErr(), "AlpacaTrace"); return RETURN_FAIL; }
    watch = a[WATCH] != 0;
    if (watch == (a[COMMAND] != 0) || (watch && a[WAIT])) {
        puts("Write either a command to start, or WATCH.");
        IDOS->FreeArgs(rd);
        return RETURN_FAIL;
    }
    const char *c = watch ? "SYS:" : (const char *)a[COMMAND], sign = *c == '"' ? '"' : ' ';
    c += *c == '"';
    strlcpy(word, c, sizeof word);
    word[strcspn(word, sign == '"' ? "\"" : " ")] = 0;
    BPTR l = IDOS->Lock(word, SHARED_LOCK);
    if (l) { IDOS->NameFromLock(l, program, sizeof program); IDOS->UnLock(l); }
    else {
        printf("%s: write the complete name of the program, please.\n", word);
        IDOS->FreeArgs(rd);
        return RETURN_FAIL;
    }
    if ((l = IDOS->Lock("SYS:", SHARED_LOCK))) { IDOS->NameFromLock(l, home, sizeof home); IDOS->UnLock(l); }
    struct Hook h = {.h_Entry = (HOOKFUNC)remember};
    myself = IDOS->GetPID(NULL, GPID_PROCESS);
    log_ = IExec->AllocVecTags(ROOM, AVT_Type, MEMF_SHARED, TAG_DONE);
    BPTR in = IDOS->Open("NIL:", MODE_OLDFILE);
    IExec->Forbid();
    IDOS->ProcessScan(&h, NULL, 0);
    IExec->Permit();
    if (!log_) puts("There is not enough memory.");
    else if (nbefore > TASKS) puts("Too many programs are running.");
    else if (replace()) {
        on = 1;
        if (watch) {
            puts("AlpacaTrace watches");
            fflush(stdout);
            /* Not for ever: nobody may be left to stop it. */
            for (uint32 i = 0; i < 24 * 60 * 60 * 5 && !(IExec->SetSignal(0, SIGBREAKF_CTRL_C) & SIGBREAKF_CTRL_C); i++) IDOS->Delay(10);
            on = 0;
            rc = RETURN_OK;
        } else {
            BPTR out = IDOS->DupFileHandle(IDOS->Output());
            int started = IDOS->SystemTags((const char *)a[COMMAND], SYS_Input, in, SYS_Output, out, SYS_Asynch, TRUE, TAG_DONE) != -1;
            uint32 pid = (uint32)IDOS->IoErr();
            if (started) { in = 0; wait_for(pid); }                  /* it closes both */
            else if (out) IDOS->Close(out);
            IDOS->Delay(50 * (a[WAIT] ? *(LONG *)a[WAIT] : 1));      /* for what the command started and left running */
            on = 0;
            if (started) rc = RETURN_OK; else puts("The command could not be started.");
        }
    }
    for (int told = 0; !restore(); IDOS->Delay(50)) if (!told++) puts("Another tool that watches AmigaOS is running. End it first, please.");
    if (in) IDOS->Close(in);
    if (rc == RETURN_OK) {
        BPTR f = IDOS->Open((const char *)a[TO], MODE_NEWFILE);
        char t[2 * NAME + 100];
        int n = watch ? snprintf(t, sizeof t, "ALPACA-WATCH 1\nsystem\t%s\nlost\t%lu\n", home, (unsigned long)lost)
            : snprintf(t, sizeof t, "ALPACA-TRACE 1\nstarted\t%s\nsystem\t%s\nlost\t%lu\n", program, home, (unsigned long)lost);
        int ok = f && IDOS->Write(f, t, n) == n && IDOS->Write(f, log_, (int32)used) == (int32)used && IDOS->Write(f, "end\n", 4) == 4;
        if (f) ok = IDOS->Close(f) && ok;
        if (!ok) { printf("Could not write %s\n", (const char *)a[TO]); rc = RETURN_FAIL; }
        else printf("What it opened is in %s\n", (const char *)a[TO]);
    }
    for (int quiet = 0, n = 0; quiet < 3; n++) {                 /* our code has to stay until nobody is in it */
        IDOS->Delay(10);
        quiet = inside ? 0 : quiet + 1;
        if (n == 50) puts("A program crashed or still waits in the middle of opening something, so AlpacaTrace has to stay in memory.\nThe file is complete. Please restart the Amiga.");
    }
    if (log_) IExec->FreeVec(log_);
    IDOS->FreeArgs(rd);
    return rc;
}
