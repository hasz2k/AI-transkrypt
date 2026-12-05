# Stan prac nad 0.4.0

Przeczytaj to na początku sesji, zaktualizuj na końcu.

## Etap: paczki do wydania
Zrobione: gałąź, wersja 0.4.0, końce linii, DLL llama.cpp, skrypt `fetch-llama.ps1`,
sprawdzanie na GitHubie dla trzech systemów, port na Windows (nagrywanie WASAPI,
RAM/VRAM, diagnostyka, biblioteki Visual C++), README zaktualizowane do 0.4.0.

## Dalej
1. Linux: paczki 0.4.0 zbudowane 2026-12-05 (deb, rpm, AppImage, pacman, tar.gz).
2. macOS: test użytkownika 2026-12-03: nagrywanie dźwięku, transkrypcja z plików i asystent AI (np. streszczenia) działają.
   Teraz: test po zmianach i build dmg 0.4.0, instrukcja w `docs/MAC.md`.
3. Windows: działa, instalator zbudowany 2026-12-05. Otwarte punkty w `docs/WINDOWS.md`.
4. Wydanie v0.4.0: wszystkie paczki naraz (Linux: deb, rpm, AppImage, tar.gz; macOS: dmg;
   Windows: setup.exe) oraz `ai-transkrypt-0.4.0-src.tar.gz` z tagu.

## Znane problemy
- Windows: za długa ścieżka naprawiona przez `CARGO_TARGET_DIR=C:\t`; test na GitHubie przeszedł (5b96749).
- Windows: mikrofon i Windows 11 nie były jeszcze testowane.
