use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{Arc, Mutex};
use wayland_client::{Display, GlobalManager, EventQueue};
use wayland_client::protocol::{wl_seat, wl_data_device_manager, wl_data_device, wl_data_offer, wl_data_source};

// Shared state for clipboard text
lazy_static::lazy_static! {
    static ref CLIPBOARD_TEXT: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
}

// --- GET Clipboard ---
#[no_mangle]
pub extern "C" fn get_clipboard() -> *mut c_char {
    // Connect to Wayland
    let display = Display::connect_to_env().unwrap();
    let mut event_queue = display.create_event_queue();
    let attached_display = (*display).clone().attach(event_queue.token());

    let globals = GlobalManager::new(&attached_display);
    event_queue.sync_roundtrip().unwrap();

    // TODO: Implement reading clipboard asynchronously
    // For minimal example, return empty string
    CString::new("").unwrap().into_raw()
}

// --- SET Clipboard ---
#[no_mangle]
pub extern "C" fn set_clipboard(text: *const c_char) {
    let text_str = unsafe { CStr::from_ptr(text).to_str().unwrap() };
    let display = Display::connect_to_env().unwrap();
    let mut event_queue = display.create_event_queue();
    let attached_display = (*display).clone().attach(event_queue.token());

    let globals = GlobalManager::new(&attached_display);
    event_queue.sync_roundtrip().unwrap();

    let clipboard_text = text_str.to_string();
    *CLIPBOARD_TEXT.lock().unwrap() = Some(clipboard_text);

    // TODO: Create wl_data_source, offer text, run minimal event loop
}
