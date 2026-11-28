use serde::Serialize;
use std::process::Child;
use std::sync::Mutex;
use tauri::State;

pub struct CaptureState {
    pub recorder: Mutex<Option<Child>>,
    pub output_path: Mutex<Option<String>>,
}

#[derive(Clone, Serialize)]
pub struct AudioSource {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub fn list_audio_sources() -> Result<Vec<AudioSource>, String> {
    use std::process::Command;

    let mut sources = vec![
        AudioSource {
            id: "default-system".to_string(),
            name: "Default system audio".to_string(),
            kind: "system".to_string(),
        },
        AudioSource {
            id: "default-mic".to_string(),
            name: "Default microphone".to_string(),
            kind: "mic".to_string(),
        },
    ];

    if let Ok(output) = Command::new("pactl").args(["list", "sources"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut current_name: Option<String> = None;
            let mut current_desc: Option<String> = None;

            for line in stdout.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("Source #") {
                    if let (Some(id), Some(desc)) = (current_name.take(), current_desc.take()) {
                        let kind = if id.ends_with(".monitor") {
                            "system"
                        } else {
                            "mic"
                        };
                        sources.push(AudioSource {
                            id,
                            name: desc,
                            kind: kind.to_string(),
                        });
                    }
                } else if let Some(rest) = trimmed.strip_prefix("Name:") {
                    current_name = Some(rest.trim().to_string());
                } else if let Some(rest) = trimmed.strip_prefix("Description:") {
                    current_desc = Some(rest.trim().to_string());
                }
            }

            if let (Some(id), Some(desc)) = (current_name, current_desc) {
                let kind = if id.ends_with(".monitor") {
                    "system"
                } else {
                    "mic"
                };
                sources.push(AudioSource {
                    id,
                    name: desc,
                    kind: kind.to_string(),
                });
            }
        }
    }

    Ok(sources)
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub fn start_system_capture(
    source_id: Option<String>,
    state: State<CaptureState>,
) -> Result<(), String> {
    use std::process::{Command, Stdio};

    let mut recorder_guard = state.recorder.lock().unwrap();

    if recorder_guard.is_some() {
        return Err("Nagrywanie już trwa".to_string());
    }

    let selected = source_id.unwrap_or_else(|| "default-system".to_string());

    let (target_node, capture_sink) = if selected == "default-system" {
        let output = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .map_err(|e| format!("Błąd uruchamiania pactl: {}", e))?;
        let sink_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if sink_name.is_empty() {
            return Err("Nie można znaleźć domyślnego wyjścia audio".to_string());
        }
        (sink_name, true)
    } else if selected == "default-mic" {
        let output = Command::new("pactl")
        .arg("get-default-source")
        .output()
        .map_err(|e| format!("Błąd uruchamiania pactl: {}", e))?;
        let mic_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if mic_name.is_empty() {
            return Err("Nie można znaleźć domyślnego mikrofonu".to_string());
        }
        (mic_name, false)
    } else {
        (selected, false)
    };

    let temp_path = std::env::temp_dir().join("ai_transkrypt_capture.wav");
    let path_str = temp_path.to_string_lossy().to_string();

    let mut cmd = Command::new("pw-record");
    cmd.arg("--target").arg(&target_node);
    if capture_sink {
        cmd.arg("-P").arg("{ stream.capture.sink = true }");
    }
    let child = cmd
    .arg("--format")
    .arg("s16")
    .arg("--rate")
    .arg("16000")
    .arg("--channels")
    .arg("1")
    .arg(&path_str)
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|e| format!("Nie można uruchomić pw-record: {}", e))?;

    *recorder_guard = Some(child);
    *state.output_path.lock().unwrap() = Some(path_str);

    Ok(())
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub fn stop_system_capture(state: State<CaptureState>) -> Result<String, String> {
    let mut recorder_guard = state.recorder.lock().unwrap();

    if let Some(mut child) = recorder_guard.take() {
        let pid = child.id() as i32;
        unsafe {
            libc::kill(pid, libc::SIGINT);
        }

        let _ = child.wait();

        let path = state.output_path.lock().unwrap().take();
        path.ok_or_else(|| "Brak ścieżki do pliku".to_string())
    } else {
        Err("Nagrywanie nie jest aktywne".to_string())
    }
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub fn list_audio_sources() -> Result<Vec<AudioSource>, String> {
    Ok(vec![
        AudioSource {
            id: "default-system".to_string(),
       name: "System Audio (ScreenCaptureKit)".to_string(),
       kind: "system".to_string(),
        },
       AudioSource {
           id: "default-mic".to_string(),
       name: "Default Microphone".to_string(),
       kind: "mic".to_string(),
       },
    ])
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub fn start_system_capture(
    _source_id: Option<String>,
    _state: State<CaptureState>,
) -> Result<(), String> {
    Err("Nagrywanie dźwięku systemowego na macOS jest w trakcie wdrażania — w wersji testowej wybierz plik audio/wideo.".to_string())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub fn stop_system_capture(_state: State<CaptureState>) -> Result<String, String> {
    Err("Nagrywanie nie jest aktywne".to_string())
}
