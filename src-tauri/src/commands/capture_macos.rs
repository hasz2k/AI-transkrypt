use super::AudioSource;
use screencapturekit::prelude::*;
use std::fs::File;
use std::io::BufWriter;
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct MacCaptureSession {
    pub stream: SCStream,
    pub writer: Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>,
}

pub const SUPPORTED: bool = true;

pub struct CaptureState {
    pub session: Mutex<Option<MacCaptureSession>>,
    pub output_path: Mutex<Option<String>>,
}

impl Default for CaptureState {
    fn default() -> Self {
        Self {
            session: Mutex::new(None),
            output_path: Mutex::new(None),
        }
    }
}

struct AudioStreamHandler {
    writer: Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>,
}

impl SCStreamOutputTrait for AudioStreamHandler {
    fn did_output_sample_buffer(
        &self,
        sample_buffer: CMSampleBuffer,
        output_type: SCStreamOutputType,
    ) {
        if !matches!(output_type, SCStreamOutputType::Audio) {
            return;
        }

        if let Ok(audio_buffers) = sample_buffer.audio_buffer_list() {
            if let Ok(mut guard) = self.writer.lock() {
                if let Some(writer) = guard.as_mut() {
                    for buf in &audio_buffers {
                        let bytes = buf.data();
                        for chunk in bytes.chunks_exact(4) {
                            let sample_f32 =
                                f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                            let sample_i16 =
                                (sample_f32.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            let _ = writer.write_sample(sample_i16);
                        }
                    }
                }
            }
        }
    }
}

pub fn list_audio_sources() -> Result<Vec<AudioSource>, String> {
    Ok(vec![AudioSource {
        id: "default-system".to_string(),
        name: "System Audio (ScreenCaptureKit)".to_string(),
        kind: "system".to_string(),
    }])
}

pub fn start_system_capture(
    source_id: Option<String>,
    state: State<CaptureState>,
) -> Result<(), String> {
    let mut session_guard = state.session.lock().unwrap();
    if session_guard.is_some() {
        return Err("Nagrywanie już trwa".to_string());
    }

    if source_id.as_deref() == Some("default-mic") {
        return Err("Nagrywanie samego mikrofonu na macOS wymaga macOS 15+ — wybierz dźwięk systemowy.".to_string());
    }

    let content = SCShareableContent::get().map_err(|e| {
        format!(
            "Brak dostępu do ScreenCaptureKit (sprawdź uprawnienia Nagrywanie ekranu i dźwięku systemowego): {:?}",
            e
        )
    })?;

    let display = content
        .displays()
        .into_iter()
        .next()
        .ok_or_else(|| "Nie znaleziono ekranu do przechwycenia dźwięku".to_string())?;

    let filter = SCContentFilter::create()
        .with_display(&display)
        .with_excluding_windows(&[])
        .build()
        .map_err(|e| format!("Błąd tworzenia filtra ScreenCaptureKit: {:?}", e))?;

    let config = SCStreamConfiguration::new()
        .with_width(2)
        .with_height(2)
        .with_captures_audio(true)
        .with_excludes_current_process_audio(true)
        .with_sample_rate(16000)
        .with_channel_count(1);

    let temp_path = std::env::temp_dir().join("ai_transkrypt_capture.wav");
    let path_str = temp_path.to_string_lossy().to_string();

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let wav_writer = hound::WavWriter::create(&temp_path, spec)
        .map_err(|e| format!("Nie można utworzyć pliku WAV: {}", e))?;
    let shared_writer = Arc::new(Mutex::new(Some(wav_writer)));

    let mut stream = SCStream::new(&filter, &config)
        .map_err(|e| format!("Błąd tworzenia strumienia SCStream: {:?}", e))?;
    stream
        .add_output_handler(
            AudioStreamHandler {
                writer: Arc::clone(&shared_writer),
            },
            SCStreamOutputType::Audio,
        )
        .map_err(|e| format!("Błąd podpinania odbiornika audio: {:?}", e))?;

    stream
        .start_capture()
        .map_err(|e| format!("Nie udało się uruchomić przechwytywania audio: {:?}", e))?;

    *session_guard = Some(MacCaptureSession {
        stream,
        writer: shared_writer,
    });
    *state.output_path.lock().unwrap() = Some(path_str);

    Ok(())
}

pub fn stop_system_capture(state: State<CaptureState>) -> Result<String, String> {
    let mut session_guard = state.session.lock().unwrap();

    if let Some(session) = session_guard.take() {
        let _ = session.stream.stop_capture();

        if let Ok(mut writer_guard) = session.writer.lock() {
            if let Some(writer) = writer_guard.take() {
                writer
                    .finalize()
                    .map_err(|e| format!("Błąd zapisu nagłówka WAV: {}", e))?;
            }
        }

        let path = state.output_path.lock().unwrap().take();
        path.ok_or_else(|| "Brak ścieżki do pliku".to_string())
    } else {
        Err("Nagrywanie nie jest aktywne".to_string())
    }
}
