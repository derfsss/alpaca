#include "util.h"
#include "sha256.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <proto/utility.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

const char NO_MEMORY[] = "There is not enough free memory.";
const char STOPPED[] = "Stopped.";

static char log_lines[8192];
static char log_file[200];                                       /* closed after each line: a crash would leave it locked, and perhaps empty */
static void log_write(const char *text, size_t n)
{
    char at[40];
    struct DateStamp d;
    LONG e = IDOS->IoErr();                                      /* fail() still needs it */
    IDOS->DateStamp(&d);
    snprintf(at, sizeof at, "%02ld:%02ld:%02ld ", (long)d.ds_Minute / 60, (long)d.ds_Minute % 60, (long)d.ds_Tick / TICKS_PER_SECOND);
    BPTR fh = IDOS->Open(log_file, MODE_READWRITE);
    if (fh) {
        IDOS->ChangeFilePosition(fh, 0, OFFSET_END);
        IDOS->FWrite(fh, at, 1, 9);
        IDOS->FWrite(fh, text, 1, n);
        IDOS->FWrite(fh, "\n", 1, 1);
        IDOS->Close(fh);
    }
    IDOS->SetIoErr(e);
}
void log_start(const char *name)
{
    char old[210];
    make_drawer(LOGS);
    snprintf(log_file, sizeof log_file, LOGS "/%.100s", name);
    snprintf(old, sizeof old, "%s.old", log_file);
    IDOS->Delete(old);
    IDOS->Rename(log_file, old);
    BPTR fh = IDOS->Open(log_file, MODE_NEWFILE);
    if (fh) { IDOS->Write(fh, log_lines, (int32)strlen(log_lines)); IDOS->Close(fh); }       /* what was said while planning */
    else log_file[0] = 0;
    IDOS->SetIoErr(0);
}
void log_end(void)
{
    log_file[0] = 0;
}
void log_line(const char *text)
{
    size_t have = strlen(log_lines), n = strnlen(text, 500);
    if (*log_file) log_write(text, strlen(text));
    if (have + n + 2 > sizeof log_lines) {                       /* forget the older half, at the end of a line */
        const char *from = strchr(log_lines + sizeof log_lines / 2, '\n');
        from = from ? from + 1 : log_lines + have;
        memmove(log_lines, from, strlen(from) + 1);
        have = strlen(log_lines);
    }
    memcpy(log_lines + have, text, n);
    strcpy(log_lines + have + n, "\n");
}
const char *log_text(void) { return log_lines; }

const char *no_translation(const char *s) { return s; }
const char *(*translate)(const char *) = no_translation;
int before_only;

const char *fail(const char *what, const char *path)
{
    static char message[PATHLEN + 300];
    char why[128] = "";
    LONG e = IDOS->IoErr();
    if (e) IDOS->Fault(e, NULL, why, sizeof why);
    snprintf(message, sizeof message, "%s: %s%s%s%s", translate(what), path, *why ? " (" : "", why, *why ? ")" : "");
    IDOS->SetIoErr(0);
    log_line(message);
    return message;
}

int look(const char *path, uint32_t *protection)
{
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, path, TAG_DONE);
    if (!x) return NOTHING;
    int r = EXD_IS_DIRECTORY(x) ? IS_DRAWER : IS_FILE;
    if (protection) *protection = x->Protection;
    IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    return r;
}

int delete_it(const char *path)
{
    if (IDOS->Delete(path)) return 1;
    if (!look(path, NULL)) return 1;
    IDOS->SetProtection(path, 0);
    return IDOS->Delete(path) != 0;
}

int same_name(const char *a, const char *b) { return IUtility->Stricmp(a, b) == 0; }

int hash_file(const char *path, uint8_t out[32])
{
    enum { SIZE = 256 << 10 };
    uint8_t *buf = malloc(SIZE);
    BPTR fh = buf ? IDOS->Open(path, MODE_OLDFILE) : 0;
    int32 n = -1;
    Sha256 h;
    if (fh) {
        sha256_init(&h);
        while ((n = IDOS->Read(fh, buf, SIZE)) > 0) { sha256_add(&h, buf, (size_t)n); poll_user(); }
        IDOS->Close(fh);
        sha256_end(&h, out);
    }
    free(buf);
    return n == 0;
}

