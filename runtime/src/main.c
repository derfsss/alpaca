/* Alpaca's runtime: the program at the front of every installer, and the shared copy that uninstalls.
   Without arguments, and from Workbench, it opens a window. */
#include "install.h"
#include "actions.h"
#include "choices.h"
#include "download.h"
#include "extract.h"
#include "journal.h"
#include "form.h"
#include "fit.h"
#include "language.h"
#include "machine.h"
#include "notices.h"
#include "script.h"
#include "special.h"
#include "record.h"
#include "report.h"
#include "restart.h"
#include "result.h"
#include "window.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <workbench/startup.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char version[] __attribute__((used)) = "$VER: Alpaca runtime " VERSION " (" DATE ")";
static const char stack[] __attribute__((used)) = "$STACK: 131072";

/* The full path of the file this program was started from. */
static int own_path(char *path, int size)
{
    char name[1024];
    if (!IDOS->GetCliProgramName(name, sizeof name)) return 0;
    BPTR home = IDOS->GetProgramDir();
    return home && IDOS->NameFromLock(home, path, size) && IDOS->AddPart(path, IDOS->FilePart(name), size);
}

/* The shared copy has no package. It uninstalls. */
static int is_shared(void)
{
    BPTR l = IDOS->Lock(HOME, SHARED_LOCK);
    int r = l && IDOS->GetProgramDir() && IDOS->SameLock(l, IDOS->GetProgramDir()) == LOCK_SAME;
    if (l) IDOS->UnLock(l);
    return r;
}

/* The program's own "Uninstall" icon starts the shared copy, with the package id in the icon's file. Workbench keeps that
   drawer in use until we end, and then it couldn't be deleted. So another copy does the work. */
static int start_uninstall(struct WBArg *of)
{
    static const char first[] = "alpaca-uninstall ";
    static char path[PATHLEN], line[300];
    int problem, ok = 0;
    if (!IDOS->NameFromLock(of->wa_Lock, path, sizeof path) || !IDOS->AddPart(path, of->wa_Name, sizeof path)) return 0;
    char *t = read_text(path, &problem), *id = t && !strncmp(t, first, sizeof first - 1) ? t + sizeof first - 1 : NULL;
    if (id) id[strspn(id, "abcdefghijklmnopqrstuvwxyz0123456789.-")] = 0;
    if (id && *id && strlen(id) <= 100) {
        snprintf(line, sizeof line, SHARED " UNINSTALL %s WINDOW\nDelete >NIL: SYS:Alpaca", id);
        BPTR in = IDOS->Open("NIL:", MODE_OLDFILE), out = IDOS->Open("NIL:", MODE_NEWFILE);
        ok = IDOS->SystemTags(line, SYS_Input, in, SYS_Output, out, SYS_Asynch, TRUE, NP_CurrentDir, IDOS->Lock("SYS:", SHARED_LOCK), TAG_DONE) != -1;
    }
    free(t);
    return ok;
}

/* After uninstalling the last program, SYS:Alpaca is empty, but we run from it, and that keeps it in use. So a command deletes it
   when we have ended. Delete without ALL leaves a drawer with anything in it alone. */
static void delete_home_later(void)
{
    if (!look(HOME, NULL) || look(SHARED, NULL)) return;
    BPTR in = IDOS->Open("NIL:", MODE_OLDFILE), out = IDOS->Open("NIL:", MODE_NEWFILE);
    IDOS->SystemTags("Wait 1\nDelete >NIL: " HOME, SYS_Input, in, SYS_Output, out, SYS_Asynch, TRUE, NP_CurrentDir, IDOS->Lock("SYS:", SHARED_LOCK), TAG_DONE);
}

static const char *protection(uint32_t bits, char out[9])
{
    for (int i = 0; i < 8; i++) {
        int bit = 7 - i, set = (bits >> bit) & 1;
        out[i] = (bit > 3 ? set : !set) ? "hsparwed"[i] : '-';
    }
    out[8] = 0;
    return out;
}

static int in_drawer(const char *drawer, const char *line)
{
    char part[PATHLEN];
    const size_t n = strlen(drawer);
    if (n >= sizeof part || strlen(line) <= n || line[n] != '/') return 0;
    memcpy(part, line, n); part[n] = 0;
    return same_name(part, drawer);
}

