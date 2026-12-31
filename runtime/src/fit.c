#include "fit.h"
#include "install.h"
#include "language.h"
#include "machine.h"
#include <proto/dos.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int fits(const char *words)                               /* one of them is enough */
{
    char word[24];
    if (!words) return 1;
    while (*words) {
        size_t n = strcspn(words, " ");
        if (n < sizeof word) { memcpy(word, words, n); word[n] = 0; if (machine_is(word) > 0) return 1; }
        words += n + (words[n] != 0);
    }
    return 0;
}

const char *package_fit(Package *p)
{
    if (p->fitted) return NULL;
    if (!fits(p->only_on)) {
        static char t[600];
        snprintf(t, sizeof t, tr("%.200s can't be installed on this Amiga. It is only for: %.200s"), p->name, machine_words(p->only_on));
        return t;
    }
    p->fitted = 1;
    for (uint32_t i = 0; i < p->ncomponents; i++) {
        Component *c = &p->components[i];
        if (fits(c->only_on)) continue;
        c->unfit = c->locked = 1; c->required = c->selected = 0;
        snprintf(c->note, sizeof c->note, tr("Only for: %.150s"), machine_words(c->only_on));
    }
    /* Of the versions of a file, the first in the settings that fits, and else the one for all. */
    for (uint32_t i = 0; i < p->nactions; i++) {
        Action *a = &p->actions[i];
        if (a->kind != DO_ONLY_ON || *a->a != 'f') continue;
        File *f = &p->files[strtoul(a->a + 1, NULL, 10)];
        if (f->component == p->ncomponents) continue;            /* an earlier one was taken */
        if (!fits(f->only_on)) { f->component = p->ncomponents; continue; }
        for (uint32_t k = 0; k < p->nfiles; k++) if (&p->files[k] != f && same_name(p->files[k].packed, f->packed)) p->files[k].component = p->ncomponents;
    }
    for (uint32_t i = 0; i < p->nactions; i++) if (!fits(p->actions[i].only_on)) p->actions[i].kind = 0;
    return NULL;
}

/* The same as code() in the builder's actions.rs, which has the numbers from real libraries. */
static uint32_t be(const uint8_t *b) { return (uint32_t)b[0] << 24 | (uint32_t)b[1] << 16 | (uint32_t)b[2] << 8 | b[3]; }
int file_code(const char *path)
{
    static uint8_t b[32768];
    uint8_t head[52], part[32];
    uint32_t spe = 0, usual = 0;
    BPTR fh = IDOS->Open(path, MODE_OLDFILE);
    if (!fh) { IDOS->SetIoErr(0); return 0; }
    if (IDOS->Read(fh, head, 52) == 52 && !memcmp(head, "\177ELF\1\2", 6)) {
        const uint32_t at = be(head + 28), size = be(head + 40) & 0xffff, n = be(head + 44) >> 16;
        for (uint32_t i = 0; size == 32 && i < n && i < 64; i++) {
            if (!IDOS->ChangeFilePosition(fh, (int64)at + i * size, OFFSET_BEGINNING) || IDOS->Read(fh, part, 32) != 32) break;
            if (be(part) != 1 || !(be(part + 24) & 1)) continue; /* loaded, and can be executed */
            uint32_t left = be(part + 16) & ~3u;
            if (!IDOS->ChangeFilePosition(fh, be(part + 4), OFFSET_BEGINNING)) break;
            while (left) {
                const uint32_t want = left < sizeof b ? left : sizeof b;
                if (IDOS->Read(fh, b, (int32)want) != (int32)want) break;
                for (uint32_t k = 0; k < want; k += 4) {
                    const uint32_t w = be(b + k), op = w >> 26, x = w & 0x7ff;
                    if (op == 4) spe += x == 0x301 || (x & ~9u) == 0x2c0;
                    else usual += (op >= 48 && op <= 55) || op == 59 || op == 63;
                }
                left -= want;
            }
        }
    }
    IDOS->Close(fh);
    IDOS->SetIoErr(0);
    return spe >= 8 && spe > usual / 4 ? 's' : usual ? 'f' : 0;
}
