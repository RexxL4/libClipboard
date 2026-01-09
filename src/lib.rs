use copypasta::{ClipboardContext, ClipboardProvider};
use std::ffi::{CString, CStr};
use std::os::raw::c_char;
use std::sync::Mutex;
use lazy_static::lazy_static;

lazy_static! {
    static ref CLIPBOARD: Mutex<ClipboardContext> = Mutex::new(ClipboardContext::new().unwrap());
}

#[no_mangle]
pub extern "C" fn set_clipboard(text: *const c_char) {
    let c_str = unsafe { CStr::from_ptr(text) };
    if let Ok(string) = c_str.to_str() {
        let mut ctx = CLIPBOARD.lock().unwrap(); // make ctx mutable
        let _ = ctx.set_contents(string.to_string());
    }
}

#[no_mangle]
pub extern "C" fn get_clipboard() -> *mut c_char {
    let mut ctx = CLIPBOARD.lock().unwrap(); // must be mutable
    let contents = ctx.get_contents().unwrap_or_default();
    CString::new(contents).unwrap().into_raw()
}