int make_drawer(const char *path)
{
    if (look(path, NULL) == IS_DRAWER) return 1;                 /* CreateDirTree() fails then */
    BPTR l = IDOS->CreateDirTree(path);
    if (l) IDOS->UnLock(l);
    return l != 0;
}

int volume_of(const char *path, char *out, size_t size)
{
    size_t n = strcspn(path, ":");
    if (!path[n] || n + 2 > size) return 0;
    memcpy(out, path, n + 1);
    out[n + 1] = 0;
    return 1;
}

int full_path(const char *path, char *out, int size)
{
    char part[PATHLEN];
    if (!*path || strlcpy(part, path, sizeof part) >= sizeof part) return 0;
    size_t n = strlen(part);
    while (n > 1 && part[n - 1] == '/' && part[n - 2] != '/' && part[n - 2] != ':') part[--n] = 0;
    BPTR l = IDOS->Lock(part, SHARED_LOCK);
    if (l) {
        int ok = IDOS->NameFromLock(l, out, size) != 0;
        IDOS->UnLock(l);
        return ok;
    }
    const char *name = IDOS->FilePart(part);
    if (!*name) return 0;                                        /* a volume that isn't there */
    char last[256];
    if (strlcpy(last, name, sizeof last) >= sizeof last) return 0;
    *IDOS->PathPart(part) = 0;
    return full_path(part, out, size) && IDOS->AddPart(out, last, size);
}

void tell_nobody(const char *t) { (void)t; }
void progress_nobody(const char *w, uint64_t d, uint64_t t) { (void)w; (void)d; (void)t; }
int poll_nobody(void) { return 0; }
void (*say)(const char *) = tell_nobody;
void (*progress)(const char *, uint64_t, uint64_t) = progress_nobody;
int (*poll_user)(void) = poll_nobody;

int stopped(void) { return poll_user() || IDOS->CheckSignal(SIGBREAKF_CTRL_C) != 0; }

void tell(const char *format, ...)
{
    static char line[PATHLEN + 300];
    va_list a;
    va_start(a, format);
    vsnprintf(line, sizeof line, translate(format), a);
    va_end(a);
    log_line(line);
    say(line);
}

void text_add(Text *t, const char *format, ...)
{
    va_list a;
    if (t->bad) return;
    va_start(a, format);
    int n = vsnprintf(NULL, 0, format, a);
    va_end(a);
    if (n < 0) { t->bad = 1; return; }
    if (t->len + n + 1 > t->room) {
        size_t room = (t->len + n + 1) * 2;
        char *s = realloc(t->s, room);
        if (!s) { t->bad = 1; return; }
        t->s = s; t->room = room;
    }
    va_start(a, format);
    vsnprintf(t->s + t->len, n + 1, format, a);
    va_end(a);
    t->len += n;
}

void text_free(Text *t) { free(t->s); memset(t, 0, sizeof *t); }

void hex(const uint8_t sha[32], char out[65])
{
    for (int i = 0; i < 32; i++) snprintf(out + 2 * i, 3, "%02x", sha[i]);
}

int unhex(const char *s, uint8_t sha[32])
{
    for (int i = 0; i < 64; i++) {
        const char *d = "0123456789abcdef", *p = s[i] ? strchr(d, s[i]) : NULL;
        if (!p) return 0;
        sha[i / 2] = (uint8_t)(sha[i / 2] << 4 | (p - d));
    }
    return 1;
}

static void seal(const char *s, size_t n, char out[65])
{
    Sha256 h;
    uint8_t sha[32];
    sha256_init(&h); sha256_add(&h, s, n); sha256_end(&h, sha);
    hex(sha, out);
}