enum { TO, UNINSTALL, COMPONENTS, LIST, CHECK, INSTALLED, DRYRUN, OLDER, FORGET, QUIET, SET, LANGUAGE, WINDOW, REPAIR, VERIFY, LICENCES, SETTINGS, RESTART, LATER, DRAWERS, BACKUP, DOWNLOAD, EXTRACT, FILES, RUNNING, SHARED_FILES, AGREE, REMOVE_THESE, NO_STARTUP, UPDATE, RESULT, LEAVE_DRAWER, ARGS };
#define TEMPLATE "TO,UNINSTALL/K,COMPONENTS/K,LIST/S,CHECK/S,INSTALLED/S,DRYRUN/S,OLDER/S,FORGET/S,QUIET/S,SET/K,LANGUAGE/K,WINDOW/S,REPAIR/S,VERIFY/K,LICENCES=LICENSES/S,SETTINGS/K,RESTART/S,LATER/S,DRAWERS/K,BACKUPS/K,DOWNLOAD/S,EXTRACT/K,FILES/K,RUNNING/S,SHARED/K,AGREE/S,REMOVE/K,NOSTARTUP/S,UPDATE/S,RESULT/K,KEEPDRAWER/S"

static void shell_say(const char *t) { puts(tr(t)); }
static void shell_progress(const char *what, uint64_t done, uint64_t total)
{
    static char last[256];
    (void)done; (void)total;
    if (strncmp(last, what, sizeof last - 1)) puts(tr(what));
    strlcpy(last, what, sizeof last);
}

/* "all", or ids with commas between them. Required ones are always installed. */
static const char *choose(const Package *p, const char *list, uint8_t *selected)
{
    int all = same_name(list, "all");
    for (uint32_t i = 0; i < p->ncomponents; i++) if (!p->components[i].locked) selected[i] = all || p->components[i].required;
    while (!all && *list) {
        size_t n = strcspn(list, ",");
        uint32_t i = 0;
        while (i < p->ncomponents && (strncmp(p->components[i].id, list, n) || p->components[i].id[n])) i++;
        if (i == p->ncomponents) return "There is no such component. LIST shows them.";
        if (p->components[i].locked && !selected[i]) return "This component can't be used on this Amiga. LIST shows them all.";
        selected[i] = 1;
        list += n + (list[n] != 0);
    }
    return NULL;
}

static int specials;
static int special_found(const char *drawer, const char *why, const char *files)
{
    tell("Files for a special drawer: %.1000s", drawer);
    say(files);
    say(why);
    return ++specials;
}

/* Is there a shared file that the package has no choice for? */
static int unmarked(const Record *r)
{
    for (uint32_t i = 0; i < r->nshared; i++) if (record_choice(r, r->shared[i] + 65) < 0) return 1;
    return 0;
}

static const char *only_for(const char *words) { static char t[300]; snprintf(t, sizeof t, tr("Only for: %.150s"), machine_words(words)); return t; }

