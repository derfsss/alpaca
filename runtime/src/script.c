#include "script.h"
#include "actions.h"
#include "form.h"
#include "language.h"
#include "lauxlib.h"
#include "lua.h"
#include "lualib.h"
#include "util.h"
#include <exec/exectags.h>
#include <exec/memory.h>
#include <expansion/expansion.h>
#include <expansion/pci.h>
#include <interfaces/expansion.h>
#include <proto/dos.h>
#include <proto/exec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static lua_State *L0;
static Package *pkg;
static uint8_t *selected;
static const Record *old;
static const char *drawer;
static char stop_text[1000];                                     /* set if the script itself stopped the installation */
enum { STARTING, PLANNING } when;

static int l_stop(lua_State *L)
{
    strlcpy(stop_text, tr(luaL_checkstring(L, 1)), sizeof stop_text);
    return luaL_error(L, "stop");
}
/* Not tell(): what a script says may depend on the answers, and those stay out of the problem report. */
static int l_say(lua_State *L) { say(tr(luaL_tolstring(L, 1, NULL))); return 0; }
static int l_value(lua_State *L)
{
    const char *id = luaL_checkstring(L, 1), *v = form_value(id);
    if (!v) return luaL_error(L, "there is no field \"%s\"", id);
    lua_pushstring(L, v);
    return 1;
}
static int l_set(lua_State *L)
{
    Field *f = form_field(luaL_checkstring(L, 1));
    const char *err = f ? form_set(f, luaL_checkstring(L, 2)) : "there is no such field";
    return err ? luaL_error(L, "%s", err) : 0;
}
static uint32_t component(lua_State *L)
{
    const char *id = luaL_checkstring(L, 1);
    for (uint32_t i = 0; i < pkg->ncomponents; i++) if (!strcmp(pkg->components[i].id, id)) return i;
    return (uint32_t)luaL_error(L, "there is no component \"%s\"", id);
}
static int l_selected(lua_State *L) { lua_pushboolean(L, selected[component(L)]); return 1; }
static int l_select(lua_State *L)
{
    uint32_t i = component(L);
    if (when == PLANNING) return luaL_error(L, "select() is too late in plan()");
    selected[i] = lua_toboolean(L, 2) || pkg->components[i].required;
    return 0;
}
/* This Amiga decides, not the user. */
static int l_lock(lua_State *L)
{
    l_select(L);
    pkg->components[component(L)].locked = 1;
    return 0;
}
static int l_describe(lua_State *L)
{
    uint32_t i = component(L);
    strlcpy(pkg->components[i].note, tr(luaL_checkstring(L, 2)), sizeof pkg->components[i].note);
    return 0;
}
/* Leaves out the form with this question. */
static int l_skip(lua_State *L)
{
    const char *id = luaL_checkstring(L, 1);
    for (uint32_t i = 0; i < pkg->npages; i++)
        for (uint32_t k = 0; k < pkg->pages[i].nfields; k++)
            if (!strcmp(pkg->pages[i].fields[k].id, id)) { pkg->pages[i].skip = 1; return 0; }
    return luaL_error(L, "there is no field \"%s\"", id);
}
static int l_drawer(lua_State *L)
{
    if (lua_gettop(L)) { const Component *c = &pkg->components[component(L)]; if (*c->own) lua_pushstring(L, c->where); else lua_pushnil(L); return 1; }
    if (drawer) lua_pushstring(L, drawer); else lua_pushnil(L); return 1; }
