/* Runs on the PC: gcc -Isrc -Itests/pc tests/entries.c src/entries.c && ./a.exe [<real contextmenus.cfg> <real AmiDock.amiga.com.xml> <real HTTP.LH>] */
#include "entries.h"
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
void text_add(Text *t, const char *format, ...)
{
    va_list a;
    va_start(a, format); int n = vsnprintf(NULL, 0, format, a); va_end(a);
    t->s = realloc(t->s, t->len + (size_t)n + 1);
    va_start(a, format); vsnprintf(t->s + t->len, (size_t)n + 1, format, a); va_end(a);
    t->len += (size_t)n;
}
void text_free(Text *t) { free(t->s); memset(t, 0, sizeof *t); }
static int wrong;
static void check(const char *what, int ok) { printf("%s %s\n", ok ? "ok   " : "WRONG", what); wrong += !ok; }
static char *load(const char *f) { FILE *h = fopen(f, "rb"); if (!h) exit(2); char *b = calloc(1, 1 << 20); fread(b, 1, (1 << 20) - 1, h); fclose(h); return b; }
static const char *add(int kind, const char *text, Entry e) { static Text t; text_free(&t); return entry_add(&t, kind, text, &e) ? t.s : NULL; }
/* Adding and then removing has to give the same file again, and nothing else may change. */
static void there_and_back(const char *what, int kind, const char *text, Entry e)
{
    Text a = {0}, b = {0};
    int ok = !entry_there(kind, text, &e) && entry_add(&a, kind, text, &e) && entry_there(kind, a.s, &e) && entry_remove(&b, kind, a.s, &e) && !strcmp(b.s, text);
    check(what, ok);
    text_free(&a); text_free(&b);
}
#define SAME(what, is, wants) do { const char *s_ = is; check(what, s_ && !strcmp(s_, wants)); if (s_ && strcmp(s_, wants)) puts(s_); } while (0)
int main(int c, char **v)
{
    const char *menu = "; mine\n,Workbench,Shell,CLI,NewShell\n,Workbench,>Preferences\n,Workbench,Font,WB,SYS:Prefs/Font\n,Workbench,GUI,WB,SYS:Prefs/GUI\n,Workbench,>Preferences\n,Disk,Info,WB,x\n";
    Entry m = {"GPU Prefs", "SYS:Prefs/GPUPrefs", "Preferences", "GUI", ""};
    SAME("before another entry", add(IN_MENU, menu, m), "; mine\n,Workbench,Shell,CLI,NewShell\n,Workbench,>Preferences\n,Workbench,Font,WB,SYS:Prefs/Font\n,Workbench,GPU Prefs,WB,SYS:Prefs/GPUPrefs\n,Workbench,GUI,WB,SYS:Prefs/GUI\n,Workbench,>Preferences\n,Disk,Info,WB,x\n");
    there_and_back("menu: there and back", IN_MENU, menu, m);
    m.before = "Shell";                                          /* that one is outside the submenu */
    SAME("at the end of the submenu", add(IN_MENU, menu, m), "; mine\n,Workbench,Shell,CLI,NewShell\n,Workbench,>Preferences\n,Workbench,Font,WB,SYS:Prefs/Font\n,Workbench,GUI,WB,SYS:Prefs/GUI\n,Workbench,GPU Prefs,WB,SYS:Prefs/GPUPrefs\n,Workbench,>Preferences\n,Disk,Info,WB,x\n");
    m.submenu = "Nothing"; check("no such submenu", !add(IN_MENU, menu, m));
    m.submenu = ""; m.before = "GUI";                            /* and that one is inside */
    SAME("without a submenu", add(IN_MENU, menu, m), "; mine\n,Workbench,Shell,CLI,NewShell\n,Workbench,>Preferences\n,Workbench,Font,WB,SYS:Prefs/Font\n,Workbench,GUI,WB,SYS:Prefs/GUI\n,Workbench,>Preferences\n,Workbench,GPU Prefs,WB,SYS:Prefs/GPUPrefs\n,Disk,Info,WB,x\n");
    const char *nested = ",Workbench,>A\n,Workbench,>B\n,Workbench,x,WB,x\n,Workbench,>B\n,Workbench,y,WB,y\n,Workbench,>A\n";
    SAME("not into a submenu of the submenu", add(IN_MENU, nested, (Entry){"n", "n", "A", "x", ""}), ",Workbench,>A\n,Workbench,>B\n,Workbench,x,WB,x\n,Workbench,>B\n,Workbench,y,WB,y\n,Workbench,n,WB,n\n,Workbench,>A\n");
    SAME("nor before an entry in one", add(IN_MENU, nested, (Entry){"n", "n", "", "y", ""}), ",Workbench,>A\n,Workbench,>B\n,Workbench,x,WB,x\n,Workbench,>B\n,Workbench,y,WB,y\n,Workbench,>A\n,Workbench,n,WB,n\n");
    Entry open = {"A", "SYS:A", "Preferences", "", ""};
    check("a submenu without an end", !add(IN_MENU, ",Workbench,>Preferences\n,Workbench,Font,WB,x\n", open));
    check("no menu at all", !add(IN_MENU, "", open));
    Entry has = {"Other name", "sys:prefs/gui", "", "", ""}, part = {"x", "Prefs/GUI", "", "", ""};
    check("another entry starts the program", entry_there(IN_MENU, menu, &has));
    check("only the end of its name is the same", !entry_there(IN_MENU, menu, &part));
    Text t = {0};
    check("an entry that the user has renamed stays", !entry_remove(&t, IN_MENU, menu, &has));

    const char *dock = "<?xml version=\"1.0\"?>\n<pobjects>\n<dict>\n\t<key>Docks</key>\n\t<array>\n\t\t<dict>\n\t\t\t<key>Categories</key>\n\t\t\t<array>\n\t\t\t\t<dict>\n\t\t\t\t\t<key>Icons</key>\n\t\t\t\t\t<array>\n"
        "\t\t\t\t\t\t<dict>\n\t\t\t\t\t\t\t<key>Name</key>\n\t\t\t\t\t\t\t<string>Clock</string>\n\t\t\t\t\t\t\t<key>FileName</key>\n\t\t\t\t\t\t\t<string>SYS:Clock</string>\n\t\t\t\t\t\t</dict>\n"
        "\t\t\t\t\t</array>\n\t\t\t\t</dict>\n\t\t\t</array>\n\t\t</dict>\n\t</array>\n</dict>\n</pobjects>\n";
    Entry d = {"GPUDocky", "SYS:Utilities/Dockies/GPUDocky.docky", "", "", ""}, clock = {"", "sys:clock", "", "", ""};
    there_and_back("dock: there and back", IN_DOCK, dock, d);
    const char *with = add(IN_DOCK, dock, d);
    check("after the last object, as deep as the others", with && strstr(with, "</dict>\n\t\t\t\t\t\t<dict>\n\t\t\t\t\t\t\t<key>Name</key>\n\t\t\t\t\t\t\t<string>GPUDocky</string>\n"));
    check("the program is there already", entry_there(IN_DOCK, dock, &clock));
    check("only that object is taken out", entry_remove(&t, IN_DOCK, dock, &clock) && !strstr(t.s, "Clock") && strstr(t.s, "<array>\n\t\t\t\t\t</array>"));
    text_free(&t);
    check("an unknown file", !add(IN_DOCK, "hello\n", d) && !entry_remove(&t, IN_DOCK, "hello\n", &clock));
    char *cut = strdup(dock); cut[strlen(cut) - 60] = 0;
    check("a file that is cut off", !add(IN_DOCK, cut, d));
    if (c > 1) there_and_back("a real menu", IN_MENU, load(v[1]), (Entry){"Alpaca test", "SYS:Utilities/AlpacaTest", "Utilities", "", ""});
    if (c > 2) there_and_back("a real dock", IN_DOCK, load(v[2]), (Entry){"Alpaca test", "SYS:Utilities/AlpacaTest", "", "", ""});

    const char *urls = ";DEBUG\n; ClientPath = \"Sys:internet/client\"\n\nClientName=\"Odyssey\"   ClientPath=\"APPDIR:Odyssey\"   CMDFORMAT=\"*\"http://%s*\"\"\n\n;ClientName=\"OWB\"   ClientPath=\"APPDIR:owb\"   CMDFORMAT=\"*\"http://%s*\"\"\n\n";
    Entry u = {"My Browser", "APPDIR:MyBrowser", "HTTP", "URL=*\"http://%s*\"", ""};
    there_and_back("url: there and back", IN_URL, urls, u);
    there_and_back("url: an empty file", IN_URL, "", u);
    const char *at_end = add(IN_URL, "clientpath APPDIR:x clientname y", u);
    SAME("after a line without an end", at_end, "clientpath APPDIR:x clientname y\nClientName=\"My Browser\"   ClientPath=\"APPDIR:MyBrowser\"   CMDFORMAT=\"URL=*\"http://%s*\"\"\n\n");
    check("words without quotes and =", entry_there(IN_URL, at_end, &(Entry){"z", "APPDIR:X", "", "", ""}));
    check("one that is switched off is there", entry_there(IN_URL, urls, &(Entry){"Other", "APPDIR:OWB", "", "", ""}));
    check("the same program with its whole path", entry_there(IN_URL, "ClientName = \"b\" ClientPath = \"Work:My things/mybrowser\"\n", &u));
    check("the example in the comment isn't one", !entry_there(IN_URL, urls, &(Entry){"client", "APPDIR:client", "", "", ""}));
    check("a word in the arguments isn't one", !entry_there(IN_URL, "ClientName=\"b\" ClientPath=\"c\" CMDFORMAT=\"*\"ClientPath=APPDIR:MyBrowser*\"\"\n", &u));
    check("ours when it is switched off is taken out", entry_remove(&t, IN_URL, ";ClientName=\"My Browser\"   ClientPath=\"APPDIR:MyBrowser\"   CMDFORMAT=\"x%s\"\n\nrest\n", &u) && !strcmp(t.s, "rest\n"));
    text_free(&t);
    check("a renamed one stays", !entry_remove(&t, IN_URL, "ClientName=\"Mine\" ClientPath=\"APPDIR:MyBrowser\"\n", &u));
    check("lines that end anywhere", !entry_there(IN_URL, "ClientName=\nClientName\nClientName=\"\nClientName=\"*\nClientPath=\"a*", &u));
    if (c > 3) there_and_back("real URL settings", IN_URL, load(v[3]), u);
    /* Workbench's start list: the bytes were written by SYS:Prefs/WBStartup */
    static const char list[] = "\0\x0c\x6f\xbd\0\0\0\x03" "\x10\0\0\0\0\0\0\x05" "SYS:A" "\x10\0\1\0\0\0\0\x07" "SYS:B c";
    size_t n = 0;
    char *start = start_to_text(list, sizeof list - 1), *file = start ? start_to_file(start, &n) : NULL;
    SAME("the start list as a text", start, "00000003\n10000000 SYS:A\n10000100 SYS:B c\n");
    check("and the same bytes again", file && n == sizeof list - 1 && !memcmp(file, list, n));
    Entry prog = {"p", "Work:My App/p", "", "", ""}, off = {"B c", "sys:b C", "", "", ""}, begin = {"", "SYS:B", "", "", ""};
    there_and_back("start: there and back", IN_START, start, prog);
    SAME("start: at the end", add(IN_START, start, prog), "00000003\n10000000 SYS:A\n10000100 SYS:B c\n10000000 Work:My App/p\n");
    check("start: one that is switched off is there", entry_there(IN_START, start, &off) && !entry_there(IN_START, start, &begin));
    check("start: cut off", !start_to_text(list, sizeof list - 2) && !start_to_text(list, 12) && !start_to_text(list, 7));
    check("start: another kind of file", !start_to_text("\0\x0c\x6f\xbe\0\0\0\3", 8));
    char *none = start_to_text(list, 8);
    check("start: an empty list", none && !strcmp(none, "00000003\n"));
    free(start); free(file); free(none);
    printf("%d wrong\n", wrong);
    return wrong != 0;
}
