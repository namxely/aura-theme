use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub fn spawn_detached_daemon(exe: &Path, watch: bool) -> Result<u32, String> {
    #[cfg(windows)]
    if let Some(pid) = spawn_via_wmi(exe, watch) {
        return Ok(pid);
    }
    #[cfg(windows)]
    {
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        for flags in [CREATE_BREAKAWAY_FROM_JOB | CREATE_NO_WINDOW | DETACHED_PROCESS, CREATE_NO_WINDOW | DETACHED_PROCESS] {
            let mut cmd = Command::new(exe);
            cmd.arg("daemon");
            if watch { cmd.arg("--watch"); }
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(flags);
            if let Ok(child) = cmd.spawn() { return Ok(child.id()); }
        }
        return Err("spawn daemon failed".into());
    }
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new(exe);
        cmd.arg("daemon");
        if watch { cmd.arg("--watch"); }
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let child = cmd.spawn().map_err(|e| format!("spawn daemon: {e}"))?;
        Ok(child.id())
    }
}

#[cfg(windows)]
fn spawn_via_wmi(exe: &Path, watch: bool) -> Option<u32> {
    let e = exe.to_string_lossy().replace('\'', "''");
    let args = if watch { "daemon --watch" } else { "daemon" };
    let ps = format!(
        "$si = New-CimInstance -ClassName Win32_ProcessStartup -Property @{{ShowWindow=[uint16]0}} -ClientOnly; \
         $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{{CommandLine='\"{e}\" {args}'; ProcessStartupInformation=$si}}; \
         if ($r.ReturnValue -eq 0) {{ Write-Output $r.ProcessId }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse::<u32>().ok().filter(|&p| p > 0)
}

pub fn is_pid_running(pid: u32) -> bool {
    #[cfg(windows)]
    {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output();
        if let Ok(o) = out {
            let txt = String::from_utf8_lossy(&o.stdout);
            return txt.contains(&format!("\"{pid}\""));
        }
        false
    }
    #[cfg(not(windows))]
    {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }
}

pub fn pid_memory_kb(pid: u32) -> Option<u64> {
    #[cfg(windows)]
    {
        let o = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .ok()?;
        let line = String::from_utf8_lossy(&o.stdout);
        let last = line.trim().rsplit(',').next()?.trim_matches('"');
        let digits: String = last.chars().filter(|c| c.is_ascii_digit()).collect();
        digits.parse().ok()
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        None
    }
}

pub fn kill_pid(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        let st = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if st.success() { Ok(()) } else { Err(format!("taskkill failed for PID {pid}")) }
    }
    #[cfg(not(windows))]
    {
        let st = Command::new("kill").args(["-TERM", &pid.to_string()]).status().map_err(|e| e.to_string())?;
        if st.success() { Ok(()) } else { Err("kill failed".into()) }
    }
}

pub fn relaunch_antigravity(exe: &Path) -> bool {
    let _ = Command::new("taskkill").args(["/IM", "Antigravity.exe"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let _ = Command::new("taskkill").args(["/IM", "Antigravity.exe", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    std::thread::sleep(std::time::Duration::from_millis(500));
    Command::new(exe)
        .arg("--remote-debugging-port=0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn pick_image_dialog(title: &str) -> Result<Option<String>, String> {
    let t = title.replace('\'', "''");
    let ps = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{t}'; $d.Filter = 'Media|*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif;*.jfif;*.avif;*.mp4;*.webm;*.mov;*.m4v|All Files|*.*'; \
         $f = New-Object System.Windows.Forms.Form; $f.TopMost = $true; \
         if ($d.ShowDialog($f) -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.FileName }}"
    );
    let out = Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &ps]).output().map_err(|e| e.to_string())?;
    let picked = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(if picked.is_empty() { None } else { Some(picked) })
}

pub fn trim_working_set() {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn SetProcessWorkingSetSize(h: *mut std::ffi::c_void, min: usize, max: usize) -> i32;
        }
        unsafe {
            let h = GetCurrentProcess();
            SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
        }
    }
}