static const char *work(Package *p, LONG *a)
{
    char bits[9];
    const char *err = NULL;
    int quiet = a[QUIET] != 0, older = 0;
    if (a[INSTALLED]) { record_list(); return NULL; }
    if (a[VERIFY]) return verify((const char *)a[VERIFY]);
    if (a[SETTINGS] && !a[UNINSTALL]) return "SETTINGS says what UNINSTALL does with your settings: KEEP, REMOVE, or a new drawer to copy them to.";
    const int shared_too = a[SHARED_FILES] && same_name((const char *)a[SHARED_FILES], "REMOVE");
    if (a[SHARED_FILES] && (!a[UNINSTALL] || (!shared_too && !same_name((const char *)a[SHARED_FILES], "KEEP")))) return "SHARED says what UNINSTALL does with the program's files in C:, LIBS: and other places that all programs use: KEEP or REMOVE.";
    if (a[LEAVE_DRAWER] && !a[UNINSTALL]) return "KEEPDRAWER is only for UNINSTALL: the program's drawer stays, and you delete it yourself.";
    if (a[REMOVE_THESE] && !a[UNINSTALL]) return "REMOVE says what UNINSTALL takes away too: ALL, or the numbers that it shows with DRYRUN.";
    if (a[FILES] && !a[EXTRACT]) return "FILES says which files EXTRACT unpacks. LIST shows them all.";
    if (a[EXTRACT] && (a[TO] || a[UNINSTALL])) return "EXTRACT only unpacks the files. It can't be used together with TO or UNINSTALL.";
    if (a[REPAIR] && (a[TO] || a[DRAWERS] || a[COMPONENTS] || a[SET] || a[OLDER])) return "REPAIR can't be used together with TO, COMPONENTS, SET or OLDER.";
    if (!a[UNINSTALL]) {                                         /* nothing at all happens before the package is known to be good */
        if (!quiet) printf("%s %s\n", p->name, p->version);
        if (a[LIST]) {
            for (uint32_t i = 0; i < p->ncomponents; i++) {
                const Component *c = &p->components[i];
                printf("\n%s (%s%s)\n", c->name, c->id, c->required ? "" : tr(c->selected ? ", optional" : ", optional, not chosen at first"));
                if (c->only_on) puts(only_for(c->only_on));
                for (uint32_t k = 0; k < p->nfiles; k++)
                    if (p->files[k].component == i) {
                        printf("%s %10llu %s", protection(p->files[k].protection, bits), (unsigned long long)p->files[k].size, p->files[k].name);
                        if (p->files[k].only_on) printf("  (%s)", only_for(p->files[k].only_on));
                        putchar('\n');
                    }
            }
            return NULL;
        }
        if ((err = package_check(p))) return err;
        if (a[EXTRACT]) {                                        /* on any Amiga, also one that it can't be installed on */
            uint8_t *some = a[FILES] ? calloc(p->nfiles + 1, 1) : NULL;
            if (a[FILES] && !some) return NO_MEMORY;
            if (some && extract_match(p, (const char *)a[FILES], some) < 0) err = "FILES is not a valid pattern.";
            if (!err) err = extract(p, (const char *)a[EXTRACT], some);
            free(some);
            if (!err) tell("The files are in %s", (const char *)a[EXTRACT]);
            return err;
        }
        if (a[CHECK]) { say("The installer is complete and undamaged."); return NULL; }
    }
    if (!lock_home()) return fail("Another installation is running, or this drawer can't be used", HOME);
    Job job = {0};
    Record old = {0};
    uint8_t *picks = NULL, *selected = calloc(p->ncomponents + 1, 1);
    if (!selected) err = NO_MEMORY;
    if (!err) err = journal_recover(a[FORGET] != 0);
    if (!err && a[UNINSTALL]) {
        const char *s = a[SETTINGS] ? (const char *)a[SETTINGS] : "KEEP";
        if (a[REMOVE_THESE]) err = job_picks((const char *)a[UNINSTALL], (const char *)a[REMOVE_THESE], &picks);
        if (!err) err = job_uninstall(&job, (const char *)a[UNINSTALL], (same_name(s, "KEEP") ? KEEP_SETTINGS : same_name(s, "REMOVE") ? REMOVE_SETTINGS : COPY_SETTINGS) | (a[LEAVE_DRAWER] ? KEEP_DRAWER : 0), s, shared_too ? REMOVE_SHARED : NULL, picks);
        if (!err && !quiet && !a[SHARED_FILES] && unmarked(&job.old)) say("SHARED REMOVE removes such files too, if no other program needs them.");
        if (!err) tell("Uninstalling %s %s", job.old.name, job.old.version);
    }
    else if (!err) {
        int had = record_read(p->id, &old);
        err = package_fit(p);
        default_selection(p, had == 1 ? &old : NULL, selected);
        form_start(p, had == 1 ? &old : NULL);
        choices_start(p, had == 1 ? &old : NULL);
        if (!err && a[DRAWERS]) err = choices_drawers(p, (const char *)a[DRAWERS]);
        if (!err && a[BACKUP]) err = p->flags & ASK_BACKUPS ? choices_backups(p, (const char *)a[BACKUP]) : "This installer has no choice for BACKUPS.";
        if (!err) err = script_open(p, selected, had == 1 ? &old : NULL);
        if (!err && a[COMPONENTS]) err = choose(p, (const char *)a[COMPONENTS], selected);
        if (!err && a[SET]) err = form_set_all((const char *)a[SET]);
        if (!err && (err = form_missing())) result_need(NEED_SET);
        if (!err) err = script_call("check", NULL);
        Text missing = {0};
        if (!err && missing_files(p, &missing, 0)) {
            if (missing_needed(p)) tell("%.200s needs these files, which this Amiga doesn't have:", p->name);
            else tell("This Amiga doesn't have these files:");
            page_print(&missing);
            Text offer = {0};
            int offers = download_offer(p, &offer), still = missing_needed(p);
            if (offers && a[DOWNLOAD] && !a[DRYRUN]) {
                err = download_all(p);
                still = !err && missing_needed(p);
            } else if (offers) { say("The installer can download these:"); page_print(&offer); }
            text_free(&offer);
            if (!err && still && !a[LATER]) result_need(NEED_LATER);
            if (!err && still && !a[LATER] && !a[DRYRUN])
                err = offers && !a[DOWNLOAD] ? "Nothing was changed. Add DOWNLOAD to get these files from the internet, or LATER to install them yourself afterwards."
                                             : "Nothing was changed. Install these files first, or add LATER to install them afterwards.";
        }
        text_free(&missing);
        const int how = (a[OLDER] ? OLDER_TOO : 0) | (a[REPAIR] ? REPAIR_IT : 0) | (a[NO_STARTUP] ? NO_LINES : 0) | (a[UPDATE] ? ONLY_UPDATE : 0);
        if (!err) err = job_install(&job, p, (const char *)a[TO], selected, how);
        if (err == NO_PLACE) result_need(NEED_TO);
        if (err == IS_OLDER) {
            result_need(NEED_OLDER);
            if (a[DRYRUN] && result_wanted()) {                  /* what else would it need? */
                job_free(&job);
                older = 1;
                err = job_install(&job, p, (const char *)a[TO], selected, how | OLDER_TOO);
            }
        }
    }
    if (!err) result_plan(&job, &old);
    /* There is no question in the Shell, because a script may have started it. */
    if (!err && !a[UNINSTALL] && (!a[AGREE] || a[NO_STARTUP])) {
        const int r = a[AGREE] ? 1 : special_ask(&job, 10, special_found);
        if (r < 0) err = NO_MEMORY;
        int lines = 0, needed = 0;
        for (int i = 0; i < START_FILES; i++) {
            if (!job.lines[i].s) continue;
            lines++; needed |= job.needs[i];
            tell("Lines for a file that starts the Amiga: %s", start_files[i]);
            say(job.lines[i].s);
        }
        if (lines || (specials && !a[AGREE])) result_need(NEED_AGREE);
        if (r < 0 || a[DRYRUN]) ;
        else if (needed && a[NO_STARTUP]) err = "Nothing was changed. The program needs its lines, so NOSTARTUP can't be used.";
        else if (needed) err = "Nothing was changed. Add AGREE if you agree to all this. The program needs the lines.";
        else if (lines) err = "Nothing was changed. Add AGREE if you agree to all this, or NOSTARTUP to install without the lines.";
        else if (specials && !a[AGREE]) err = "Nothing was changed. Add AGREE if you agree to install files in these drawers.";
    }
    if (!err && a[UNINSTALL] && job.whole) {
        tell("This drawer is deleted with everything in it: %s", job.drawer);
        if (job.nextra) {
            tell("The installer didn't make these files, or they have been changed (files: %lu):", (unsigned long)job.nextra);
            say(job.extra.s);
            if (job.nextra > 20) say("...");
        }
        const int own = job.ninside && !a[SETTINGS];
        if (own) {
            tell("Your settings and your work in this drawer (files: %lu):", (unsigned long)job.ninside);
            Text l = {0};
            for (const char *s = job.where.s; s && *s; s += strcspn(s, "\n") + 1) if (in_drawer(job.drawer, s)) text_add(&l, "%.*s\n", (int)strcspn(s, "\n"), s);
            if (l.s) say(l.s);
            text_free(&l);
        }
        if (job.ninside && a[SETTINGS] && same_name((const char *)a[SETTINGS], "KEEP")) err = "The program's drawer is deleted, so what is in it can't be kept there. SETTINGS with the name of a new drawer copies your settings and your work to it first. KEEPDRAWER leaves the whole drawer.";
        else if ((job.nextra || own) && !a[AGREE]) {
            result_need(NEED_AGREE);
            if (!a[DRYRUN]) err = own ? "Nothing was changed. Copy what you want to keep to another place first, then add AGREE to delete all this. SETTINGS with the name of a new drawer copies your settings and your work to it. Or add KEEPDRAWER to leave the drawer and delete it yourself."
                                      : "Nothing was changed. Copy what you want to keep to another place first, then add AGREE to delete all this. Or add KEEPDRAWER to leave the drawer and delete it yourself.";
        }
    }
    Text busy = {0};
    if (!err && !a[RUNNING] && job_running(&job, &busy)) {
        result_need(NEED_RUNNING);
        if (a[DRYRUN]) tell("These programs are running, and have to be ended first: %s", busy.s);
        else {
            static char t[600];
            snprintf(t, sizeof t, tr("Nothing was changed. End these programs first, or add RUNNING to go on anyway: %.300s"), busy.s);
            err = t;
        }
    }
    text_free(&busy);
    if (older && !err) err = IS_OLDER;
    if (!err && a[DRYRUN]) {
        job_show(&job);
        if (job.restart) tell(job.restart == RESTART_COLD ? "Afterwards the Amiga needs a cold restart." : "Afterwards the Amiga has to be restarted.");
        say("Nothing was changed.");
    } else if (!err && !(err = job_run(&job))) {
        say(a[UNINSTALL] ? "Uninstalled." : "Installed.");
        restart_look(&job);
        result_run(&job);
        if (job.restart && a[RESTART]) restart_wanted = job.restart;
        else if (job.restart) puts(restart_text(&job));
    }
    else {
        if (job.started) result_run(&job);
        if (job.p && job.started && err != STOPPED) {
            const char *where = report_write(p, &job, err);
            if (where) tell("A report for the author is in %s", where);
        }
    }
    result_plan(&job, &old);
    job_free(&job);
    script_close();
    form_end();
    download_end();
    record_free(&old);
    free(selected); free(picks);
    unlock_home();
    return err;
}