static int l_installed(lua_State *L) { if (old) lua_pushstring(L, old->version); else lua_pushnil(L); return 1; }
static int l_exists(lua_State *L)
{
    int n = look(luaL_checkstring(L, 1), NULL);
    IDOS->SetIoErr(0);
    if (n) lua_pushstring(L, n == IS_FILE ? "file" : "drawer"); else lua_pushboolean(L, 0);
    return 1;
}
static int l_file_version(lua_State *L)
{
    char v[16];
    if (file_version(luaL_checkstring(L, 1), v)) lua_pushstring(L, v); else lua_pushnil(L);
    IDOS->SetIoErr(0);
    return 1;
}
static int l_library(lua_State *L)
{
    struct Library *l = IExec->OpenLibrary(luaL_checkstring(L, 1), 0);
    if (!l) { lua_pushnil(L); return 1; }
    char v[24];
    snprintf(v, sizeof v, "%u.%u", l->lib_Version, l->lib_Revision);
    IExec->CloseLibrary(l);
    lua_pushstring(L, v);
    return 1;
}
static int l_compare(lua_State *L) { lua_pushinteger(L, version_compare(luaL_checkstring(L, 1), luaL_checkstring(L, 2))); return 1; }
static int l_memory(lua_State *L) { lua_pushinteger(L, IExec->AvailMem(MEMF_TOTAL) >> 20); return 1; }
static int l_variable_value(lua_State *L)
{
    char v[1024];
    LONG n = IDOS->GetVar(luaL_checkstring(L, 1), v, sizeof v, 0);
    if (n < 0) lua_pushnil(L); else lua_pushstring(L, v);
    IDOS->SetIoErr(0);
    return 1;
}
static int l_read(lua_State *L)
{
    int problem;
    char *s = read_text(luaL_checkstring(L, 1), &problem);
    IDOS->SetIoErr(0);
    if (s) lua_pushstring(L, s); else lua_pushnil(L);
    free(s);
    return 1;
}

/* Is this text somewhere in the file, which can be a program? */
static int l_contains(lua_State *L)
{
    enum { SIZE = 64 << 10 };
    const char *file = luaL_checkstring(L, 1), *want = luaL_checkstring(L, 2);
    size_t n = strlen(want);
    if (!n || n > 200) return luaL_error(L, "the text needs 1 to 200 characters");
    char *b = malloc(SIZE + 200);
    BPTR fh = b ? IDOS->Open(file, MODE_OLDFILE) : 0;
    int found = 0;
    size_t have = 0;
    int32 k;
    while (fh && !found && (k = IDOS->Read(fh, b + have, SIZE)) > 0) {
        have += (size_t)k;
        for (size_t i = 0; i + n <= have && !found; i++) found = b[i] == *want && !memcmp(b + i, want, n);
        size_t keep = have < n - 1 ? have : n - 1;               /* it may cross the end of a piece */
        memmove(b, b + have - keep, keep);
        have = keep;
    }
    if (fh) IDOS->Close(fh);
    free(b);
    IDOS->SetIoErr(0);
    lua_pushboolean(L, found);
    return 1;
}
static int l_size(lua_State *L)
{
    struct ExamineData *x = IDOS->ExamineObjectTags(EX_StringNameInput, luaL_checkstring(L, 1), TAG_DONE);
    if (x && EXD_IS_FILE(x)) lua_pushinteger(L, (lua_Integer)x->FileSize); else lua_pushnil(L);
    if (x) IDOS->FreeDosObject(DOS_EXAMINEDATA, x);
    IDOS->SetIoErr(0);
    return 1;
}
/* The names in a drawer, as a table. */
static int l_list(lua_State *L)
{
    const char *path = luaL_checkstring(L, 1);
    struct ExamineData *x;
    int n = 0;
    lua_newtable(L);
    APTR d = IDOS->ObtainDirContextTags(EX_StringNameInput, path, TAG_DONE);
    while (d && (x = IDOS->ExamineDir(d))) { lua_pushstring(L, x->Name); lua_rawseti(L, -2, ++n); }
    if (d) IDOS->ReleaseDirContext(d);
    IDOS->SetIoErr(0);
    return 1;
}

