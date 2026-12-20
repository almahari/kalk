use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::{
    Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::SetCurrentProcessExplicitAppUserModelID,
            WindowsAndMessaging::{ICON_BIG, LoadIconW, SendMessageW, WM_SETICON},
        },
    },
    core::w,
};

pub fn set_identity() {
    // SAFETY: static, null-terminated UTF-16. Match the installer shortcut before creating windows.
    unsafe { SetCurrentProcessExplicitAppUserModelID(w!("io.github.almahari.kalk")) };
}

pub fn set_taskbar_icon(ctx: &eframe::CreationContext<'_>) {
    let Ok(handle) = ctx.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(window) = handle.as_raw() else {
        return;
    };
    // SAFETY: the creation context owns a live HWND on this thread. LoadIconW
    // returns a shared icon from the current module (resource 1 in build.rs).
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let icon = LoadIconW(module, 1usize as *const u16);
        if !icon.is_null() {
            SendMessageW(
                window.hwnd.get() as _,
                WM_SETICON,
                ICON_BIG as usize,
                icon as isize,
            );
        }
    }
}
