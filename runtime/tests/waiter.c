/* A program with a version that runs for as many seconds as its argument says. For tests/earlier.py */
#include <proto/dos.h>
#include <stdlib.h>
__attribute__((used)) static const char version[] = "$VER: waiter " V " (1.1.2026)";
int main(int argc, char **argv) { if (argc > 1) IDOS->Delay(50 * atoi(argv[1])); return 0; }
