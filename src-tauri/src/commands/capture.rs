use std::sync::Mutex;
use tauri::State;

#[cfg(target_os = "linux")]
pub struct CaptureState {
    pub recorder: Mutex<Option<std::process::Child>>,
    pub output_path: Mutex<Option<String>>,
}

#[cfg(target_os = "macos")]
pub struct MacCaptureSession {
    pub stream: screencapturekit::prelude::SCStream,
    pub writer: std::sync::Arc<Mutex<Option<hound::WavWriter<std::io::BufWriter<std::fs::File>>>>>,
}

#[cfg(target_os = "macos")]
pub struct CaptureState {
    pub session: Mutex<Option<MacCaptureSession>>,
    pub output_path: Mutex<Option<String>>,
}

impl Default for CaptureState {
    fn default() -> Self {
        #[cfg(target_os = "linux")]
        {
            Self {
                recorder: Mutex::new(None),
                output_path: Mutex::new(None),
            }
        }
        #[cfg(target_os = "macos")]
        {
            Self {
                session: Mutex::new(None),
                output_path: Mutex::new(None),
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub fn start_system_capture(state: State<CaptureState>) -> Result<(), String> {
    use std::process::{Command, Stdio};

    let mut recorder_guard = state.recorder.lock().unwrap();

    if recorder_guard.is_some() {
        return Err("Nagrywanie już trwa".to_string());
    }

    let output = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .map_err(|e| format!("Błąd uruchamiania pactl: {}", e))?;

    let sink_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if sink_name.is_empty() {
        return Err("Nie można znaleźć domyślnego wyjścia audio".to_string());
    }

    let temp_path = std::env::temp_dir().join("ai_transkrypt_capture.wav");
    let path_str = temp_path.to_string_lossy().to_string();

    let child = Command::new("pw-record")
        .arg("--target")
        .arg(&sink_name)
        .arg("-P")
        .arg("{ stream.capture.sink = true }")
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

#[cfg(target_os = "macos")]
struct AudioStreamHandler {
    writer: std::sync::Arc<Mutex<Option<hound::WavWriter<std::io::BufWriter<std::fs::File>>>>>,
}

#[cfg(target_os = "macos")]
impl screencapturekit::prelude::SCStreamOutputTrait for AudioStreamHandler {
    fn did_output_sample_buffer(
        &self,
        sample_buffer: screencapturekit::prelude::CMSampleBuffer,
        output_type: screencapturekit::prelude::SCStreamOutputType,
    ) {
        if !matches!(
            output_type,
            screencapturekit::prelude::SCStreamOutputType::Audio
        ) {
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

#[cfg(target_os = "macos")]
#[tauri::command]
pub fn start_system_capture(state: State<CaptureState>) -> Result<(), String> {
    use screencapturekit::prelude::*;
    use std::sync::Arc;

    let mut session_guard = state.session.lock().unwrap();
    if session_guard.is_some() {
        return Err("Nagrywanie już trwa".to_string());
    }

    let content = SCShareableContent::get()
        .map_err(|e| format!("Brak dostępu do ScreenCaptureKit (sprawdź uprawnienia Nagrywanie ekranu i dźwięku systemowego): {:?}", e))?;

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

#[cfg(target_os = "macos")]
#[tauri::command]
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
