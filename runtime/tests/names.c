/* On the PC: gcc -std=gnu11 -Wall -Wextra -Isrc -o names tests/names.c src/names.c && ./names */
#include "names.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int wrong;
static void is(const char *what, const char *text, const char *list, const char *want)
{
    char *t = names_convert(text, list);
    int ok = t && want ? !strcmp(t, want) : !t && !want;
    if (!ok) { wrong++; printf("WRONG %s: %s\n", what, t ? t : "(nothing changed)"); }
    free(t);
}
int main(void)
{
    is("a name", "speed=2\nname=x\n", "=speed\tSPEED\n", "SPEED=2\nname=x\n");
    is("spaces stay", "  speed = 2\r\n", "=speed\tSPEED\n", "  SPEED = 2\r\n");
    is("only whole names", "speeds=2\nmy speed=1\nx=speed\n", "=speed\tSPEED\n", NULL);
    is("names with spaces", "speed limit=2\n", "=speed\tA\nspeed limit\tB\n", "B=2\n");
    is("one goes away", "a=1\nb=2\nc=3", "=b\t\n", "a=1\nc=3");
    is("the last line without an end", "a=1\nb", "=b\tlonger name\n", "a=1\nlonger name");
    is("words", "speed 2\nspeed\t3\nx speed\n", " speed\tS\n", "S 2\nS\t3\nx speed\n");
    is("again", "S 2\n", " speed\tS\n", NULL);
    is("the new name is there", "a=1\nb=2\n", "=a\tb\n", NULL);
    is("comments and sections", "; a=1\n[a]\na=1\n", "=a\tb\n", "; a=1\n[a]\nb=1\n");
    is("an empty file", "", "=a\tb\n", NULL);
    is("empty lines", "\n\na=1\n\n", "=a\tb\n", "\n\nb=1\n\n");
    puts(wrong ? "wrong" : "all right");
    return wrong != 0;
}
