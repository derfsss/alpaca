#include "package.h"
#include "language.h"
#include "sha256.h"
#include "util.h"
#include "xz.h"
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define TRAILER 72
#define MAX_INDEX (64u << 20)
#define MAX_BLOCK (16u << 20)
#define CHUNK (256u << 10)

static const char DAMAGED[] = "This installer is damaged or incomplete. Please download it again.";
#define MEMORY NO_MEMORY
static const char READING[] = "The installer file could not be read.";

typedef struct { uint8_t *p, *end; int bad; } In;

static uint64_t num(In *in, int bytes)
{
    uint64_t v = 0;
    if (in->end - in->p < bytes) { in->bad = 1; return 0; }
    while (bytes--) v = v << 8 | *in->p++;
    return v;
}

/* A string is a 16-bit length, the characters, and a zero byte that isn't counted. */
static const char *str(In *in)
{
    uint32_t n = (uint32_t)num(in, 2);
    const char *s = (const char *)in->p;
    if (in->bad || (size_t)(in->end - in->p) < n + 1 || in->p[n] || memchr(s, 0, n)) { in->bad = 1; return ""; }
    in->p += n + 1;
    return s;
}

/* A text for the user, converted once. */
static const char *text(In *in)
{
    const char *s = str(in);
    if (*s) to_local((char *)s);
    return s;
}

static void sha(In *in, uint8_t out[32])
{
    if (in->end - in->p < 32) { in->bad = 1; return; }
    memcpy(out, in->p, 32);
    in->p += 32;
}

static int read_at(BPTR fh, uint64_t pos, void *buf, uint32_t n)
{
    return IDOS->ChangeFilePosition(fh, (int64)pos, OFFSET_BEGINNING) && IDOS->Read(fh, buf, (int32)n) == (int32)n;
}

static int safe_name(const char *s);
/* The user's own files are in the drawer or in ENVARC:, but not those of AmigaOS. */
static int safe_settings(const char *s)
{
    if (!safe_name(s) || !strchr(s, ':')) return safe_name(s);
    return !strncmp(s, "ENVARC:", 7) && !(strlen(s) >= 10 && !strncasecmp(s + 7, "Sys", 3) && (!s[10] || s[10] == '/'));
}

/* Names inside the chosen drawer, without a leading or double slash, or in one of a few system places. */
static int safe_name(const char *s)
{
    static const char *const places[] = {"C:", "CLASSES:", "DEVS:", "ENVARC:", "FONTS:", "HELP:", "KEYMAPS:", "L:", "LIBS:", "LOCALE:", "MUI:", "PRINTERS:", "REXX:", "S:", "SDK:", "SOBJS:", "SYS:"};
    for (unsigned i = 0; strchr(s, ':') && i < sizeof places / sizeof *places; i++)
        if (!strncmp(s, places[i], strlen(places[i]))) { s += strlen(places[i]); break; }
    if (!*s || *s == '/') return 0;
    for (; *s; s++)
        if (*s == ':' || (unsigned char)*s < 32 || (*s == '/' && (s[1] == '/' || !s[1]))) return 0;
    return 1;
}

