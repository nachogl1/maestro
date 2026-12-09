//! Tauri commands for font detection.

use crate::core::{detect_available_fonts, AvailableFont};

/// Returns a list of available terminal-suitable fonts on the system.
///
/// Fonts are returned in priority order: Nerd Fonts first, then standard
/// monospace fonts. Each font includes metadata about whether it's a
/// Nerd Font variant.
///
/// `async` so Tauri runs it on the async runtime instead of inline on the
/// IPC/main thread: building the system font collection is heavy and this is
/// invoked during first paint.
#[tauri::command]
pub async fn get_available_fonts() -> Vec<AvailableFont> {
    detect_available_fonts()
}
