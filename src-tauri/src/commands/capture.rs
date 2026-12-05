use serde::Serialize;
use tauri::State;

#[derive(Clone, Serialize)]
pub struct AudioSource {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[cfg(target_os = "linux")]
#[path = "capture_linux.rs"]
mod platform;

#[cfg(target_os = "macos")]
#[path = "capture_macos.rs"]
mod platform;

#[cfg(target_os = "windows")]
#[path = "capture_windows.rs"]
mod platform;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[path = "capture_unsupported.rs"]
mod platform;

pub use platform::CaptureState;

/// Czy ten system obsługuje nagrywanie (interfejs ukrywa przycisk, gdy nie).
#[tauri::command]
pub fn capture_supported() -> bool {
    platform::SUPPORTED
}

#[tauri::command]
pub fn list_audio_sources() -> Result<Vec<AudioSource>, String> {
    platform::list_audio_sources()
}

#[tauri::command]
pub fn start_system_capture(
    source_id: Option<String>,
    state: State<CaptureState>,
) -> Result<(), String> {
    platform::start_system_capture(source_id, state)
}

#[tauri::command]
pub fn stop_system_capture(state: State<CaptureState>) -> Result<String, String> {
    platform::stop_system_capture(state)
}