const char *package_open(Package *p, const char *path)
{
    uint8_t t[TRAILER], want[32], got[32];
    Sha256 h;
    memset(p, 0, sizeof *p);
    if (!(p->fh = IDOS->Open(path, MODE_OLDFILE))) return READING;
    int64 size = IDOS->GetFileSize(p->fh);
    if (size < TRAILER || !read_at(p->fh, size - TRAILER, t, TRAILER)) return DAMAGED;
    if (memcmp(t, "ALPACA01", 8) || memcmp(t + 64, "ALPACEND", 8)) return DAMAGED;
    In in = {t + 8, t + 64, 0};
    p->start = num(&in, 8);
    uint64_t at = num(&in, 8), len = num(&in, 8);
    sha(&in, want);
    if (!len || len > MAX_INDEX || at > (uint64_t)size || at + len + TRAILER != (uint64_t)size || p->start > at) return DAMAGED;
    if (!(p->index = malloc(len))) return MEMORY;
    if (!read_at(p->fh, at, p->index, (uint32_t)len)) return READING;
    sha256_init(&h); sha256_add(&h, p->index, len); sha256_end(&h, got);
    if (memcmp(want, got, 32)) return DAMAGED;

    in = (In){p->index, p->index + len, 0};
    if (num(&in, 8) != p->start) return DAMAGED;
    sha(&in, p->runtime_sha);
    p->id = str(&in); p->name = text(&in); p->version = str(&in); p->drawer = str(&in);
    p->place = str(&in); p->flags = (int)num(&in, 1);
    p->suggest = "";
    if (p->flags & SUGGESTED) { p->suggest = p->place; p->place = ""; }
    p->home_id = str(&in); p->home_name = text(&in); p->home_file = str(&in);
    p->nblocks = (uint32_t)num(&in, 4);
    if (in.bad || p->nblocks > len / 49) return DAMAGED;
    if (!(p->blocks = calloc(p->nblocks + 1, sizeof *p->blocks))) return MEMORY;
    uint64_t pos = p->start, total = 0;
    for (uint32_t i = 0; i < p->nblocks; i++) {
        Block *b = &p->blocks[i];
        b->offset = num(&in, 8); b->packed = (uint32_t)num(&in, 4); b->size = (uint32_t)num(&in, 4);
        b->method = (uint8_t)num(&in, 1); sha(&in, b->sha);
        if (in.bad || b->offset != pos || !b->packed || !b->size || b->packed > MAX_BLOCK || b->size > MAX_BLOCK) return DAMAGED;
        pos += b->packed; total += b->size;
        if (b->packed > p->largest_packed) p->largest_packed = b->packed;
        if (b->size > p->largest_size) p->largest_size = b->size;
    }
    if (pos != at) return DAMAGED;
    p->total = total;
    p->ncomponents = (uint32_t)num(&in, 4);
    if (in.bad || !p->ncomponents || p->ncomponents > len / 10) return DAMAGED;
    if (!(p->components = calloc(p->ncomponents, sizeof *p->components))) return MEMORY;
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        Component *c = &p->components[i];
        c->id = str(&in); c->name = text(&in); c->about = text(&in);
        int flags = (int)num(&in, 1);
        c->required = flags & 1; c->selected = flags != 0;
        c->own = str(&in);
    }
    p->nresources = (uint32_t)num(&in, 4);
    if (in.bad || p->nresources > len / 9) return DAMAGED;
    if (!(p->resources = calloc(p->nresources + 1, sizeof *p->resources))) return MEMORY;
    for (uint32_t i = 0; i < p->nresources; i++) {
        Resource *r = &p->resources[i];
        r->kind = (int)num(&in, 1); r->picture = r->kind == RESOURCE_PICTURE; r->w = (uint32_t)num(&in, 2); r->h = (uint32_t)num(&in, 2); r->size = (uint32_t)num(&in, 4);
        r->at = p->files_at;
        if (in.bad || r->kind > RESOURCE_NOTICES || r->size > total || (r->picture && (!r->w || !r->h || r->size != r->w * r->h * 4))) return DAMAGED;
        p->files_at += r->size; total -= r->size;
    }
    p->banner = (uint32_t)num(&in, 4);
    if (p->banner > p->nresources || (p->banner && !p->resources[p->banner - 1].picture)) return DAMAGED;
    p->npages = (uint32_t)num(&in, 4);
    if (in.bad || p->npages > len / 8) return DAMAGED;
    if (!(p->pages = calloc(p->npages + 1, sizeof *p->pages))) return MEMORY;
    for (uint32_t i = 0; i < p->npages; i++) {
        Page *g = &p->pages[i];
        g->kind = (int)num(&in, 1); g->title = text(&in); g->text = (uint32_t)num(&in, 4); g->intro = "";
        if (!in.bad && g->kind == PAGE_FORM) {
            g->intro = text(&in);
            g->nfields = (uint32_t)num(&in, 1);
            if (!(g->fields = calloc(g->nfields + 1, sizeof *g->fields))) return MEMORY;
            for (uint32_t k = 0; k < g->nfields; k++) {
                Field *f = &g->fields[k];
                f->kind = (int)num(&in, 1); f->required = num(&in, 1) != 0; f->id = str(&in); f->label = text(&in); f->start = text(&in);
                f->nchoices = (uint32_t)num(&in, 1);
                if (!(f->choices = calloc(f->nchoices + 1, sizeof *f->choices))) return MEMORY;
                for (uint32_t c = 0; c < f->nchoices; c++) f->choices[c] = text(&in);
                if (in.bad || f->kind < FIELD_TEXT || f->kind > FIELD_CHOICE || (f->kind == FIELD_CHOICE) != (f->nchoices != 0)) return DAMAGED;
            }
            continue;
        }
        if (in.bad || g->kind < PAGE_TEXT || g->kind > PAGE_PROGRESS || g->text >= p->nresources || p->resources[g->text].picture) return DAMAGED;
    }
    p->script = (uint32_t)num(&in, 4);
    if (p->script > p->nresources || (p->script && p->resources[p->script - 1].picture)) return DAMAGED;
    p->nlanguages = (uint32_t)num(&in, 1);
    if (!(p->languages = calloc(p->nlanguages + 1, sizeof *p->languages))) return MEMORY;
    for (uint32_t i = 0; i < p->nlanguages; i++) {
        Language *l = &p->languages[i];
        l->names = text(&in);
        l->n = (uint32_t)num(&in, 4);
        if (in.bad || l->n > len / 6) return DAMAGED;
        l->keys = calloc(l->n + 1, sizeof *l->keys);
        l->values = calloc(l->n + 1, sizeof *l->values);
        if (!l->keys || !l->values) return MEMORY;
        for (uint32_t k = 0; k < l->n; k++) { l->keys[k] = text(&in); l->values[k] = text(&in); }
        l->npages = (uint32_t)num(&in, 4);
        if (in.bad || l->npages > len / 8) return DAMAGED;
        if (!(l->pages = calloc(l->npages + 1, sizeof *l->pages))) return MEMORY;
        for (uint32_t k = 0; k < l->npages; k++) {
            l->pages[k].from = (uint32_t)num(&in, 4);
            uint32_t to = l->pages[k].to = (uint32_t)num(&in, 4);
            if (in.bad || to >= p->nresources || p->resources[to].picture) return DAMAGED;
        }
    }
    p->nactions = (uint32_t)num(&in, 4);
    if (in.bad || p->nactions > len / 9) return DAMAGED;
    if (!(p->actions = calloc(p->nactions + 1, sizeof *p->actions))) return MEMORY;
    for (uint32_t i = 0; i < p->nactions; i++) {
        Action *a = &p->actions[i];
        a->needed = 0; a->only_on = NULL; a->was = a->kind = (int)num(&in, 1); a->component = (uint32_t)num(&in, 2); a->a = a->kind == DO_CHOICE ? text(&in) : str(&in); a->b = a->kind == DO_LATER ? text(&in) : str(&in);
        if (in.bad || a->kind < 1 || a->kind > DO_LAST || ((a->kind == DO_FILE || a->kind == DO_DRAWER || a->kind == DO_NAMES) && !safe_name(a->a)) || (a->kind == DO_CHOICE && (!*a->b || !strchr("arkx", *a->b) || !a->b[1] || strpbrk(a->a, "\t\n"))) || (a->kind == DO_LINE && ((*a->a != 'n' && *a->a != 's') || (a->a[1] != '!' && a->a[1] != '-') || (*a->a == 's' && ((a->a[2] != 'b' && a->a[2] != 'a') || !a->a[3])) || strpbrk(a->b, "\n"))) || (a->kind == DO_SETTINGS && !safe_settings(a->a)) || ((a->kind == DO_EARLIER || a->kind == DO_OLD_FILE) && (!safe_name(a->a) || strchr(a->a, ':'))) || (a->kind == DO_RESTART && strcmp(a->b, "warm") && strcmp(a->b, "cold")) || (a->component != 0xffff && a->component >= p->ncomponents)) return DAMAGED;
    }
    p->nfiles = (uint32_t)num(&in, 4);
    if (in.bad || p->nfiles > len / 55) return DAMAGED;
    if (!(p->files = calloc(p->nfiles + 1, sizeof *p->files))) return MEMORY;
    for (uint32_t i = 0; i < p->nfiles; i++) {
        File *f = &p->files[i];
        f->name = f->packed = str(&in); f->comment = str(&in); f->version = str(&in); f->part = f->component = (uint32_t)num(&in, 2); f->size = num(&in, 8);
        f->protection = (uint32_t)num(&in, 4); f->date = (uint32_t)num(&in, 4); f->restart = (int)num(&in, 1); f->replace = (int)num(&in, 1); sha(&in, f->sha);
        if (in.bad || !safe_name(f->name) || f->restart > RESTART_COLD || f->replace > REPLACE_NEVER || (f->component != 0xffff && f->component >= p->ncomponents) || f->size > total) return DAMAGED;
        total -= f->size;
    }
    if (total || in.p != in.end) return DAMAGED;
    for (uint32_t i = 0; i < p->nactions; i++) {                 /* what these are about has a number */
        const Action *a = &p->actions[i];
        if (a->kind != DO_ONLY_ON && a->kind != DO_CODE) continue;
        char *rest = NULL;
        const uint32_t n = *a->a ? strtoul(a->a + 1, &rest, 10) : 0;
        const uint32_t most = *a->a == 'f' ? p->nfiles : a->kind == DO_CODE ? 0 : *a->a == 'c' ? p->ncomponents : *a->a == 'a' ? p->nactions : *a->a == 'p';
        if (n >= most || !rest || *rest || !*a->b) return DAMAGED;
        if (a->kind == DO_CODE) p->files[n].code = *a->b;
        else if (*a->a == 'f') p->files[n].only_on = a->b;
        else if (*a->a == 'c') p->components[n].only_on = a->b;
        else if (*a->a == 'a') p->actions[n].only_on = a->b;
        else p->only_on = a->b;
    }
    return NULL;
}

