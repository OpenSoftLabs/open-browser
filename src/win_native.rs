#[cfg(windows)]
pub fn apply_window_style(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };

    let hwnd = window.hwnd() as isize;
    if hwnd == 0 {
        return;
    }

    unsafe {
        // Enable immersive dark mode for native window chrome & snap borders
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        // Windows 11 rounded corners
        let round: i32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        // Subtle dark graphite border (#262b34 in COLORREF 0x00BBGGRR)
        let border_color: u32 = 0x00342B26;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_BORDER_COLOR as u32,
            &border_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_window_style(_window: &tao::window::Window) {}

pub fn load_window_icon() -> Option<tao::window::Icon> {
    let bytes = include_bytes!("../assets/logo-icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    tao::window::Icon::from_rgba(img.into_raw(), width, height).ok()
}
