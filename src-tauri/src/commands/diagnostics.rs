use std::path::Path;
use std::process::Command;
use tauri::{AppHandle, Manager};
use tauri_plugin_shell::ShellExt;

use crate::commands::summarize::{detect_ollama_model, llama_lib_dirs, SIDECAR_NAME};

fn run_cmd(bin: &str, args: &[&str]) -> String {
    Command::new(bin)
    .args(args)
    .output()
    .ok()
    .filter(|o| o.status.success())
    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| "brak / niedostępne".to_string())
}

fn find_bin_models(dir: &Path) -> Vec<(String, u64)> {
    find_models_with_ext(dir, "bin")
}

fn find_models_with_ext(dir: &Path, ext: &str) -> Vec<(String, u64)> {
    std::fs::read_dir(dir)
    .ok()
    .into_iter()
    .flatten()
    .flatten()
    .filter_map(|entry| {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some(ext) {
            let name = path.file_name()?.to_string_lossy().to_string();
            let size_mb = std::fs::metadata(&path).map(|m| m.len() / (1024 * 1024)).unwrap_or(0);
            Some((name, size_mb))
        } else {
            None
        }
    })
    .collect()
}

/// Wersja sidecara llama-server i urządzenia, które widzi (Vulkan/Metal/CPU).
async fn llama_server_info(app: &AppHandle) -> String {
    let lib_dirs = llama_lib_dirs(app);
    let build = |args: &[&str]| -> Result<_, String> {
        let mut cmd = app
            .shell()
            .sidecar(SIDECAR_NAME)
            .map_err(|e| format!("brak sidecara: {e}"))?
            .args(args);
        if let Some(first) = lib_dirs.first() {
            let joined = std::env::join_paths(&lib_dirs).map_err(|e| e.to_string())?;
            cmd = cmd
                .current_dir(first)
                .env("LD_LIBRARY_PATH", &joined)
                .env("DYLD_LIBRARY_PATH", &joined);
        }
        Ok(cmd)
    };
    let run = |args: &'static [&'static str]| async move {
        let out = build(args)?.output().await.map_err(|e| format!("błąd uruchomienia: {e}"))?;
        // llama-server wypisuje informacje na stderr.
        Ok::<String, String>(format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    };

    let version = match run(&["--version"]).await {
        Ok(text) => text
            .lines()
            .find(|l| l.starts_with("version:"))
            .map(|l| l.trim_start_matches("version:").trim().to_string())
            .unwrap_or_else(|| "nieznana".into()),
        Err(e) => return e,
    };
    let devices = match run(&["--list-devices"]).await {
        Ok(text) => {
            let list: Vec<String> = text
                .lines()
                .skip_while(|l| !l.starts_with("Available devices"))
                .skip(1)
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            if list.is_empty() || list == ["(none)"] {
                "BRAK urządzeń (backendy ggml się nie załadowały)".to_string()
            } else {
                list.join(" | ")
            }
        }
        Err(e) => e,
    };
    format!(
        "{version}; biblioteki: {}; urządzenia: {devices}",
        if lib_dirs.is_empty() { "NIE ZNALEZIONO".to_string() } else { lib_dirs[0].display().to_string() }
    )
}

#[tauri::command]
pub async fn get_diagnostic_logs(app: AppHandle) -> Result<String, String> {
    let pkg = app.package_info();
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;

    let session_type = if cfg!(target_os = "macos") {
        "Aqua (Quartz)".to_string()
    } else {
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into())
    };

    let desktop = if cfg!(target_os = "macos") {
        "macOS Desktop".to_string()
    } else {
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into())
    };

    let kernel = if cfg!(target_os = "linux") {
        run_cmd("uname", &["-srm"])
    } else if cfg!(target_os = "macos") {
        let ver = run_cmd("sw_vers", &["-productVersion"]);
        let build = run_cmd("sw_vers", &["-buildVersion"]);
        format!("macOS {} ({})", ver, build)
    } else {
        "Windows".to_string()
    };

    let gpu_info = if cfg!(target_os = "linux") {
        let lspci = run_cmd("lspci", &[]);
        lspci
        .lines()
        .filter(|l| {
            let low = l.to_lowercase();
            low.contains("vga") || low.contains("3d") || low.contains("display")
        })
        .collect::<Vec<_>>()
        .join(" | ")
    } else if cfg!(target_os = "macos") {
        let chip = run_cmd("sysctl", &["-n", "machdep.cpu.brand_string"]);
        format!("{} (Metal)", chip)
    } else {
        "n/d".to_string()
    };

    let audio_server = if cfg!(target_os = "linux") {
        run_cmd("pactl", &["info"])
        .lines()
        .find(|l| l.starts_with("Server Name:"))
        .unwrap_or("pactl niedostępny")
        .to_string()
    } else if cfg!(target_os = "macos") {
        "CoreAudio / ScreenCaptureKit".to_string()
    } else {
        "n/d".to_string()
    };

    let model_status = match app.path().app_data_dir() {
        Ok(dir) => {
            let mut found = find_bin_models(&dir.join("models"));
            if found.is_empty() {
                found = find_bin_models(&dir);
            }
            if found.is_empty() {
                "brak pliku .bin w katalogu danych".to_string()
            } else {
                found
                .into_iter()
                .map(|(name, mb)| format!("{} ({} MB)", name, mb))
                .collect::<Vec<_>>()
                .join(", ")
            }
        }
        Err(e) => format!("błąd ścieżki: {e}"),
    };

    let llm_status = match app.path().app_data_dir() {
        Ok(dir) => {
            let found = find_models_with_ext(&dir.join("models"), "gguf");
            if found.is_empty() {
                "brak".to_string()
            } else {
                found
                    .into_iter()
                    .map(|(name, mb)| format!("{} ({} MB)", name, mb))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
        Err(e) => format!("błąd ścieżki: {e}"),
    };

    let ollama_status = match detect_ollama_model().await {
        Some(model) => format!("działa, wybrany model: {model}"),
        None => "niedostępna (lub brak lokalnego modelu czatowego)".to_string(),
    };

    let llama_status = llama_server_info(&app).await;

    let report = format!(
        "=== AI Transkrypt — Raport diagnostyczny ===\n\
Wersja aplikacji: {} v{}\n\
System / Arch: {} ({})\n\
Kernel / OS ver: {}\n\
Środowisko / Sesja: {} ({})\n\
GPU: {}\n\
Serwer audio: {}\n\
Model Whisper: {}\n\
Modele LLM (GGUF): {}\n\
Ollama: {}\n\
llama-server: {}\n",
pkg.name,
pkg.version,
os,
arch,
kernel,
desktop,
session_type,
if gpu_info.is_empty() { "nie wykryto" } else { &gpu_info },
    audio_server,
    model_status,
    llm_status,
    ollama_status,
    llama_status
    );

    Ok(report)
}