static const char *hash_range(BPTR fh, uint64_t n, const uint8_t want[32], uint8_t *buf)
{
    Sha256 h;
    uint8_t got[32];
    sha256_init(&h);
    while (n) {
        uint32_t k = n < CHUNK ? (uint32_t)n : CHUNK;
        if (stopped()) return STOPPED;
        if (IDOS->Read(fh, buf, (int32)k) != (int32)k) return READING;
        sha256_add(&h, buf, k);
        n -= k;
    }
    sha256_end(&h, got);
    return memcmp(want, got, 32) ? DAMAGED : NULL;
}

const char *package_check(Package *p)
{
    uint8_t *buf = malloc(CHUNK);
    const char *err = buf ? NULL : MEMORY;
    if (!err && !IDOS->ChangeFilePosition(p->fh, 0, OFFSET_BEGINNING)) err = READING;
    if (!err) err = hash_range(p->fh, p->start, p->runtime_sha, buf);
    for (uint32_t i = 0; !err && i < p->nblocks; i++) {          /* the blocks follow each other */
        err = hash_range(p->fh, p->blocks[i].packed, p->blocks[i].sha, buf);
        progress("Checking the installer", i + 1, p->nblocks);
    }
    free(buf);
    return err;
}

const char *package_block(Package *p, uint32_t n, uint8_t *in, uint8_t *out)
{
    Block *b = &p->blocks[n];
    if (!read_at(p->fh, b->offset, in, b->packed)) return READING;
    if (b->method == 0) {
        if (b->packed != b->size) return DAMAGED;
        memcpy(out, in, b->size);
        return NULL;
    }
    if (b->method != 1) return DAMAGED;
    static int ready;
    if (!ready) { xz_crc32_init(); ready = 1; }
    struct xz_dec *d = xz_dec_init(XZ_SINGLE, 0);                /* the output is its own dictionary */
    if (!d) return MEMORY;
    struct xz_buf x = {in, 0, b->packed, out, 0, b->size};
    enum xz_ret r = xz_dec_run(d, &x);
    xz_dec_end(d);
    return r == XZ_STREAM_END && x.out_pos == b->size && x.in_pos == b->packed ? NULL : DAMAGED;
}

