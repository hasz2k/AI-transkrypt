fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
        println!("cargo:rustc-link-arg=-Wl,-rpath,/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx");

        if let Ok(output) = std::process::Command::new("clang")
            .arg("--print-libgcc-file-name")
            .output()
        {
            if output.status.success() {
                let lib_path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                let path = std::path::Path::new(&lib_path);
                if let (Some(dir), Some(file_stem)) = (path.parent(), path.file_stem()) {
                    let lib_name = file_stem
                        .to_string_lossy()
                        .strip_prefix("lib")
                        .unwrap_or("clang_rt.osx")
                        .to_string();
                    println!("cargo:rustc-link-search=native={}", dir.display());
                    println!("cargo:rustc-link-lib=static={}", lib_name);
                }
            }
        }
    }
    tauri_build::build()
}
