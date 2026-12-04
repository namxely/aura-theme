use aura_theme::{builder, cdp, config, daemon, i18n, installer, paths, sys, wizard};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let res = match cmd {
        "setup" => wizard::run_setup(),
        "wallpaper" => wizard::run_pick_wallpaper(),
        "theme" => wizard::run_pick_theme(),
        "adjust" => wizard::run_adjust_look(),
        "clear-wallpaper" => wizard::run_clear_wallpaper(),
        "repair" => wizard::run_repair(),
        "install" => installer::install(args.iter().any(|a| a == "--no-startup")),
        "uninstall" => installer::uninstall(),
        "build" => cmd_build(),
        "themes" => cmd_themes(),
        "status" => cmd_status(),
        "verify" => cmd_verify(),
        "start" => cmd_start(args.iter().any(|a| a == "--watch")),
        "stop" => cmd_stop(),
        "daemon" => daemon::run(args.iter().any(|a| a == "--watch")),
        "help" | "-h" | "--help" => { print_help(); Ok(()) }
        other => Err(if i18n::is_vi() {
            format!("lệnh không hợp lệ '{other}'. Chạy 'aura-theme help'.")
        } else {
            format!("unknown command '{other}'. Run 'aura-theme help'.")
        }),
    };
    if let Err(e) = res {
        eprintln!("{}: {e}", i18n::pick("Error", "Lỗi"));
        process::exit(1);
    }
}

fn cmd_build() -> Result<(), String> {
    let vi = i18n::is_vi();
    let root = paths::project_root();
    let r = builder::build_payload(&root)?;
    println!(
        "{} {} ({:.1} KB, {} {}) {} {:.2} ms",
        if vi { "Đã build" } else { "Built" },
        paths::payload_file(&root).display(),
        r.bytes as f64 / 1024.0,
        r.presets,
        if vi { "preset" } else { "presets" },
        if vi { "trong" } else { "in" },
        r.elapsed_ms
    );
    Ok(())
}

fn cmd_themes() -> Result<(), String> {
    let root = paths::project_root();
    let list = builder::list_presets(&root)?;
    println!("{} ({}):", i18n::pick("Available Aura presets", "Danh sách preset Aura"), list.len());
    for (id, name, mode, tag) in list {
        println!("  {id:<18} [{mode:<5}] {name:<16} — {tag}");
    }
    Ok(())
}

fn cmd_status() -> Result<(), String> {
    let vi = i18n::is_vi();
    match config::read_pid() {
        Some(pid) if sys::is_pid_running(pid) => {
            let mem = sys::pid_memory_kb(pid).map(|k| format!("{:.1} MB ({k} KB)", k as f64 / 1024.0)).unwrap_or_else(|| "n/a".into());
            println!("Daemon  : {} (PID {pid}, RAM {mem})", if vi { "ĐANG CHẠY" } else { "RUNNING" });
        }
        _ => println!("Daemon  : {}", if vi { "ĐÃ DỪNG" } else { "STOPPED" }),
    }
    match cdp::discover_port() {
        Some(port) => {
            let n = cdp::list_targets(port).map(|v| v.len()).unwrap_or(0);
            if vi {
                println!("Kết nối : SẴN SÀNG tại cổng {port} ({n} cửa sổ Antigravity)");
            } else {
                println!("CDP     : READY on 127.0.0.1:{port} ({n} page target(s))");
            }
        }
        None => println!("{} : {}", if vi { "Kết nối" } else { "CDP    " }, if vi { "CHƯA PHÁT HIỆN (chọn mục [1] hoặc [6] để kết nối lại)" } else { "NOT DETECTED (run option [1] or [6])" }),
    }
    let root = paths::project_root();
    let payload = paths::payload_file(&root);
    if let Ok(meta) = std::fs::metadata(&payload) {
        println!("Payload : {:.1} KB ({})", meta.len() as f64 / 1024.0, payload.display());
    } else {
        println!("Payload : {}", if vi { "CHƯA BUILD (chạy 'aura-theme build')" } else { "NOT BUILT (run 'aura-theme build')" });
    }
    Ok(())
}

fn cmd_verify() -> Result<(), String> {
    let port = cdp::discover_port().ok_or_else(|| i18n::pick("Antigravity CDP not detected", "Chưa kết nối được Antigravity"))?;
    let targets = cdp::list_targets(port)?;
    if targets.is_empty() {
        return Err(i18n::pick("no active page targets found", "không tìm thấy cửa sổ Antigravity nào đang mở").into());
    }
    for t in targets {
        let status = cdp::verify_target(&t.ws_url)?;
        println!("[{}] {} -> {}", t.id, t.title, status);
    }
    Ok(())
}

fn cmd_start(watch: bool) -> Result<(), String> {
    let vi = i18n::is_vi();
    if let Some(pid) = config::read_pid() {
        if sys::is_pid_running(pid) {
            println!("{} (PID {pid})", if vi { "Daemon đang chạy sẵn" } else { "Daemon already running" });
            return Ok(());
        }
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let pid = sys::spawn_detached_daemon(&exe, watch)?;
    std::thread::sleep(std::time::Duration::from_millis(250));
    let mem = sys::pid_memory_kb(pid).map(|k| format!("{:.1} MB", k as f64 / 1024.0)).unwrap_or_else(|| "n/a".into());
    println!("{} (PID {pid}, RAM {mem})", if vi { "Đã khởi chạy Daemon" } else { "Daemon started" });
    Ok(())
}

fn cmd_stop() -> Result<(), String> {
    let vi = i18n::is_vi();
    if let Some(pid) = config::read_pid() {
        if sys::is_pid_running(pid) {
            sys::kill_pid(pid)?;
            config::remove_pid();
            println!("{} (PID {pid})", if vi { "Đã dừng Daemon" } else { "Stopped daemon" });
            return Ok(());
        }
        config::remove_pid();
    }
    println!("{}", if vi { "Daemon hiện không chạy" } else { "Daemon is not running" });
    Ok(())
}

fn print_help() {
    if i18n::is_vi() {
        println!(
            "aura-theme v1.0.0 — Công cụ đổi giao diện & ảnh nền cho Antigravity\n\n\
             CÁCH DÙNG:\n  aura-theme <lệnh>\n\n\
             LỆNH CHÍNH:\n  \
               setup             Cài đặt trọn gói từ A-Z (tự động kết nối, chọn màu & ảnh)\n  \
               wallpaper         Mở cửa sổ chọn ảnh nền từ máy tính\n  \
               theme             Chọn 1 trong 8 mẫu màu tối/sáng\n  \
               adjust            Chỉnh độ tối nền & độ mờ ảnh\n  \
               clear-wallpaper   Xóa ảnh nền về màu mặc định\n  \
               repair            Kiểm tra & sửa lỗi kết nối Antigravity\n  \
               uninstall         Gỡ cài đặt hoàn toàn & khôi phục giao diện gốc"
        );
    } else {
        println!(
            "aura-theme v1.0.0 — Pure-Rust theme & wallpaper engine for Antigravity IDE\n\n\
             USAGE:\n  aura-theme <command>\n\n\
             MAIN COMMANDS:\n  \
               setup             All-in-one guided setup (install, connect, theme, wallpaper)\n  \
               wallpaper         Pick a custom wallpaper image from your PC\n  \
               theme             Choose from 8 dark/light themes\n  \
               adjust            Adjust backdrop dim & wallpaper blur\n  \
               clear-wallpaper   Remove custom wallpaper\n  \
               repair            Check & fix Antigravity connection\n  \
               uninstall         Restore default UI & remove daemon/shortcuts"
        );
    }
}