const char *stream_open(Stream *s, Package *p)
{
    memset(s, 0, sizeof *s);
    s->p = p;
    s->in = malloc(p->largest_packed + 1);
    s->out = malloc(p->largest_size + 1);
    return s->in && s->out ? NULL : MEMORY;
}

const char *stream_get(Stream *s, uint64_t at, const uint8_t **data, uint32_t *n)
{
    while (at >= s->begin + s->p->blocks[s->block].size) { s->begin += s->p->blocks[s->block++].size; s->ready = 0; }
    if (!s->ready) {
        const char *err = package_block(s->p, s->block, s->in, s->out);
        if (err) return err;
        s->ready = 1;
    }
    uint32_t skip = (uint32_t)(at - s->begin);
    *data = s->out + skip;
    *n = s->p->blocks[s->block].size - skip;
    return NULL;
}

void stream_close(Stream *s) { free(s->in); free(s->out); memset(s, 0, sizeof *s); }

uint8_t *package_resource(Package *p, uint32_t n)
{
    Resource *r = &p->resources[n];
    Stream s;
    uint8_t *b = malloc(r->size + 1);
    const char *err = stream_open(&s, p);
    for (uint32_t done = 0; b && !err && done < r->size;) {
        const uint8_t *d;
        uint32_t k;
        if ((err = stream_get(&s, r->at + done, &d, &k))) break;
        if (k > r->size - done) k = r->size - done;
        memcpy(b + done, d, k);
        done += k;
    }
    stream_close(&s);
    if (err) { free(b); b = NULL; }
    if (b) b[r->size] = 0;
    return b;
}

