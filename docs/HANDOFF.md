# Stan prac nad 0.4.0

Przeczytaj to na początku sesji, zaktualizuj na końcu.

## Etap: Linux
Zrobione: gałąź, wersja 0.4.0, końce linii, zaślepka nagrywania, DLL llama.cpp,
skrypt `fetch-llama.ps1`, sprawdzanie na GitHubie dla trzech systemów.

## Dalej
1. Linux: test użytkownika 2026-12-03: wszystko działa. Zostały nowe funkcje 0.4.0.
2. macOS: test użytkownika 2026-12-03: nagrywanie dźwięku, transkrypcja z plików i asystent AI (np. streszczenia) działają.
3. Windows: lista w `docs/WINDOWS.md`.

## Znane problemy
- Windows: za długa ścieżka naprawiona przez `CARGO_TARGET_DIR=C:\t`; test na GitHubie przeszedł (5b96749).
- Aplikacja nie była jeszcze uruchamiana na Windowsie.
