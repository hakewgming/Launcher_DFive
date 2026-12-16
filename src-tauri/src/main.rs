#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod webview2_bootstrap {
    use std::ffi::OsStr;
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::Duration;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    const WEBVIEW2_DOWNLOAD_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
    const WEBVIEW2_CLIENT_GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

    const MB_OK: u32 = 0x0000_0000;
    const MB_OKCANCEL: u32 = 0x0000_0001;
    const MB_ICONERROR: u32 = 0x0000_0010;
    const MB_ICONINFORMATION: u32 = 0x0000_0040;
    const IDOK: i32 = 1;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn show_message_box(title: &str, message: &str, flags: u32) -> i32 {
        let w_title = to_wide(title);
        let w_msg = to_wide(message);
        unsafe { MessageBoxW(std::ptr::null_mut(), w_msg.as_ptr(), w_title.as_ptr(), flags) }
    }

    /// Checks both HKLM and HKCU (WOW6432Node and native) for Microsoft Edge WebView2 Runtime.
    pub fn is_webview2_installed() -> bool {
        let subpaths = [
            format!(r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT_GUID}"),
            format!(r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT_GUID}"),
        ];

        for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            let hkey = RegKey::predef(root);
            for path in &subpaths {
                if let Ok(key) = hkey.open_subkey_with_flags(path, KEY_READ) {
                    if let Ok(pv) = key.get_value::<String, _>("pv") {
                        let ver = pv.trim();
                        if !ver.is_empty() && ver != "0.0.0.0" {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn download_bootstrapper(dest: &PathBuf) -> Result<(), String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(120))
            .user_agent("DFive-Launcher-Bootstrap/1.0")
            .build()
            .map_err(|e| format!("Không thể khởi tạo HTTP client: {e}"))?;

        let mut resp = client
            .get(WEBVIEW2_DOWNLOAD_URL)
            .send()
            .map_err(|e| format!("Không thể kết nối tới máy chủ Microsoft (kiểm tra mạng): {e}"))?;

        if !resp.status().is_success() {
            return Err(format!(
                "Máy chủ Microsoft trả về lỗi HTTP {}",
                resp.status()
            ));
        }

        let mut file = File::create(dest)
            .map_err(|e| format!("Không thể tạo tệp cài đặt tạm {}: {e}", dest.display()))?;

        io::copy(&mut resp, &mut file)
            .map_err(|e| format!("Lỗi trong quá trình tải MicrosoftEdgeWebview2Setup.exe: {e}"))?;

        Ok(())
    }

    fn install_bootstrapper(installer: &PathBuf) -> Result<(), String> {
        let status = Command::new(installer)
            .args(["/silent", "/install"])
            .status()
            .map_err(|e| format!("Không thể chạy trình cài đặt WebView2 (có thể thiếu quyền): {e}"))?;

        if !status.success() {
            return Err(format!(
                "Trình cài đặt WebView2 kết thúc với mã lỗi {:?}.",
                status.code()
            ));
        }

        Ok(())
    }

    /// Ensures Microsoft Edge WebView2 Runtime is installed before starting Tauri.
    /// Returns `true` if ready to launch, `false` if user cancelled or installation failed.
    pub fn ensure_webview2_runtime() -> bool {
        if is_webview2_installed() {
            return true;
        }

        let consent = show_message_box(
            "DFive Launcher — Cài đặt thành phần bổ trợ",
            "Máy tính của bạn chưa cài đặt Microsoft Edge WebView2 Runtime (thành phần bắt buộc để hiển thị giao diện DFive Launcher).\n\nNhấn OK để tự động tải và cài đặt ngầm từ Microsoft (mất khoảng 15–30 giây), sau đó Launcher sẽ tự mở.",
            MB_OKCANCEL | MB_ICONINFORMATION,
        );

        if consent != IDOK {
            return false;
        }

        let temp_installer = std::env::temp_dir().join("MicrosoftEdgeWebview2Setup.exe");
        let result = download_bootstrapper(&temp_installer)
            .and_then(|_| install_bootstrapper(&temp_installer));

        // Clean up temp setup executable regardless of outcome
        let _ = std::fs::remove_file(&temp_installer);

        match result {
            Ok(()) if is_webview2_installed() => true,
            Ok(()) => {
                show_message_box(
                    "DFive Launcher — Không thể xác minh WebView2",
                    &format!(
                        "Quá trình cài đặt đã hoàn tất nhưng hệ thống chưa nhận diện được WebView2 Runtime.\n\nVui lòng tải và cài thủ công tại:\n{WEBVIEW2_DOWNLOAD_URL}\n\nSau đó mở lại DFive Launcher."
                    ),
                    MB_OK | MB_ICONERROR,
                );
                false
            }
            Err(err) => {
                show_message_box(
                    "DFive Launcher — Lỗi cài đặt WebView2 Runtime",
                    &format!(
                        "Không thể tự động tải/cài đặt Microsoft Edge WebView2 Runtime:\n{err}\n\nVui lòng kiểm tra kết nối Internet hoặc chạy quyền Administrator, hoặc tải thủ công tại:\n{WEBVIEW2_DOWNLOAD_URL}"
                    ),
                    MB_OK | MB_ICONERROR,
                );
                false
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod webview2_bootstrap {
    /// On macOS (WKWebView) and Linux (WebKitGTK), WebView2 Runtime is not used.
    pub fn ensure_webview2_runtime() -> bool {
        true
    }
}

fn main() {
    if !webview2_bootstrap::ensure_webview2_runtime() {
        return;
    }
    dfive_launcher_lib::run();
}
