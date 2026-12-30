/* An entry of ours in a settings file that belongs to another program: Workbench's context menu (the commodity
   ContextMenus), AmiDock, or the programs for web addresses (launch-handler, a file for each protocol). Only the text is handled here. Everything else in it stays as it is, byte for byte. */
#ifndef ALPACA_ENTRIES_H
#define ALPACA_ENTRIES_H
#include "util.h"
enum { IN_MENU = 1, IN_DOCK, IN_URL, IN_START };
/* For IN_START, before is the state, or "" for switched on. submenu and before are for a menu and can be "". For IN_URL they are the protocol and the arguments, and path is the program itself */
typedef struct { const char *name, *program, *submenu, *before, *path; } Entry;
int entry_there(int kind, const char *text, const Entry *e);                  /* does anything in it start this program? */
int entry_add(Text *out, int kind, const char *text, const Entry *e);         /* 0: there is no place for it, or the text isn't understood */
int entry_remove(Text *out, int kind, const char *text, const Entry *e);      /* 0: it isn't there as we wrote it */
/* Workbench's list of what it starts isn't a text. These make one of it, with a line "<8 hex digits> <path>" for each program, and
   the file again. Both return NULL if it isn't built as expected, and then it is left alone. */
char *start_to_text(const char *data, size_t n);
char *start_to_file(const char *text, size_t *n);
int start_state(const char *text, const Entry *e, char state[9]);             /* its 8 digits, for "before" of the entry that takes its place */
int dock_tell(void);
#endif