/* The display cards: "1002:67ef" for each PCI device of class 3. Only the configuration is read. nil: this can't be found out. */
static int l_cards(lua_State *L)
{
    lua_newtable(L);
#ifdef ALPACA_TEST
    char v[200];
    if (IDOS->GetVar("ALPACA_CARDS", v, sizeof v, 0) > 0) {
        int k = 0;
        for (char *s = strtok(v, " "); s; s = strtok(NULL, " ")) { lua_pushstring(L, s); lua_rawseti(L, -2, ++k); }
        return 1;
    }
#endif
    struct Library *b = IExec->OpenLibrary("expansion.library", 52);
    struct PCIIFace *IPCI = b ? (struct PCIIFace *)IExec->GetInterface(b, "pci", 1, NULL) : NULL;
    int n = 0;
    if (!IPCI) lua_pushnil(L);
    for (uint32 i = 0; IPCI && i < 256; i++) {
        char id[12];
        struct PCIDevice *d = IPCI->FindDeviceTags(FDT_Index, i, TAG_DONE);
        if (!d) break;
        if (d->ReadConfigLong(PCI_CLASS_REVISION) >> 24 == 3) {
            snprintf(id, sizeof id, "%04x:%04x", d->ReadConfigWord(PCI_VENDOR_ID), d->ReadConfigWord(PCI_DEVICE_ID));
            lua_pushstring(L, id);
            lua_rawseti(L, -2, ++n);
        }
        IPCI->FreeDevice(d);
    }
    if (IPCI) IExec->DropInterface((struct Interface *)IPCI);
    if (b) IExec->CloseLibrary(b);
    IDOS->SetIoErr(0);
    return 1;
}
/* The name of this Amiga, and the number that AmigaOS has for its processor. */
static int l_machine(lua_State *L)
{
    struct Library *b = IExec->OpenLibrary("expansion.library", 50);
    struct ExpansionIFace *IExp = b ? (struct ExpansionIFace *)IExec->GetInterface(b, "main", 1, NULL) : NULL;
    STRPTR name = NULL;
    uint32 model = 0;
    if (IExp) IExp->GetMachineInfoTags(GMIT_MachineString, &name, TAG_DONE);
    lua_pushstring(L, name ? (const char *)name : "");
    IExec->GetCPUInfoTags(GCIT_Model, &model, TAG_DONE);
#ifdef ALPACA_TEST
    char v[20];
    if (IDOS->GetVar("ALPACA_CPU", v, sizeof v, 0) > 0) model = strtoul(v, NULL, 10);
#endif
    lua_pushinteger(L, model);
    if (IExp) IExec->DropInterface((struct Interface *)IExp);
    if (b) IExec->CloseLibrary(b);
    IDOS->SetIoErr(0);
    return 2;
}

