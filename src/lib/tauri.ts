import { invoke } from "@tauri-apps/api/core";

export type WhisperModelInfo = {
  id: string;
  name: string;
  filename: string;
  approx_size_mb: number;
  installed: boolean;
  installed_size_mb: number | null;
};

export type TranscriptSegment = {
  start_ms: number;
  end_ms: number;
  text: string;
};

export type TranscriptionResult = {
  text: string;
  segments: TranscriptSegment[];
};

export type AudioSource = {
  id: string;
  name: string;
  kind: "system" | "mic" | string;
};

export async function transcribeFile(
  path: string,
  language: string = "pl",
  modelId?: string
): Promise<TranscriptionResult> {
  return invoke<TranscriptionResult>("transcribe_file", { path, language, modelId });
}

export async function cancelTranscription(): Promise<void> {
  return invoke("cancel_transcription");
}

export async function exportTxt(
  content: string,
  defaultName: string
): Promise<string> {
  return invoke<string>("export_txt", { content, defaultName });
}

export async function exportSrt(
  segments: TranscriptSegment[],
  defaultName: string
): Promise<string> {
  return invoke<string>("export_srt", { segments, defaultName });
}

export async function exportVtt(
  segments: TranscriptSegment[],
  defaultName: string
): Promise<string> {
  return invoke<string>("export_vtt", { segments, defaultName });
}

export async function exportPdf(
  content: string,
  defaultName: string
): Promise<string> {
  return invoke<string>("export_pdf", { content, defaultName });
}

export async function checkModel(): Promise<boolean> {
  return invoke<boolean>("check_model");
}

export async function listModels(): Promise<WhisperModelInfo[]> {
  return invoke<WhisperModelInfo[]>("list_models");
}

export async function downloadModel(modelId: string = "small"): Promise<string> {
  return invoke<string>("download_model", { modelId });
}

export async function deleteModel(modelId: string): Promise<void> {
  return invoke("delete_model", { modelId });
}

export async function listAudioSources(): Promise<AudioSource[]> {
  return invoke<AudioSource[]>("list_audio_sources");
}

export async function startSystemCapture(sourceId?: string): Promise<void> {
  return invoke("start_system_capture", { sourceId });
}

export async function stopSystemCapture(): Promise<string> {
  return invoke<string>("stop_system_capture");
}

export async function getDiagnosticLogs(): Promise<string> {
  return invoke<string>("get_diagnostic_logs");
}
