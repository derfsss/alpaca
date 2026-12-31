"""Compiles file_code() of runtime/src/fit.c for this computer, and says what it finds in files: s (SPE), f (usual) or 0.
Usage: codetest.py <folder> <C compiler> <file>...
The files are only read. So it also works with those for an A1222, which can't be used on QEMU."""
import os, subprocess, sys
d = sys.argv[1]; os.makedirs(d, exist_ok=True)
t = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'runtime', 'src', 'fit.c'), encoding='utf-8').read()
c = os.path.join(d, 'code.c')
open(c, 'w', newline='\n').write('''#include <stdio.h>
#include <stdint.h>
#include <string.h>
typedef FILE *BPTR; typedef int32_t int32; typedef int64_t int64;
enum { MODE_OLDFILE, OFFSET_BEGINNING };
static BPTR f_open(const char *n, int m) { (void)m; return fopen(n, "rb"); }
static int32 f_read(BPTR f, void *b, int32 n) { return (int32)fread(b, 1, (size_t)n, f); }
static int f_seek(BPTR f, int64 at, int from) { (void)from; return !fseek(f, (long)at, SEEK_SET); }
static void f_close(BPTR f) { fclose(f); }
static void f_err(int e) { (void)e; }
static struct { BPTR (*Open)(const char *, int); int32 (*Read)(BPTR, void *, int32); int (*ChangeFilePosition)(BPTR, int64, int); void (*Close)(BPTR); void (*SetIoErr)(int); } dos = {f_open, f_read, f_seek, f_close, f_err}, *IDOS = &dos;
''' + t[t.index('static uint32_t be('):] + '''
int main(int n, char **a) { for (int i = 1; i < n; i++) { int c = file_code(a[i]); printf("%c %s\\n", c ? c : '0', a[i]); } return 0; }
''')
p = os.path.join(d, 'code.exe')
subprocess.run([sys.argv[2], '-O2', '-Wall', '-o', p, c], check=True)
print(subprocess.run([p, *sys.argv[3:]], capture_output=True, text=True, check=True).stdout, end='')
