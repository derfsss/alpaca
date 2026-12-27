/* New names for the settings in a text file. Only texts, so it can be tested on a PC. */
#ifndef ALPACA_NAMES_H
#define ALPACA_NAMES_H
/* list begins with the character between a name and its value, a space for spaces and tabs. Then comes a line for each name:
   the old one, a tab, and the new one, or nothing if the setting goes away. Returns the new text for free(), or NULL if there
   is nothing to change. A setting whose new name is already in the file stays as it is. */
char *names_convert(const char *text, const char *list);
#endif