/* These go into the plan, with the same checks as in the settings file. */
static int add(lua_State *L, int kind, const char *a, const char *b)
{
    if (when != PLANNING) return luaL_error(L, "this works only in plan()");
    if (kind != DO_FILE && kind != DO_CONVERT && kind != DO_EDIT && strpbrk(b, "\n\r")) return luaL_error(L, "this has to be a single line");
    if ((kind == DO_ASSIGN || kind == DO_VARIABLE) && (!*a || strlen(a) > 60 || strspn(a, "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-/") != strlen(a)))
        return luaL_error(L, "the name \"%s\" can't be used", a);
    if (kind == DO_STARTUP && (!strncmp(b, ";BEGIN", 6) || !strncmp(b, ";END", 4))) return luaL_error(L, "this line can't be used");
    if ((kind == DO_FILE || kind == DO_CONVERT) && !package_name_ok(a)) return luaL_error(L, "the file name \"%s\" can't be used", a);
    if (!package_add(pkg, kind, a, b)) return luaL_error(L, "not enough memory");
    return 0;
}
static int l_assign(lua_State *L) { return add(L, DO_ASSIGN, luaL_checkstring(L, 1), luaL_optstring(L, 2, drawer)); }
static int l_startup(lua_State *L) { return add(L, DO_STARTUP, "", luaL_checkstring(L, 1)); }
static int l_variable(lua_State *L) { return add(L, DO_VARIABLE, luaL_checkstring(L, 1), luaL_checkstring(L, 2)); }
static int l_write(lua_State *L) { return add(L, DO_FILE, luaL_checkstring(L, 1), luaL_checkstring(L, 2)); }
/* Settings in the form of an older version. The file has to be there: a new one is made with write(). */
static int l_convert(lua_State *L)
{
    const char *name = luaL_checkstring(L, 1), *t = luaL_checkstring(L, 2);
    for (uint32_t i = 0; i < pkg->nactions; i++)
        if (pkg->actions[i].kind == DO_CONVERT && same_name(pkg->actions[i].a, name)) return luaL_error(L, "\"%s\" is converted twice", name);
    return add(L, DO_CONVERT, name, t);
}
/* Files of this Amiga, with their complete names. */
static const char *complete_name(lua_State *L, int n)
{
    const char *s = luaL_checkstring(L, n), *colon = strchr(s, ':');
    if (!colon || colon == s || !colon[1] || strlen(s) > 1000) luaL_error(L, "\"%s\" isn't a complete name, such as LIBS:x.library", s);
    for (const char *c = s; *c; c++) if ((unsigned char)*c < 32) luaL_error(L, "this name can't be used");
    return s;
}
/* With "keep", uninstalling leaves the change. */
static int l_edit(lua_State *L)
{
    const char *f = complete_name(L, 1), *how = luaL_optstring(L, 3, "");
    if (*how && strcmp(how, "keep")) return luaL_error(L, "the third word can only be \"keep\"");
    add(L, DO_EDIT, f, luaL_checkstring(L, 2));
    pkg->actions[pkg->nactions - 1].needed = *how == 'k';
    return 0;
}
static int l_remove(lua_State *L) { return add(L, DO_REMOVE, complete_name(L, 1), ""); }
static int l_copy(lua_State *L) { const char *from = complete_name(L, 1); return add(L, DO_COPY, complete_name(L, 2), from); }
static int l_no_backup(lua_State *L) { return add(L, DO_NO_BACKUP, complete_name(L, 1), ""); }
static int l_backup(lua_State *L) { return add(L, DO_BACKUP, complete_name(L, 1), ""); }
/* Whether a file of [[requires]] with later is needed, when its version alone doesn't tell. */
static int l_need(lua_State *L)
{
    const char *name = luaL_checkstring(L, 1);
    int found = 0;
    luaL_checktype(L, 2, LUA_TBOOLEAN);
    if (when == PLANNING) return luaL_error(L, "this works only in start()");
    for (uint32_t i = 0; i < pkg->nactions; i++)
        if (pkg->actions[i].kind == DO_LATER && same_name(pkg->actions[i].a, name)) { pkg->actions[i].needed = lua_toboolean(L, 2) ? 1 : -1; found = 1; }
    if (!found) return luaL_error(L, "[[requires]] has no \"%s\" with later = true", name);
    return 0;
}
static int l_replace(lua_State *L)
{
    const char *f = luaL_checkstring(L, 1);
    for (uint32_t i = 0; i < pkg->nfiles; i++) if (same_name(pkg->files[i].name, f)) return add(L, DO_REPLACE, f, "");
    for (uint32_t i = 0; i < pkg->nactions; i++) {               /* or one that Alpaca writes */
        const Action *a = &pkg->actions[i];
        if ((a->kind == DO_FILE && same_name(a->a, f)) || (a->kind == DO_VARIABLE && !strncmp(f, "ENVARC:", 7) && same_name(a->a, f + 7))) return add(L, DO_REPLACE, f, "");
    }
    return luaL_error(L, "the package has no file \"%s\"", f);
}
static int l_run(lua_State *L) { return add(L, DO_RUN, "", luaL_checkstring(L, 1)); }

