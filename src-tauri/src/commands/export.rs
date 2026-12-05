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

/// Najdłuższy napis: dwie linie po około 42 znaki.
const MAX_CUE_CHARS: usize = 84;
/// Po końcu zdania zaczynamy nowy napis, jeśli bieżący ma już tyle znaków.
const SENTENCE_BREAK_CHARS: usize = 42;

struct Cue {
    start_ms: u64,
    end_ms: u64,
    text: String,
}

/// Dzieli długie segmenty na krótsze napisy według czasów słów.
/// Krótkie segmenty i segmenty bez słów zostają bez zmian.
fn subtitle_cues(segments: &[TranscriptSegment]) -> Vec<Cue> {
    let mut cues = Vec::new();
    for seg in segments {
        let text = seg.text.trim();
        if text.chars().count() <= MAX_CUE_CHARS || seg.words.is_empty() {
            cues.push(Cue { start_ms: seg.start_ms, end_ms: seg.end_ms, text: text.to_string() });
            continue;
        }

        let first_idx = cues.len();
        let mut cur = String::new();
        let mut cur_start = 0;
        let mut cur_end = 0;
        for w in &seg.words {
            let len = cur.chars().count();
            if !cur.is_empty() && len + 1 + w.text.chars().count() > MAX_CUE_CHARS {
                cues.push(Cue { start_ms: cur_start, end_ms: cur_end, text: std::mem::take(&mut cur) });
            }
            if cur.is_empty() {
                cur_start = w.start_ms;
            } else {
                cur.push(' ');
            }
            cur.push_str(&w.text);
            cur_end = w.end_ms;
            let ends_sentence = w.text.ends_with(['.', '?', '!', '…']);
            if ends_sentence && cur.chars().count() >= SENTENCE_BREAK_CHARS {
                cues.push(Cue { start_ms: cur_start, end_ms: cur_end, text: std::mem::take(&mut cur) });
            }
        }
        if !cur.is_empty() {
            cues.push(Cue { start_ms: cur_start, end_ms: cur_end, text: cur });
        }

        // Pierwszy i ostatni napis obejmują cały segment, żeby nie zgubić jego krańców.
        if let Some(first) = cues.get_mut(first_idx) {
            first.start_ms = seg.start_ms.min(first.start_ms);
        }
        if let Some(last) = cues.last_mut() {
            last.end_ms = seg.end_ms.max(last.end_ms);
        }
        // Napis o zerowej długości dociągamy do początku następnego.
        for i in first_idx..cues.len() {
            if cues[i].end_ms <= cues[i].start_ms {
                let next = cues.get(i + 1).map_or(seg.end_ms, |c| c.start_ms);
                cues[i].end_ms = next.max(cues[i].start_ms + 1);
            }
        }
    }
    cues
}

fn build_srt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::new();
    for (idx, cue) in subtitle_cues(segments).iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_timestamp(cue.start_ms, ','),
            format_timestamp(cue.end_ms, ','),
            cue.text
        ));
    }
    out
}

fn build_vtt(segments: &[TranscriptSegment]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in subtitle_cues(segments) {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_timestamp(cue.start_ms, '.'),
            format_timestamp(cue.end_ms, '.'),
            cue.text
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::transcribe::TranscriptWord;

    fn seg(start_ms: u64, end_ms: u64, words: &[(&str, u64, u64)]) -> TranscriptSegment {
        let words: Vec<TranscriptWord> = words
            .iter()
            .map(|&(t, s, e)| TranscriptWord { start_ms: s, end_ms: e, text: t.to_string(), p: 1.0 })
            .collect();
        let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        TranscriptSegment { start_ms, end_ms, text, words }
    }

    fn long_segment() -> TranscriptSegment {
        // 30 słów po 5 znaków = 179 znaków, każde słowo 100 ms.
        let words: Vec<(String, u64, u64)> =
            (0..30).map(|i| (format!("sl{:03}", i), 1000 + i * 100, 1000 + i * 100 + 90)).collect();
        let refs: Vec<(&str, u64, u64)> = words.iter().map(|(t, s, e)| (t.as_str(), *s, *e)).collect();
        seg(900, 4100, &refs)
    }

    #[test]
    fn short_segment_stays_one_cue() {
        let s = seg(0, 2000, &[("Dzień", 0, 500), ("dobry.", 500, 1200)]);
        let c = subtitle_cues(&[s]);
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].start_ms, c[0].end_ms, c[0].text.as_str()), (0, 2000, "Dzień dobry."));
    }

    #[test]
    fn long_segment_without_words_stays_one_cue() {
        let mut s = long_segment();
        s.words.clear();
        assert_eq!(subtitle_cues(&[s]).len(), 1);
    }

    #[test]
    fn long_segment_is_split_into_short_ordered_cues() {
        let s = long_segment();
        let c = subtitle_cues(&[s.clone()]);
        assert!(c.len() >= 3, "{}", c.len());
        assert!(c.iter().all(|c| c.text.chars().count() <= MAX_CUE_CHARS));
        assert!(c.iter().all(|c| c.start_ms < c.end_ms));
        assert!(c.windows(2).all(|p| p[0].start_ms <= p[1].start_ms));
        assert_eq!(c.first().unwrap().start_ms, 900);
        assert_eq!(c.last().unwrap().end_ms, 4100);
        let joined = c.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(" ");
        assert_eq!(joined, s.text);
    }

    #[test]
    fn breaks_after_sentence_end_once_cue_is_long_enough() {
        let mut words = vec![("Pierwsze", 0, 100), ("zdanie", 100, 200), ("jest", 200, 300), ("dosyć", 300, 400),
                             ("długie", 400, 500), ("i", 500, 600), ("kończy", 600, 700), ("się.", 700, 800)];
        for i in 0..12 { words.push(("dalej", 800 + i * 100, 890 + i * 100)); }
        let c = subtitle_cues(&[seg(0, 2000, &words)]);
        assert!(c[0].text.ends_with("się."), "{}", c[0].text);
    }

    #[test]
    fn srt_numbers_cues_and_uses_comma() {
        let out = build_srt(&[long_segment()]);
        assert!(out.starts_with("1\n00:00:00,900 --> "));
        assert!(out.contains("\n2\n"));
    }

    #[test]
    fn polish_letters_count_as_one_char() {
        // 84 znaki z „ż” zajmują więcej bajtów, ale mieszczą się w jednym napisie.
        let w: Vec<(&str, u64, u64)> = (0..14).map(|i| ("żółćę", i * 100, i * 100 + 90)).collect();
        let s = seg(0, 1400, &w);
        assert_eq!(s.text.chars().count(), 83);
        assert_eq!(subtitle_cues(&[s]).len(), 1);
    }
}
