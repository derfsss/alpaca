/* An entry of ours in a settings file that belongs to another program: Workbench's context menu (the commodity
   ContextMenus) or AmiDock. Only the text is handled here. Everything else in it stays as it is, byte for byte. */
#ifndef ALPACA_ENTRIES_H
#define ALPACA_ENTRIES_H
#include "util.h"
enum { IN_MENU = 1, IN_DOCK };
typedef struct { const char *name, *program, *submenu, *before; } Entry;      /* submenu and before can be "". Only for a menu */
int entry_there(int kind, const char *text, const Entry *e);                  /* does anything in it start this program? */
int entry_add(Text *out, int kind, const char *text, const Entry *e);         /* 0: there is no place for it, or the text isn't understood */
int entry_remove(Text *out, int kind, const char *text, const Entry *e);      /* 0: it isn't there as we wrote it */
int dock_tell(int remove, const char *name, const char *program);                        /* 1 if AmiDock runs and has done it. See dock.c */
#endif