int main(int argc, char **argv)
{
    static char path[PATHLEN];
    static Package p;
    LONG a[ARGS] = {0};
    int rc = RETURN_OK, window = argc == 0;
    struct RDArgs *rd = NULL;
    if (window) {
        struct WBArg *me = ((struct WBStartup *)argv)->sm_ArgList;
        if (!IDOS->NameFromLock(me->wa_Lock, path, sizeof path) || !IDOS->AddPart(path, me->wa_Name, sizeof path)) path[0] = 0;
    } else {
        if (!(rd = IDOS->ReadArgs(TEMPLATE, a, NULL))) { IDOS->PrintFault(IDOS->IoErr(), "Alpaca"); return RETURN_FAIL; }
        window = 1;                                              /* without arguments, except LANGUAGE */
        for (int i = 0; i < ARGS; i++) if (a[i] && i != LANGUAGE) window = 0;
        if (a[WINDOW]) window = 1;
        if (!own_path(path, sizeof path)) path[0] = 0;
    }
    APTR old = IDOS->SetProcWindow((APTR)-1);                    /* no "please insert volume" windows */
    const char *err = NULL;
    int shared = is_shared();
    if (!window && (a[VERIFY] || (shared && a[LICENCES]))) ;                    /* they need no package */
    else if (shared && !window && !a[UNINSTALL] && !a[INSTALLED]) err = "This copy of Alpaca only knows INSTALLED, UNINSTALL, VERIFY and LICENCES.";
    else if (!shared && !a[UNINSTALL] && !a[INSTALLED]) err = *path ? package_open(&p, path) : "The installer could not find its own file.";
    if (a[RESULT] && (a[WINDOW] || a[LIST] || a[CHECK] || a[INSTALLED] || a[VERIFY] || a[LICENCES] || a[EXTRACT])) { window = 0; err = "RESULT only works in the Shell, and only when installing, uninstalling, or with DRYRUN."; }
    else if (a[RESULT]) {
        const char *bad = result_start((const char *)a[RESULT], a[DRYRUN] != 0);
        if (bad && !err) err = bad;
    }
    if (!err && p.index) choose_language(&p, (const char *)a[LANGUAGE]);
    else choose_own_language((const char *)a[LANGUAGE]);
    if (a[LICENCES] && !window) licences_print(err || !p.index ? NULL : &p);
    if (window && err) window_message(err);
    else if (window && shared && !rd && ((struct WBStartup *)argv)->sm_NumArgs > 1 && start_uninstall(&((struct WBStartup *)argv)->sm_ArgList[1])) rc = RETURN_OK;
    else if (window) rc = shared ? window_uninstall((const char *)a[UNINSTALL]) : window_install(&p, (const char *)a[TO]);
    else {
        if (!a[QUIET]) progress = shell_progress;
        say = shell_say;
        if (!err && !a[LICENCES]) err = work(&p, a);
        if (err) puts(tr(err));
        result_write(&p, (const char *)a[UNINSTALL], err);
    }
    if (err) rc = RETURN_FAIL;
    package_close(&p);
    close_language();
    IDOS->SetProcWindow(old);
#ifdef ALPACA_TEST
    if (!window) printf("steps %d\n", test_steps);
#endif
    if (rd) IDOS->FreeArgs(rd);
    if (shared && !restart_wanted) delete_home_later();
    if (restart_wanted) {
        restart_now(restart_wanted);
#ifndef ALPACA_TEST
        const char *t = "The Amiga did not restart. Switch it off and on again.";
        if (window) window_message(t); else puts(tr(t));
#endif
    }
    return rc;
}