const char *sealed_write(const char *path, Text *t)
{
    char end[65] = "";
    if (!t->bad) seal(t->s, t->len, end);
    text_add(t, "end %s\n", end);
    if (t->bad) return NO_MEMORY;
    BPTR fh = IDOS->Open(path, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", path);
    int ok = IDOS->Write(fh, t->s, (int32)t->len) == (int32)t->len;
    ok = IDOS->Close(fh) && ok;
    return ok ? NULL : fail("Could not write", path);
}

char *sealed_read(const char *path, const char *first, int *unfinished)
{
    *unfinished = 0;
    BPTR fh = IDOS->Open(path, MODE_OLDFILE);
    if (!fh) return NULL;
    int64 n = IDOS->GetFileSize(fh);
    char *s = n >= 69 && n < (64 << 20) ? malloc((size_t)n + 1) : NULL, want[65];
    int ok = s && IDOS->Read(fh, s, (int32)n) == (int32)n;
    IDOS->Close(fh);
    if (n >= 0 && n < 69) *unfinished = 1;
    size_t k = strlen(first), same = strcspn(first, "0123456789");
    if (ok) {
        s[n] = 0;
        seal(s, (size_t)n - 69, want);
        ok = !memcmp(s + n - 69, "end ", 4) && !memcmp(s + n - 65, want, 64);
        *unfinished = !ok;
        if (ok && (strncmp(s, first, k) || s[k] != '\n')) { ok = 0; if (!strncmp(s, first, same)) *unfinished = WRITTEN_BY_NEWER; }
    }
    if (!ok) { free(s); return NULL; }
    s[n - 69] = 0;
    memmove(s, s + k + 1, (size_t)n - 69 - k);
    return s;
}

int flush_volume(const char *name)
{
#ifdef ALPACA_NO_FLUSH                                           /* to show that the power cut test notices it */
    (void)name;
    return 1;
#else
    if (IDOS->FlushVolume(name)) return 1;
    if (IDOS->IoErr() != ERROR_ACTION_NOT_KNOWN) return 0;       /* a file system that has nothing to flush */
    IDOS->SetIoErr(0);
    return 1;
#endif
}

/* What was downloaded is only needed until it is installed. After a crash the next Alpaca finds the rest of it here. */
static void clean_downloads(const char *drawer)
{
    if (look(drawer, NULL) == IS_DRAWER) {
        struct ExamineData *x;
        Text names = {0};
        APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, drawer, TAG_DONE);
        while (d && (x = IDOS->ExamineDir(d))) text_add(&names, "%s/%s\n", drawer, x->Name);
        if (d) IDOS->ReleaseDirContext(d);
        for (char *n = names.bad ? NULL : names.s, *end; n && (end = strchr(n, '\n')); n = end + 1) {
            *end = 0;
            for (int i = 0; i < 20 && !delete_it(n); i++) IDOS->Delay(5);      /* the downloader may be just about to end */
        }
        text_free(&names);
        IDOS->Delete(drawer);
    }
    IDOS->SetIoErr(0);
}

static BPTR home;
int lock_home(void)
{
    for (int i = 0; i < 2 && !home; i++) {                       /* the last Alpaca may just be deleting the empty drawer */
        make_drawer(HOME);
        home = IDOS->Open(HOME "/busy", MODE_NEWFILE);           /* nobody else can open it now */
    }
    if (home) { clean_downloads(DOWNLOADS); clean_downloads(DOWNLOADS_ON_DISK); }
    return home != 0;
}
void unlock_home(void)
{
    if (!home) return;
    clean_downloads(DOWNLOADS); clean_downloads(DOWNLOADS_ON_DISK);
    IDOS->Close(home);
    home = 0;
    IDOS->Delete(HOME "/busy");
    IDOS->Delete(JOURNALS);                                      /* these fail unless they are empty */
    IDOS->Delete(RECORDS);
    IDOS->Delete(LOGS);
    IDOS->Delete(HOME);
}

#ifdef ALPACA_TEST
/* setenv ALPACA_TEST "fail 5", "crash 5" or "pause 5": what to do at the fifth step. Or two: "fail 5 crash 9".
   "pause 5 Test:" first puts everything on that volume onto the disk, as the file system itself may do at any moment. */
int test_steps;
int step(const char *where)
{
    char v[64] = "", what[16] = "", what2[16] = "";
    int at = 0, at2 = 0;
    test_steps++;
    if (IDOS->GetVar("ALPACA_TEST", v, sizeof v, 0) <= 0 || sscanf(v, "%15s %d %15s %d", what, &at, what2, &at2) < 2) return 0;
    if (at2 == test_steps) { strlcpy(what, what2, sizeof what); at = at2; }
    if (at != test_steps) return 0;
    printf("TEST: %s at step %d, %s\n", what, at, where);
    fflush(stdout);
    if (*what == 'f') return 1;
    if (*what == 'p') {
        if (*what2) IDOS->FlushVolume(what2);
        IExec->DebugPrintF("alpaca-test: waiting at step %ld\n", (long)at);
        IExec->Wait(SIGBREAKF_CTRL_C);
    }
    if (home) IDOS->Close(home);                                 /* a crash leaves everything else as it is */
    _exit(99);
}
#endif
