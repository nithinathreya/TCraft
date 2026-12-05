use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=windows/tcraft.manifest");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    let icon_path = manifest_dir.join("assets").join("icon.ico");
    let win_manifest_path = manifest_dir.join("windows").join("tcraft.manifest");

    let major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".to_string());
    let minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".to_string());
    let patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".to_string());
    let version_str = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());

    let icon_rc = icon_path.to_string_lossy().replace('\\', "/");
    let manifest_rc = win_manifest_path.to_string_lossy().replace('\\', "/");

    let rc_content = format!(
        r#"#pragma code_page(65001)

1 ICON "{icon_rc}"
1 24 "{manifest_rc}"

1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "TCraft"
      VALUE "FileDescription", "TCraft — GST Accounting, Inventory, Banking & UPI Invoicing"
      VALUE "FileVersion", "{version_str}"
      VALUE "InternalName", "tcraft"
      VALUE "LegalCopyright", "Copyright (c) TCraft Contributors (MIT License)"
      VALUE "OriginalFilename", "tcraft.exe"
      VALUE "ProductName", "TCraft"
      VALUE "ProductVersion", "{version_str}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );

    let rc_path = out_dir.join("tcraft.rc");
    fs::write(&rc_path, rc_content).expect("failed to write tcraft.rc");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        let obj_path = out_dir.join("tcraft_res.o");
        let windres = ["x86_64-w64-mingw32-windres", "windres"]
            .into_iter()
            .find(|cmd| Command::new(cmd).arg("--version").output().is_ok())
            .expect("windres not found for x86_64-pc-windows-gnu");

        let status = Command::new(windres)
            .args([
                "-O",
                "coff",
                "-i",
                rc_path.to_str().unwrap(),
                "-o",
                obj_path.to_str().unwrap(),
            ])
            .status()
            .expect("failed to run windres");
        assert!(status.success(), "windres failed");
        println!("cargo:rustc-link-arg={}", obj_path.display());
    } else if target_env == "msvc" {
        let res_path = out_dir.join("tcraft.res");
        let rc_exe = find_msvc_rc().expect("Windows SDK rc.exe not found");
        let status = Command::new(rc_exe)
            .args([
                "/nologo",
                "/fo",
                res_path.to_str().unwrap(),
                rc_path.to_str().unwrap(),
            ])
            .status()
            .expect("failed to run rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg={}", res_path.display());
    }
}

fn find_msvc_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits_bin) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for ver in versions {
            let candidate = ver.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}
