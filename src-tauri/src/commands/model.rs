use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

pub struct ModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub filename: &'static str,
    pub url: &'static str,
    pub approx_size_mb: u64,
}

pub const AVAILABLE_MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "base",
        name: "Whisper Base",
        filename: "ggml-base.bin",
        url: "https://huggingface.co",
        approx_size_mb: 142,
    },
ModelSpec {
    id: "small",
    name: "Whisper Small",
    filename: "ggml-small.bin",
    url: "https://huggingface.co",
    approx_size_mb: 466,
},
ModelSpec {
    id: "medium",
    name: "Whisper Medium",
    filename: "ggml-medium.bin",
    url: "https://huggingface.co",
    approx_size_mb: 1464,
},
ModelSpec {
    id: "large-v3-turbo",
    name: "Whisper Large v3 Turbo",
    filename: "ggml-large-v3-turbo.bin",
    url: "https://huggingface.co",
    approx_size_mb: 1549,
},
];

pub fn find_model_spec(model_id: &str) -> Option<&'static ModelSpec> {
    AVAILABLE_MODELS.iter().find(|m| m.id == model_id)
}

#[derive(Clone, Serialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub approx_size_mb: u64,
    pub installed: bool,
    pub installed_size_mb: Option<u64>,
}

#[derive(Clone, Serialize)]
pub struct ModelProgressPayload {
    pub model_id: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
}

fn models_dir(app: &AppHandle) -> Result<PathBuf> {
    let app_data = app
    .path()
    .app_data_dir()
    .map_err(|e| anyhow!("Brak app_data_dir: {e}"))?;
    Ok(app_data.join("models"))
}

#[tauri::command]
pub async fn list_models(app: AppHandle) -> Result<Vec<ModelInfo>, String> {
    list_models_inner(app).await.map_err(|e| e.to_string())
}

async fn list_models_inner(app: AppHandle) -> Result<Vec<ModelInfo>> {
    let dir = models_dir(&app)?;
    let list = AVAILABLE_MODELS
    .iter()
    .map(|spec| {
        let path = dir.join(spec.filename);
        let meta = std::fs::metadata(&path).ok();
        let installed = meta.as_ref().map(|m| m.len() > 0).unwrap_or(false);
        let installed_size_mb = meta.map(|m| m.len() / (1024 * 1024));
        ModelInfo {
            id: spec.id.to_string(),
         name: spec.name.to_string(),
         filename: spec.filename.to_string(),
         approx_size_mb: spec.approx_size_mb,
         installed,
         installed_size_mb,
        }
    })
    .collect();
    Ok(list)
}

#[tauri::command]
pub async fn check_model(app: AppHandle) -> Result<bool, String> {
    let models = list_models(app).await?;
    Ok(models.iter().any(|m| m.installed))
}

#[tauri::command]
pub async fn download_model(app: AppHandle, model_id: Option<String>) -> Result<String, String> {
    let id = model_id.unwrap_or_else(|| "small".to_string());
    download_model_inner(app, &id)
    .await
    .map_err(|e| e.to_string())
}

async fn download_model_inner(app: AppHandle, model_id: &str) -> Result<String> {
    let spec = find_model_spec(model_id)
    .ok_or_else(|| anyhow!("Nieznany identyfikator modelu: {model_id}"))?;

    let dir = models_dir(&app)?;
    std::fs::create_dir_all(&dir)
    .map_err(|e| anyhow!("Nie można utworzyć katalogu models: {e}"))?;

    let model_path = dir.join(spec.filename);
    let tmp_path = dir.join(format!("{}.part", spec.filename));

    let res = download_to_part(&app, spec, &tmp_path).await;
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e);
    }
    let total = res.unwrap();

    std::fs::rename(&tmp_path, &model_path)
    .map_err(|e| anyhow!("Nie można przenieść modelu: {e}"))?;

    let _ = app.emit(
        "model-download-progress",
        ModelProgressPayload {
            model_id: spec.id.to_string(),
                     downloaded: total,
                     total,
                     percent: 100,
        },
    );

    Ok(model_path.display().to_string())
}

async fn download_to_part(app: &AppHandle, spec: &ModelSpec, tmp_path: &PathBuf) -> Result<u64> {
    let client = reqwest::Client::new();
    let resp = client
    .get(spec.url)
    .send()
    .await
    .map_err(|e| anyhow!("Błąd pobierania: {e}"))?;

    if !resp.status().is_success() {
        return Err(anyhow!("Serwer zwrócił błąd: {}", resp.status()));
    }

    let fallback_total = spec.approx_size_mb * 1024 * 1024;
    let total = resp.content_length().unwrap_or(fallback_total);
    let mut downloaded: u64 = 0;
    let mut stream = resp.bytes_stream();
    let mut file = std::fs::File::create(tmp_path)
    .map_err(|e| anyhow!("Nie można utworzyć pliku tymczasowego: {e}"))?;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| anyhow!("Błąd strumienia: {e}"))?;
        file.write_all(&chunk)
        .map_err(|e| anyhow!("Błąd zapisu: {e}"))?;
        downloaded += chunk.len() as u64;
        let percent = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };
        let _ = app.emit(
            "model-download-progress",
            ModelProgressPayload {
                model_id: spec.id.to_string(),
                         downloaded,
                         total,
                         percent,
            },
        );
    }

    file.flush().map_err(|e| anyhow!("Błąd flush: {e}"))?;
    Ok(total)
}

#[tauri::command]
pub async fn delete_model(app: AppHandle, model_id: String) -> Result<(), String> {
    delete_model_inner(app, &model_id)
    .await
    .map_err(|e| e.to_string())
}

async fn delete_model_inner(app: AppHandle, model_id: &str) -> Result<()> {
    let spec = find_model_spec(model_id)
    .ok_or_else(|| anyhow!("Nieznany identyfikator modelu: {model_id}"))?;
    let dir = models_dir(&app)?;
    let target = dir.join(spec.filename);
    if target.exists() {
        std::fs::remove_file(&target)
        .map_err(|e| anyhow!("Nie można usunąć pliku modelu: {e}"))?;
    }
    Ok(())
}
