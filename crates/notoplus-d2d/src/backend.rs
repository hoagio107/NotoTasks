//! Windows Direct2D + `DirectComposition` + DirectWrite + IMM32 backend boundary.

pub mod backdrop;
pub mod device;
pub mod painter;
pub mod wallpaper_blur;
pub mod window;

pub use device::{render_draw_list_to_png, render_with_dwrite_to_png};
pub use painter::DWriteCache;
pub use window::{
    AppDelegate, WindowConfig, WindowHandle, read_clipboard_text, run_window, write_clipboard_text,
};
