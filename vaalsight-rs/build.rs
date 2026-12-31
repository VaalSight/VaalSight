use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn parse_sdk_version_key(path: &Path) -> Vec<u32> {
    path.file_name()
        .map(|n| {
            n.to_string_lossy()
                .split('.')
                .map(|part| part.parse::<u32>().unwrap_or(0))
                .collect()
        })
        .unwrap_or_default()
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("where.exe").arg("rc.exe").output() {
        if output.status.success() {
            if let Ok(s) = String::from_utf8(output.stdout) {
                if let Some(first) = s.lines().next() {
                    let p = PathBuf::from(first.trim());
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }
    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits_root) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort_by_key(|p| parse_sdk_version_key(p));
        versions.reverse();
        for v in versions {
            let candidate = v.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn escape_rc_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

fn main() {
    println!("cargo:rerun-if-changed=../assets/vaalsight.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" {
        println!("cargo:rustc-link-lib=objc");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=AppKit");
        return;
    }

    if target_os != "windows" {
        return;
    }

    let Ok(out_dir_str) = env::var("OUT_DIR") else {
        println!("cargo:warning=OUT_DIR not set; skipping Windows resource embedding");
        return;
    };
    let out_dir = PathBuf::from(out_dir_str);
    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".to_string());
    let ver_parts: Vec<u16> = pkg_ver
        .split('.')
        .take(3)
        .map(|p| p.parse::<u16>().unwrap_or(0))
        .collect();
    let v_maj = ver_parts.first().copied().unwrap_or(1);
    let v_min = ver_parts.get(1).copied().unwrap_or(0);
    let v_pat = ver_parts.get(2).copied().unwrap_or(0);
    let ver_dotted4 = format!("{}.{}.{}.0", v_maj, v_min, v_pat);
    let ver_comma4 = format!("{},{},{},0", v_maj, v_min, v_pat);

    let manifest_path = out_dir.join("vaalsight.manifest");
    let manifest_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{ver_dotted4}" processorArchitecture="amd64" name="VaalSight.Overlay" type="win32"/>
  <description>VaalSight — Path of Exile 2 Native 0% GPU Overlay</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#
    );
    if let Err(e) = fs::write(&manifest_path, manifest_xml) {
        println!("cargo:warning=Failed to write Windows manifest: {}", e);
        return;
    }

    let ico_abs = env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("..")
        .join("assets")
        .join("vaalsight.ico");

    let rc_path = out_dir.join("vaalsight.rc");
    let res_path = out_dir.join("vaalsight.res");

    let ico_escaped = escape_rc_path(&ico_abs);
    let manifest_escaped = escape_rc_path(&manifest_path);

    let mut rc_content = String::new();
    if ico_abs.exists() {
        rc_content.push_str(&format!("1 ICON \"{}\"\n", ico_escaped));
    } else {
        println!("cargo:warning=Windows icon not found at {}", ico_abs.display());
    }
    rc_content.push_str(&format!("1 24 \"{}\"\n", manifest_escaped));
    rc_content.push_str(&format!(
        r#"1 VERSIONINFO
FILEVERSION {ver_comma4}
PRODUCTVERSION {ver_comma4}
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "VaalSight Open Source (GPL-3.0-or-later)\0"
      VALUE "FileDescription", "VaalSight — Path of Exile 2 Native 0% GPU Overlay\0"
      VALUE "FileVersion", "{pkg_ver}\0"
      VALUE "InternalName", "VaalSight\0"
      VALUE "OriginalFilename", "VaalSight.exe\0"
      VALUE "ProductName", "VaalSight\0"
      VALUE "ProductVersion", "{pkg_ver}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    ));

    if let Err(e) = fs::write(&rc_path, rc_content) {
        println!("cargo:warning=Failed to write Windows .rc file: {}", e);
        return;
    }
    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping Windows resource embedding");
        return;
    };
    match Command::new(&rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status()
    {
        Ok(s) if s.success() && res_path.exists() => {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
        Ok(s) => {
            println!(
                "cargo:warning=rc.exe ({}) exited with status {:?}",
                rc_exe.display(),
                s.code()
            );
        }
        Err(e) => {
            println!("cargo:warning=Failed to run rc.exe ({}): {}", rc_exe.display(), e);
        }
    }
}
