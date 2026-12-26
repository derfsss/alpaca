/* Our own build of Lua on the Amiga: numbers, strings, errors, limits. Return code 0 when all pass. */
#include "lauxlib.h"
#include "lua.h"
#include "lualib.h"
#include <stdio.h>
static const char script[] =
    "assert(3 // 2 == 1 and 0.5 + 0.25 == 0.75 and (1 << 40) == 1099511627776)\n"
    "assert(string.format('%.2f %d', 1.5, 42) == '1.50 42')\n"
    "assert(math.maxinteger + 1 == math.mininteger and tostring(1e100) == '1e+100')\n"
    "assert(string.pack('>I4', 1) == '\\0\\0\\0\\1' and ('x'):rep(3) == 'xxx')\n"
    "local t = {} for i = 1, 20000 do t[i] = i * 1.5 end table.sort(t, function(a, b) return a > b end) assert(t[1] == 30000)\n"
    "local ok, e = pcall(error, 'x') assert(not ok and e == 'x')\n"
    "assert(coroutine.wrap(function() coroutine.yield(7) end)() == 7)\n"
    "assert(io == nil and os == nil)\n";
static void stop(lua_State *L, lua_Debug *d) { (void)d; luaL_error(L, "stopped"); }
int main(void)
{
    lua_State *L = luaL_newstate();
    if (!L) return 20;
    luaL_requiref(L, "_G", luaopen_base, 1);
    luaL_requiref(L, "string", luaopen_string, 1);
    luaL_requiref(L, "math", luaopen_math, 1);
    luaL_requiref(L, "table", luaopen_table, 1);
    luaL_requiref(L, "coroutine", luaopen_coroutine, 1);
    lua_settop(L, 0);
    int bad = luaL_dostring(L, script);
    printf("%s: %s\n", LUA_RELEASE, bad ? lua_tostring(L, -1) : "ok");
    lua_sethook(L, stop, LUA_MASKCOUNT, 1000000);          /* a script that never ends can be stopped */
    int ended = luaL_dostring(L, "while true do end") == LUA_OK;
    printf("endless script: %s\n", ended ? "NOT stopped" : "stopped");
    lua_close(L);
    return bad || ended ? 20 : 0;
}
