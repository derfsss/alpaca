#include "result.h"
#include "restart.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <string.h>

static const char *to;
static int needs, dry, started, planned, same, restart;
static char drawer[PATHLEN], installed[64];

int result_wanted(void) { return to != NULL; }
void result_need(int what) { needs |= what; }
void result_run(const Job *o) { started = o->started; restart = o->restart; }

const char *result_start(const char *path, int dry_run)
{
    BPTR fh = IDOS->Open(path, MODE_NEWFILE);
    if (!fh) return fail("Could not make the file", path);
    IDOS->Close(fh);
    to = path; dry = dry_run;
    return NULL;
}

void result_plan(const Job *o, const Record *was)
{
    if (planned) return;
    planned = 1;
    if (o->old.version) was = &o->old;
    strlcpy(drawer, *o->drawer || !was->drawer ? o->drawer : was->drawer, sizeof drawer);
    if (was->version) strlcpy(installed, was->version, sizeof installed);
    else if (o->takes) strlcpy(installed, o->earlier, sizeof installed);
    restart = o->restart;
    same = o->p && o->old.version && !version_compare(o->old.version, o->p->version);
    for (uint32_t i = 0; same && i < o->j.n; i++) {              /* the same that DRYRUN shows, but only what is sure to happen */
        const char *path = o->j.list[i].path;
        if (o->j.list[i].kind != DROP_DRAWER && o->j.list[i].kind != DROP_LINK && (strncmp(path, HOME, sizeof HOME - 1) || !strchr("/", path[sizeof HOME - 1]))) same = 0;
    }
}

/* Always one line, whatever is in the text. */
static void line(Text *t, const char *name, const char *value)
{
    size_t at = t->len + strlen(name) + 1;
    text_add(t, "%s=%s", name, value ? value : "");
    for (; !t->bad && at < t->len; at++) if ((unsigned char)t->s[at] < 32) t->s[at] = ' ';
    text_add(t, "\n");
}

void result_write(const Package *p, const char *id, const char *err)
{
    static const char *const names[] = {"AGREE", "LATER", "RUNNING", "OLDER", "SET", "TO"};
    if (!to) return;
    Text t = {0}, n = {0};
    int refused = err || (dry && needs);
    for (unsigned i = 0; i < sizeof names / sizeof *names; i++) if (needs & 1 << i) text_add(&n, "%s%s", n.len ? "," : "", names[i]);
    line(&t, "result", refused ? (started ? "failed" : "refused") : same ? "uptodate" : dry ? "possible" : "done");
    line(&t, "dryrun", dry ? "yes" : "no");
    line(&t, "id", id ? id : p->id);
    line(&t, "version", id ? "" : p->version);
    line(&t, "installed", installed);
    line(&t, "drawer", drawer);
    line(&t, "needs", refused && n.s ? n.s : "");
    line(&t, "restart", refused || !restart ? "no" : restart == RESTART_COLD ? "cold" : "warm");
    line(&t, "reason", err ? translate(err) : "");
    line(&t, "alpaca", VERSION);
    BPTR fh = t.bad || n.bad ? 0 : IDOS->Open(to, MODE_NEWFILE);
    int ok = fh && IDOS->Write(fh, t.s, (int32)t.len) == (int32)t.len;
    if (fh && !IDOS->Close(fh)) ok = 0;
    if (!ok) { fh = IDOS->Open(to, MODE_NEWFILE); if (fh) IDOS->Close(fh); puts(translate(fail("Could not write", to))); }
    text_free(&t); text_free(&n);
}
