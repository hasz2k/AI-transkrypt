# Windows: co jest potrzebne

Stan: kod przygotowany na Linuksie, **jeszcze nieuruchomiony na Windowsie**.

## Programy
| Program | Po co | Instalacja |
|---|---|---|
| Git for Windows | kod, Git Bash | `winget install Git.Git` |
| Node.js 22+ | interfejs | `winget install OpenJS.NodeJS.LTS` |
| Rust (MSVC) | aplikacja | `winget install Rustlang.Rustup` |
| Visual Studio Build Tools, „Desktop development with C++” | kompilator C++ | `winget install Microsoft.VisualStudio.2022.BuildTools`, potem zaznacz ten składnik w instalatorze |
| CMake | whisper.cpp | `winget install Kitware.CMake` |
| LLVM | libclang dla whisper-rs | `winget install LLVM.LLVM` |
| Vulkan SDK | GPU | `winget install KhronosGroup.VulkanSDK` |
| WebView2 | okno aplikacji | zwykle już jest w Windows |

Zainstaluj też sterownik karty ze strony producenta. Po instalacji otwórz nowy terminal.
Jeśli build nie widzi `libclang`, ustaw `LIBCLANG_PATH=C:\Program Files\LLVM\bin`.
Zmienna `VULKAN_SDK` musi być ustawiona.
Użyj krótkiej ścieżki, np. `C:\dev\AI-transkrypt`. Długie ścieżki psują build whisper.cpp.
Ustaw też krótki folder budowania (raz, potem otwórz nowy terminal): `setx CARGO_TARGET_DIR C:\t`

## Pierwsze uruchomienie
```powershell
git clone https://github.com/hasz2k/AI-transkrypt.git C:\dev\AI-transkrypt
cd C:\dev\AI-transkrypt
git switch feat/v0.4.0
npm ci
powershell -ExecutionPolicy Bypass -File scripts\fetch-llama.ps1
npm run tauri dev
```

## Do zrobienia na Windowsie
- [ ] Aplikacja się buduje i otwiera.
- [ ] Pobieranie modelu Whisper i transkrypcja na GPU.
- [ ] Asystent AI: llama-server startuje i widzi kartę (Raport diagnostyczny).
- [ ] Instalator NSIS: `npm run tauri build`, potem test zainstalowanej wersji.
- [ ] Nagrywanie: `capture_windows.rs` (WASAPI loopback). Na razie przycisk jest ukryty.
- [ ] Pamięć RAM i VRAM w `system.rs`. Na razie „nieznana”.
- [ ] GPU i dźwięk w `diagnostics.rs`. Na razie „n/d”.
- [ ] Instalator bez podpisu pokaże ostrzeżenie SmartScreen.
