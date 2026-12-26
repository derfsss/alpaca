/* Feasibility test: a program that reads a payload attached to its own file,
   and runs a Lua 5.5 script from it. Not product code. */
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <proto/exec.h>
#include <proto/dos.h>
#include <lua55/lua.h>
#include <lua55/lauxlib.h>
#include <lua55/lualib.h>
#include <zlib.h>
#include <workbench/startup.h>
static const char ver[] __attribute__((used)) = "$VER: spike 1.1 (26.12.2026)";
static unsigned be32(const unsigned char *p){return (unsigned)p[0]<<24|p[1]<<16|p[2]<<8|p[3];}
static int l_free(lua_State *L){lua_pushinteger(L,(lua_Integer)IExec->AvailMem(MEMF_ANY));return 1;}
int main(int argc,char**argv){
  char name[1024]; unsigned char t[16]; int bad=0;
  IExec->DebugPrintF("alpaca-spike: main argc=%ld\n",(long)argc);
  if(argc==0){if(!freopen("Test:alpaca/wb.log","a",stdout))return 20;puts("started from Workbench");}
  printf("free memory at start: %lu\n",(unsigned long)IExec->AvailMem(MEMF_ANY));
  if(argc==0)strlcpy(name,((struct WBStartup*)argv)->sm_ArgList[0].wa_Name,sizeof name);
  else if(!IDOS->GetCliProgramName(name,sizeof name)){puts("FAIL no program name");return 20;}
  BPTR home=IDOS->GetProgramDir(); char path[2048];
  if(!home||!IDOS->NameFromLock(home,path,sizeof path)||!IDOS->AddPart(path,IDOS->FilePart(name),sizeof path)){puts("FAIL path");return 20;}
  printf("own file: %s\n",path);
  FILE*f=fopen(path,"rb"); if(!f){puts("FAIL open self");return 20;}
  /* trailer: "ALPT", script length, payload length, payload crc32 (big-endian) */
  if(fseek(f,-16,SEEK_END)||fread(t,1,16,f)!=16||memcmp(t,"ALPT",4)){puts("FAIL trailer");return 20;}
  unsigned sl=be32(t+4),pl=be32(t+8),want=be32(t+12);
  if(fseek(f,-(long)(16+sl+pl),SEEK_END)){puts("FAIL seek");return 20;}
  static unsigned char b[262144]; uLong c=crc32(0,Z_NULL,0); unsigned left=pl;
  while(left){size_t n=fread(b,1,left<sizeof b?left:sizeof b,f); if(!n)break; c=crc32(c,b,n); left-=n;}
  printf("payload: %u bytes, crc %08lx, expected %08x: %s\n",pl,(unsigned long)c,want,(left||c!=want)?"DAMAGED":"ok");
  if(left||c!=want)bad=1;
  char*s=malloc(sl+1); if(!s||fread(s,1,sl,f)!=sl){puts("FAIL script read");return 20;} s[sl]=0; fclose(f);
  lua_State*L=luaL_newstate(); if(!L){puts("FAIL lua");return 20;}
  luaL_requiref(L,"_G",luaopen_base,1); luaL_requiref(L,"string",luaopen_string,1); luaL_requiref(L,"math",luaopen_math,1); lua_settop(L,0);
  lua_pushnil(L);lua_setglobal(L,"dofile");lua_pushnil(L);lua_setglobal(L,"loadfile");
  lua_register(L,"memory_free",l_free);
  if(luaL_loadbuffer(L,s,sl,"script")||lua_pcall(L,0,0,0)){printf("FAIL script: %s\n",lua_tostring(L,-1));bad=1;}
  lua_close(L); IExec->DebugPrintF("alpaca-spike: end bad=%ld\n",(long)bad); puts(bad?"RESULT: FAIL":"RESULT: PASS"); return bad?20:0;
}
