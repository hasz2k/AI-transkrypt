# Stan prac nad 0.4.0

Przeczytaj to na początku sesji, zaktualizuj na końcu.

## Etap: paczki do wydania
Zrobione: gałąź, wersja 0.4.0, końce linii, DLL llama.cpp, skrypt `fetch-llama.ps1`,
sprawdzanie na GitHubie dla trzech systemów, port na Windows (nagrywanie WASAPI,
RAM/VRAM, diagnostyka, biblioteki Visual C++), README zaktualizowane do 0.4.0.

## Stan systemów (2026-12-05)
| System | Paczka 0.4.0 | Co dalej |
|---|---|---|
| Linux | gotowa (deb, rpm, AppImage, pacman, tar.gz) | nic |
| macOS | gotowa (dmg, SHA-256 niżej) | nic, **Mac skończył** |
| Windows | instalator gotowy | na później (nie blokuje 0.4.0): mikrofon i Windows 11 (`docs/WINDOWS.md`) |

Wydanie v0.4.0: użytkownik zdecydował 2026-12-05, że otwarte punkty Windows nie blokują.
Nie rób tagu, wydania ani merge do `main` bez polecenia użytkownika.
Jeśli przed wydaniem zmieni się kod, paczki trzeba zbudować ponownie na wszystkich trzech systemach.

## Dalej
1. Linux: paczki 0.4.0 zbudowane 2026-12-05 (deb, rpm, AppImage, pacman, tar.gz).
2. macOS: test 0.4.0 zrobiony 2026-12-05 na Apple M1 (macOS 27.3), według `docs/MAC.md`.
   - `npm run build` i `cargo test` (23 testy) przechodzą, bez ostrzeżeń.
   - Tryb deweloperski: baner 0.4.0, pamięć na ekranie wyboru modeli, transkrypcja na Metal,
     komunikat o pierwszej transkrypcji (tylko raz), nagrywanie ScreenCaptureKit i jego transkrypcja,
     asystent AI z przerywaniem, eksport TXT/SRT/VTT/PDF, raport diagnostyczny: działają.
   - Tekst komunikatu o pierwszej transkrypcji zostaje bez zmian (decyzja użytkownika).
   - dmg zbudowany: `ai-transkrypt_0.4.0_aarch64.dmg` (18,7 MB, macOS 13.0+),
     SHA-256 `f79a20f555f5417c6313e405f3a2b1aa369dd6c03c6dc900b11b1bab4938f11f`.
     Zainstalowana wersja w `/Applications` działa. Plik dmg jest u użytkownika, nie w repo.
3. Windows: działa, instalator zbudowany 2026-12-05. Otwarte punkty w `docs/WINDOWS.md`.
4. Wydanie v0.4.0: wszystkie paczki naraz (Linux: deb, rpm, AppImage, tar.gz; macOS: dmg;
   Windows: setup.exe) oraz `ai-transkrypt-0.4.0-src.tar.gz` z tagu.

## Znane problemy
- Windows: za długa ścieżka naprawiona przez `CARGO_TARGET_DIR=C:\t`; test na GitHubie przeszedł (5b96749).
- Windows: mikrofon i Windows 11 nie były jeszcze testowane.
- macOS: `hdiutil create` raz zgłosił „Resource busy” przy tworzeniu dmg; ponowienie `npm run tauri build -- --bundles dmg` pomogło.
