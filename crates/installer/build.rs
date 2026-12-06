#[cfg(windows)]
fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("../app/ui/icon.ico");
    if let Some(sdk_bin) = find_windows_sdk_bin() {
        res.set_toolkit_path(&sdk_bin);
    }
    if let Err(e) = res.compile() {
        eprintln!("cargo:warning=Failed to compile Windows resource: {}", e);
    }

    // Ensure assets directory and fallback binary exist so cargo check / test succeed
    let assets_dir = std::path::Path::new("assets");
    if !assets_dir.exists() {
        let _ = std::fs::create_dir_all(assets_dir);
    }
    let payload_path = assets_dir.join("evergreen-browser.exe");
    if !payload_path.exists() {
        let _ = std::fs::write(&payload_path, b"");
    }
}

#[cfg(windows)]
fn find_windows_sdk_bin() -> Option<String> {
    let prog_files = std::env::var("ProgramFiles(x86)")
        .or_else(|_| std::env::var("ProgramFiles"))
        .unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let base = std::path::PathBuf::from(prog_files).join(r"Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(&base) {
        let mut sdk_dirs: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir() && e.path().join("x64").join("rc.exe").exists())
            .map(|e| e.path().join("x64"))
            .collect();
        sdk_dirs.sort();
        if let Some(highest) = sdk_dirs.pop() {
            return Some(highest.to_string_lossy().to_string());
        }
    }
    None
}

#[cfg(not(windows))]
fn main() {
    let assets_dir = std::path::Path::new("assets");
    if !assets_dir.exists() {
        let _ = std::fs::create_dir_all(assets_dir);
    }
    let payload_path = assets_dir.join("evergreen-browser.exe");
    if !payload_path.exists() {
        let _ = std::fs::write(&payload_path, b"");
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let ico_path = std::path::Path::new(&manifest_dir).join("../app/ui/icon.ico");
    println!("cargo:rerun-if-changed={}", ico_path.display());

    let out_dir = std::env::var("OUT_DIR").unwrap_or_else(|_| "/tmp".to_string());
    let rc_path = std::path::Path::new(&out_dir).join("installer_icon.rc");
    let res_path = std::path::Path::new(&out_dir).join("installer_icon.res");

    let ico_fwd = ico_path.to_string_lossy().replace('\\', "/");
    let rc_content = format!("1 ICON \"{}\"\n", ico_fwd);
    if std::fs::write(&rc_path, rc_content).is_ok() {
        let status = std::process::Command::new("llvm-rc")
            .arg("/FO")
            .arg(&res_path)
            .arg(&rc_path)
            .status();
        match status {
            Ok(s) if s.success() && res_path.exists() => {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
            }
            Ok(s) => eprintln!("cargo:warning=llvm-rc exited with status {}", s),
            Err(e) => eprintln!("cargo:warning=Failed to run llvm-rc: {}", e),
        }
    }
}
