use crate::{builder, cdp, config, i18n, paths, sys};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

const TASK_NAME: &str = "AuraThemeDaemon";
const DEBUG_FLAG: &str = "--remote-debugging-port=0";

pub fn install(no_startup: bool) -> Result<(), String> {
    let vi = i18n::is_vi();
    let root = paths::project_root();
    let report = builder::build_payload(&root)?;
    println!(
        "{}: {:.1} KB ({} {}) {} {:.2} ms",
        if vi { "Đã build payload" } else { "Built payload" },
        report.bytes as f64 / 1024.0,
        report.presets,
        if vi { "preset" } else { "presets" },
        if vi { "trong" } else { "in" },
        report.elapsed_ms
    );

    let patched = patch_shortcuts(true);
    if vi {
        println!("Đã gắn cờ {DEBUG_FLAG} vào {patched} shortcut Antigravity");
    } else {
        println!("Patched {patched} Antigravity shortcut(s) with {DEBUG_FLAG}");
    }

    let exe = env::current_exe().map_err(|e| e.to_string())?;
    if !no_startup {
        if register_scheduled_task(&exe) {
            println!("{} '{TASK_NAME}'", if vi { "Đã đăng ký Windows Scheduled Task" } else { "Registered Windows Scheduled Task" });
        } else if create_startup_lnk(&exe) {
            println!("{}", if vi { "Đã đăng ký tự khởi động qua thư mục Startup" } else { "Registered Startup shortcut fallback" });
        } else {
            println!("{}", if vi { "Cảnh báo: không thể đăng ký tự khởi động cùng Windows" } else { "Warning: could not register startup entry" });
        }
    }

    if let Some(old) = config::read_pid() {
        if sys::is_pid_running(old) {
            let _ = sys::kill_pid(old);
        }
        config::remove_pid();
    }

    let pid = sys::spawn_detached_daemon(&exe, false)?;
    std::thread::sleep(std::time::Duration::from_millis(350));
    let mem = sys::pid_memory_kb(pid).map(|k| format!("{:.1} MB", k as f64 / 1024.0)).unwrap_or_else(|| "n/a".into());
    if vi {
        println!("Đã khởi chạy Daemon (PID {pid}, RAM {mem})");
        println!("Lưu ý: Chuột phải icon Antigravity ở khay hệ thống (System Tray) -> Quit, rồi mở lại từ shortcut 1 lần.");
    } else {
        println!("Daemon started (PID {pid}, RAM {mem})");
        println!("Note: Quit Antigravity from System Tray and reopen it from a patched shortcut once.");
    }
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    let vi = i18n::is_vi();
    if let Some(port) = cdp::discover_port() {
        let removed = cdp::destroy_all(port);
        if vi {
            println!("Đã gỡ theme đang chạy trên {removed} cửa sổ Antigravity");
        } else {
            println!("Cleaned active theme from {removed} Antigravity window(s)");
        }
    }
    if let Some(pid) = config::read_pid() {
        if sys::is_pid_running(pid) {
            let _ = sys::kill_pid(pid);
            println!("{} {pid}", if vi { "Đã dừng Daemon PID" } else { "Stopped daemon PID" });
        }
        config::remove_pid();
    }
    let _ = Command::new("schtasks").args(["/Delete", "/TN", TASK_NAME, "/F"]).output();
    if let Some(lnk) = paths::startup_lnk() {
        let _ = fs::remove_file(lnk);
    }
    let cleaned = patch_shortcuts(false);
    if vi {
        println!("Đã dọn {cleaned} shortcut Antigravity. Gỡ cài đặt hoàn tất.");
    } else {
        println!("Cleaned {cleaned} Antigravity shortcut(s). Uninstall complete.");
    }
    Ok(())
}

fn patch_shortcuts(add: bool) -> usize {
    let mut count = 0;
    for lnk in paths::shortcut_candidates() {
        if !lnk.exists() { continue; }
        if edit_shortcut(&lnk, add) { count += 1; }
    }
    count
}

fn edit_shortcut(lnk: &Path, add: bool) -> bool {
    let p = lnk.to_string_lossy().replace('\'', "''");
    let script = if add {
        format!(
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{p}');\
             if($s.Arguments -notmatch '--remote-debugging-port'){{\
               $s.Arguments=($s.Arguments+' {DEBUG_FLAG}').Trim();$s.Save();'1'\
             }}"
        )
    } else {
        format!(
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{p}');\
             if($s.Arguments -match '--remote-debugging-port=\\d+'){{\
               $s.Arguments=($s.Arguments -replace '\\s*--remote-debugging-port=\\d+','').Trim();$s.Save();'1'\
             }}"
        )
    };
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains('1'))
        .unwrap_or(false)
}

fn register_scheduled_task(exe: &Path) -> bool {
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let tr = format!("powershell -NoProfile -WindowStyle Hidden -Command \"& '{exe_str}' start\"");
    Command::new("schtasks")
        .args(["/Create", "/F", "/TN", TASK_NAME, "/SC", "ONLOGON", "/RL", "LIMITED", "/TR", &tr])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn create_startup_lnk(exe: &Path) -> bool {
    let Some(lnk) = paths::startup_lnk() else { return false };
    let l = lnk.to_string_lossy().replace('\'', "''");
    let t = exe.to_string_lossy().replace('\'', "''''");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{l}');\
         $s.TargetPath='powershell.exe';\
         $s.Arguments='-NoProfile -WindowStyle Hidden -Command \"& ''{t}'' start\"';\
         $s.WindowStyle=7;$s.Save()"
    );
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
