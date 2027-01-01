/* Shows one question with runtime/src/ask.c: question <file>. The first line has the buttons, with '|' between them, the rest is the text. */
#include "../runtime/src/ask.h"
#include <stdio.h>
#include <string.h>
int main(int n, char **arg)
{
    static char t[20000];
    FILE *f = n > 1 ? fopen(arg[1], "rb") : NULL;
    if (!f) return 20;
    t[fread(t, 1, sizeof t - 1, f)] = 0;
    fclose(f);
    char *text = strchr(t, '\n');
    if (!text) return 20;
    *text++ = 0;
    printf("answer %d\n", ask_in_window(NULL, text, t));
    return 0;
}
