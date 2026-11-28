use crate::commands::transcribe::TranscriptSegment;
use anyhow::{anyhow, Result};
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

fn format_timestamp(ms: u64, decimal_sep: char) -> String {
    let total_secs = ms / 1000;
    let millis = ms % 1000;
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    format!(
        "{:02}:{:02}:{:02}{}{:03}",
        hours, minutes, seconds, decimal_sep, millis
    )
}

fn build_srt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::new();
    for (idx, seg) in segments.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_timestamp(seg.start_ms, ','),
                format_timestamp(seg.end_ms, ','),
                    seg.text.trim()
        ));
    }
    out
}

fn build_vtt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for seg in segments {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_timestamp(seg.start_ms, '.'),
                format_timestamp(seg.end_ms, '.'),
                    seg.text.trim()
        ));
    }
    out
}

#[tauri::command]
pub async fn export_txt(
    app: AppHandle,
    content: String,
    default_name: String,
) -> Result<String, String> {
    save_dialog_write(app, &default_name, "Tekst", "txt", content)
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_srt(
    app: AppHandle,
    segments: Vec<TranscriptSegment>,
    default_name: String,
) -> Result<String, String> {
    let content = build_srt(&segments);
    save_dialog_write(app, &default_name, "SubRip Subtitle", "srt", content)
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_vtt(
    app: AppHandle,
    segments: Vec<TranscriptSegment>,
    default_name: String,
) -> Result<String, String> {
    let content = build_vtt(&segments);
    save_dialog_write(app, &default_name, "WebVTT Subtitle", "vtt", content)
    .await
    .map_err(|e| e.to_string())
}

async fn save_dialog_write(
    app: AppHandle,
    default_name: &str,
        filter_name: &str,
        ext: &str,
        content: String,
) -> Result<String> {
    let path = app
    .dialog()
    .file()
    .set_file_name(default_name)
    .add_filter(filter_name, &[ext])
    .blocking_save_file()
    .ok_or_else(|| anyhow!("Anulowano zapis"))?;

    let path_buf: PathBuf = path
    .into_path()
    .map_err(|e| anyhow!("Nieprawidłowa ścieżka: {e}"))?;

    fs::write(&path_buf, content).map_err(|e| anyhow!("Nie można zapisać pliku: {e}"))?;

    Ok(path_buf.display().to_string())
}
