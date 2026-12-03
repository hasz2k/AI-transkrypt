# Stan prac nad 0.4.0

Przeczytaj to na początku sesji, zaktualizuj na końcu.

## Etap: Linux
Zrobione: gałąź, wersja 0.4.0, końce linii, zaślepka nagrywania, DLL llama.cpp,
skrypt `fetch-llama.ps1`, sprawdzanie na GitHubie dla trzech systemów.

## Dalej
1. Linux: pełny test aplikacji i nowe funkcje 0.4.0.
2. macOS: test użytkownika 2026-12-03 wypadł dobrze. Do potwierdzenia: nagrywanie i asystent AI.
3. Windows: lista w `docs/WINDOWS.md`.

## Znane problemy
- Windows: build na GitHubie zatrzymał się na za długiej ścieżce (260 znaków). Poprawka: `CARGO_TARGET_DIR=C:\t`.
- Aplikacja nie była jeszcze uruchamiana na Windowsie.
