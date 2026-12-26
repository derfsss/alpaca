/* A small library for the test of the restart. V is its version. MORE changes its size: AmigaOS takes version 2 for version 1,
   which it keeps for some minutes, because nothing else differs. */
#include <exec/exec.h>
#include <proto/exec.h>
#include <proto/dos.h>
#define STR2(x) #x
#define STR(x) STR2(x)
#define NAME "alpacatest.library"
#define ID NAME " " STR(V) ".1 (1.1.2026)"
struct Base { struct Library lib; BPTR seg; };
int32 _start(void); int32 _start(void) { return 20; }
struct ExecIFace *IExec;
static const char ver[] __attribute__((used)) = "$VER: " ID;
static uint32 obtain(struct LibraryManagerInterface *S) { return ++S->Data.RefCount; }
static uint32 release(struct LibraryManagerInterface *S) { return --S->Data.RefCount; }
static BPTR expunge(struct LibraryManagerInterface *S)
{
    struct Base *b = (struct Base *)S->Data.LibBase;
    if (b->lib.lib_OpenCnt) { b->lib.lib_Flags |= LIBF_DELEXP; return 0; }
    BPTR s = b->seg;
    IExec->Remove(&b->lib.lib_Node);
    IExec->DeleteLibrary(&b->lib);
    return s;
}
static struct Library *open(struct LibraryManagerInterface *S, uint32 v)
{ struct Library *l = S->Data.LibBase; (void)v; l->lib_OpenCnt++; l->lib_Flags &= ~LIBF_DELEXP; return l; }
static BPTR close(struct LibraryManagerInterface *S)
{ struct Library *l = S->Data.LibBase; l->lib_OpenCnt--; return !l->lib_OpenCnt && (l->lib_Flags & LIBF_DELEXP) ? (BPTR)S->Expunge() : 0; }
static struct Library *init(struct Library *l, BPTR seg, struct ExecIFace *i)
{ IExec = i; l->lib_Node.ln_Type = NT_LIBRARY; l->lib_Node.ln_Name = NAME; l->lib_Flags = LIBF_SUMUSED | LIBF_CHANGED; l->lib_Version = V; l->lib_Revision = 1; l->lib_IdString = ID; ((struct Base *)l)->seg = seg; return l; }
static APTR mgr[] = { obtain, release, 0, 0, open, close, expunge, 0, (APTR)-1 };
static struct TagItem mtags[] = { {MIT_Name, (uint32)"__library"}, {MIT_VectorTable, (uint32)mgr}, {MIT_Version, 1}, {TAG_DONE, 0} };
static uint32 ifs[] = { (uint32)mtags, 0 };
static struct TagItem ctags[] = { {CLT_DataSize, sizeof(struct Base)}, {CLT_InitFunc, (uint32)init}, {CLT_Interfaces, (uint32)ifs}, {TAG_DONE, 0} };
static struct Resident res __attribute__((used)) = { RTC_MATCHWORD, &res, &res + 1, RTF_NATIVE | RTF_AUTOINIT, V, NT_LIBRARY, 0, NAME, ID, ctags };
#ifdef MORE
int more(int a);
int more(int a) { static int t[40]; for (int i = 0; i < 40; i++) t[i] = t[(i * a) % 40] + a; return t[a % 40]; }
#endif