static int l_restart(lua_State *L)
{
    const char *kind = luaL_optstring(L, 1, "warm");
    if (strcmp(kind, "warm") && strcmp(kind, "cold")) return luaL_error(L, "use \"warm\" or \"cold\"");
    return add(L, DO_RESTART, "", kind);
}

static const luaL_Reg functions[] = {
    {"stop", l_stop}, {"say", l_say}, {"value", l_value}, {"set", l_set}, {"selected", l_selected}, {"select", l_select}, {"drawer", l_drawer},
    {"installed", l_installed}, {"exists", l_exists}, {"file_version", l_file_version}, {"library", l_library}, {"compare", l_compare},
    {"memory", l_memory}, {"get_variable", l_variable_value}, {"read", l_read}, {"assign", l_assign}, {"startup", l_startup},
    {"variable", l_variable}, {"write", l_write}, {"convert", l_convert}, {"run", l_run}, {"edit", l_edit}, {"remove", l_remove}, {"copy", l_copy}, {"replace", l_replace}, {"no_backup", l_no_backup}, {"backup", l_backup}, {"need", l_need},
    {"lock", l_lock}, {"describe", l_describe}, {"skip", l_skip}, {"contains", l_contains}, {"size", l_size}, {"list", l_list},
    {"cards", l_cards}, {"machine", l_machine}, {"restart", l_restart}, {NULL, NULL}};

static void watch(lua_State *L, lua_Debug *d) { (void)d; if (stopped()) { strlcpy(stop_text, STOPPED, sizeof stop_text); luaL_error(L, "stop"); } }

static const char *result(int bad)
{
    static char why[1300];
    if (!bad) return NULL;
    const char *m = lua_tostring(L0, -1);
    if (*stop_text) strlcpy(why, stop_text, sizeof why);
    else snprintf(why, sizeof why, "%s\n%.1000s", tr("The script of this installer has a mistake. Please tell its author:"), m ? m : "?");
    lua_settop(L0, 0);
    return why;
}

const char *script_open(Package *p, uint8_t *parts, const Record *before)
{
    static const char *const out[] = {"dofile", "loadfile", "load", "collectgarbage"};
    pkg = p; selected = parts; old = before; drawer = NULL;
    if (!p->script) return NULL;
    char *text = (char *)package_resource(p, p->script - 1);
    if (!text || !(L0 = luaL_newstate())) { free(text); return NO_MEMORY; }
    to_local(text);
    luaL_requiref(L0, "_G", luaopen_base, 1);
    luaL_requiref(L0, "string", luaopen_string, 1);
    luaL_requiref(L0, "math", luaopen_math, 1);
    luaL_requiref(L0, "table", luaopen_table, 1);
    luaL_newlib(L0, functions);
    lua_setglobal(L0, "alpaca");
    for (unsigned i = 0; i < sizeof out / sizeof *out; i++) { lua_pushnil(L0); lua_setglobal(L0, out[i]); }
    lua_pushcfunction(L0, l_say);
    lua_setglobal(L0, "print");
    lua_settop(L0, 0);
    lua_sethook(L0, watch, LUA_MASKCOUNT, 100000);               /* a script that never ends can be stopped */
    *stop_text = 0;
    when = STARTING;
    const char *err = result(luaL_loadbufferx(L0, text, strlen(text), "=line", "t") || lua_pcall(L0, 0, 0, 0));
    free(text);
    return err ? err : script_call("start", NULL);
}

const char *script_call(const char *function, const char *where)
{
    if (!L0) return NULL;
    lua_getglobal(L0, function);
    if (!lua_isfunction(L0, -1)) { lua_settop(L0, 0); return NULL; }
    drawer = where;
    when = !strcmp(function, "plan") ? PLANNING : STARTING;
    *stop_text = 0;
    return result(lua_pcall(L0, 0, 0, 0));
}

void script_close(void) { if (L0) lua_close(L0); L0 = NULL; }