int package_name_ok(const char *name) { return safe_name(name); }

int package_add(Package *p, int kind, const char *a, const char *b)
{
    Action *l = realloc(p->actions, (p->nactions + 1) * sizeof *l);
    if (!l) return 0;
    p->actions = l;
    Action n = {.kind = kind, .was = kind, .script = 1, .component = 0xffff, .a = strdup(a), .b = strdup(b)};
    if (!n.a || !n.b) { free((void *)n.a); free((void *)n.b); return 0; }
    l[p->nactions++] = n;
    return 1;
}
void package_drop_added(Package *p)
{
    while (p->nactions && p->actions[p->nactions - 1].script) {
        Action *a = &p->actions[--p->nactions];
        free((void *)a->a); free((void *)a->b);
    }
}

void package_close(Package *p)
{
    package_drop_added(p);
    for (uint32_t i = 0; p->pages && i < p->npages; i++) {
        for (uint32_t k = 0; p->pages[i].fields && k < p->pages[i].nfields; k++) free(p->pages[i].fields[k].choices);
        free(p->pages[i].fields);
    }
    for (uint32_t i = 0; p->languages && i < p->nlanguages; i++) { free(p->languages[i].keys); free(p->languages[i].values); free(p->languages[i].pages); }
    free(p->languages);
    if (p->fh) IDOS->Close(p->fh);
    free(p->components); free(p->resources); free(p->pages); free(p->actions); free(p->files); free(p->blocks); free(p->index);
    memset(p, 0, sizeof *p);
}
