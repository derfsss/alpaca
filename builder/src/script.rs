//! Checks the installer's Lua script with the same Lua that the runtime has.
use std::ffi::{CStr, c_char, c_int, c_void};

unsafe extern "C" {
    fn luaL_newstate() -> *mut c_void;
    fn lua_close(l: *mut c_void);
    fn luaL_loadbufferx(l: *mut c_void, s: *const c_char, n: usize, name: *const c_char, mode: *const c_char) -> c_int;
    fn lua_tolstring(l: *mut c_void, i: c_int, n: *mut usize) -> *const c_char;
}

pub fn check(source: &str) -> Result<(), String> {
    // The state is only used here, and the message is copied before it is closed.
    unsafe {
        let l = luaL_newstate();
        if l.is_null() { return Err("not enough memory".into()) }
        let bad = luaL_loadbufferx(l, source.as_ptr().cast(), source.len(), c"=line".as_ptr(), c"t".as_ptr()) != 0;
        let text = lua_tolstring(l, -1, std::ptr::null_mut());
        let r = if bad && !text.is_null() { Err(CStr::from_ptr(text).to_string_lossy().into_owned()) } else if bad { Err("it has a mistake".into()) } else { Ok(()) };
        lua_close(l);
        r
    }
}
