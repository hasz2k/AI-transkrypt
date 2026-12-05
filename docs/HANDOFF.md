# Stan prac nad 0.4.5

Przeczytaj to na początku sesji, zaktualizuj na końcu.
Plan i lista kroków: `docs/PLAN.md`. Jak pracować na trzech systemach: `docs/WORKFLOW.md`.

## Gdzie jesteśmy (2026-12-05)
- v0.4.0 wydane (tag `v0.4.0`, `main`). Gałąź `feat/v0.4.0` usunięta.
- Gałąź robocza: `feat/v0.4.5`, utworzona z `main`.
- Etap: krok 1 (znaczniki czasu słów), Linux 🔨.
  - Zrobione 2026-12-05: `TranscriptSegment.words` (`TranscriptWord`: start_ms, end_ms, text, p) w `transcribe.rs`,
    składanie tokenów w słowa (`group_words`, bajty łączone przed UTF-8) i `collect_segments`.
  - Napisy SRT/VTT: segmenty dłuższe niż 84 znaki są dzielone według czasów słów (`subtitle_cues` w `export.rs`).
  - Testy: `cargo test` 36 OK. Test na prawdziwym modelu (`small`, polskie nagranie) jest oznaczony `#[ignore]`:
    `AI_TRANSKRYPT_TEST_MODEL=<ggml-small.bin> AI_TRANSKRYPT_TEST_WAV=<plik.wav> cargo test real_model -- --ignored --nocapture`
  - Zostało na Linuxie: test w `npm run tauri dev` (transkrypcja, eksport SRT/VTT długiego nagrania), potem ✅ w `docs/PLAN.md`.

## Stan systemów
| System | Co teraz |
|---|---|
| Linux | krok 1: test w aplikacji, potem krok 2 (słownik nazw) |
| macOS | nic do zrobienia. Czeka, aż Linux oznaczy kroki jako ✅ w `docs/PLAN.md` |
| Windows | nic do zrobienia. Czeka jak macOS. Zaległe: test mikrofonu i Windows 11 (`docs/WINDOWS.md`) |

## Znane problemy
- Windows: za długa ścieżka przy budowaniu. Rozwiązanie: `CARGO_TARGET_DIR=C:\t`.
- Windows: mikrofon i Windows 11 nie były jeszcze testowane.
- macOS: `hdiutil create` raz zgłosił „Resource busy” przy tworzeniu dmg.
  Ponowienie `npm run tauri build -- --bundles dmg` pomogło.
- Workflow `build-macos.yml` w GitHub Actions nie działa od 2026-11-30. dmg budujemy lokalnie na Macu.

## Historia
- v0.4.0 (2026-12-05): Linux, macOS (M1) i Windows 10 przetestowane. Wyniki z Maca i sumy SHA-256 są w historii gita
  tego pliku (commit `c42de99`).
