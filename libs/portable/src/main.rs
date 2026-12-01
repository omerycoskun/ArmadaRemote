#![windows_subsystem = "windows"]

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use bin_reader::BinaryReader;

pub mod bin_reader;

const APPNAME_RUNTIME_ENV_KEY: &str = "ARMADAREMOTE_APPNAME";
const PACKER_MODE: &str = env!("ARMADAREMOTE_PACKER_MODE");

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn product_name() -> &'static str {
    if PACKER_MODE == "musteri" {
        "ArmadaRemote-Musteri"
    } else {
        "ArmadaRemote-Destek"
    }
}

fn launch_args() -> Vec<String> {
    if PACKER_MODE == "musteri" {
        vec!["--quick_support".to_owned()]
    } else {
        vec!["--support".to_owned()]
    }
}

fn data_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join(product_name()))
}

#[cfg(windows)]
fn single_instance_key() -> String {
    format!("Local\\ArmadaRemote-{}", product_name())
}

#[cfg(windows)]
fn acquire_single_instance() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::shared::winerror::ERROR_ALREADY_EXISTS;
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::synchapi::CreateMutexW;
    let wide: Vec<u16> = OsStr::new(&single_instance_key())
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let h = CreateMutexW(std::ptr::null_mut(), 1, wide.as_ptr());
        if h.is_null() {
            return true;
        }
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

fn setup(reader: BinaryReader, dir: &Path) -> Option<PathBuf> {
    fs::create_dir_all(dir).ok()?;
    for file in reader.files.iter() {
        file.write_to_file(&dir.to_path_buf());
    }
    let inner = dir.join(
        reader
            .exe
            .trim_start_matches("./")
            .trim_start_matches(".\\"),
    );
    let product_exe = dir.join(format!("{}.exe", product_name()));
    if inner.is_file() && inner != product_exe {
        fs::copy(&inner, &product_exe).ok()?;
    }
    if product_exe.is_file() {
        Some(product_exe)
    } else if inner.is_file() {
        Some(inner)
    } else {
        None
    }
}

#[cfg(windows)]
fn ensure_desktop_shortcut(app_exe: &Path, args: &[String]) {
    let marker = app_exe.with_extension("shortcut_ok");
    if marker.exists() {
        return;
    }
    let Some(desktop) = dirs::desktop_dir() else {
        return;
    };
    let lnk = desktop.join(format!("{}.lnk", product_name()));
    let work = app_exe.parent().unwrap_or_else(|| Path::new("."));
    let arg_str = args.join(" ");
    let vbs = format!(
        r#"Set sh = CreateObject("WScript.Shell")
Set link = sh.CreateShortcut("{}")
link.TargetPath = "{}"
link.Arguments = "{}"
link.WorkingDirectory = "{}"
link.Description = "{}"
link.Save
"#,
        lnk.display(),
        app_exe.display(),
        arg_str.replace('"', "\"\""),
        work.display(),
        product_name()
    );
    let vbs_path = std::env::temp_dir().join(format!("{}_lnk.vbs", product_name()));
    if fs::write(&vbs_path, vbs).is_err() {
        return;
    }
    use std::os::windows::process::CommandExt;
    let _ = Command::new("wscript")
        .args(["//B", "//Nologo"])
        .arg(&vbs_path)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let _ = fs::remove_file(vbs_path);
    let _ = fs::write(marker, b"1");
}

/// Returns true if the extracted inner exe is missing or differs from the one
/// embedded in this launcher (i.e. an update is available).
fn needs_update(reader: &BinaryReader, dir: &Path) -> bool {
    let product_exe = dir.join(format!("{}.exe", product_name()));
    if !product_exe.is_file() {
        return true;
    }
    let exe_rel = reader
        .exe
        .trim_start_matches("./")
        .trim_start_matches(".\\");
    let expected_md5 = reader.files.iter().find_map(|f| {
        let p = f.path.trim_start_matches("./").trim_start_matches(".\\");
        if p == exe_rel {
            Some(String::from_utf8_lossy(f.md5_code).to_string())
        } else {
            None
        }
    });
    match expected_md5 {
        Some(expected) => match fs::read(&product_exe) {
            Ok(bytes) => format!("{:x}", md5::compute(&bytes)) != expected,
            Err(_) => true,
        },
        // Couldn't determine expected md5; be safe and refresh.
        None => true,
    }
}

/// Terminates any running process whose executable lives under `dir` (the
/// AppData extraction folder). This is only used right before applying an
/// update so the locked/running inner exe can be overwritten and the new
/// version can start without hitting the single-instance guard. The launcher
/// itself runs from a different path (Desktop), so it is never affected.
#[cfg(windows)]
fn kill_stale_processes(dir: &Path) {
    use std::os::windows::process::CommandExt;
    let pattern = format!("{}\\*", dir.display()).replace('\'', "''");
    let script = format!(
        "Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -like '{}' }} | ForEach-Object {{ try {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }} catch {{}} }}",
        pattern
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn spawn_app(app_exe: &Path, args: &[String], wrapper_name: &str) -> bool {
    let work_dir = app_exe.parent().unwrap_or_else(|| Path::new("."));
    let mut cmd = Command::new(app_exe);
    cmd.current_dir(work_dir)
        .args(args)
        .env(APPNAME_RUNTIME_ENV_KEY, wrapper_name)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().is_ok()
}

#[cfg(windows)]
fn show_error(msg: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::um::winuser::{MessageBoxW, MB_ICONERROR, MB_OK};
    let text: Vec<u16> = OsStr::new(msg).encode_wide().chain(Some(0)).collect();
    let title: Vec<u16> = OsStr::new(product_name())
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn main() {
    #[cfg(windows)]
    if !acquire_single_instance() {
        return;
    }

    let wrapper = std::env::current_exe().expect("current_exe");
    let wrapper_name = wrapper
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let args = launch_args();
    let dir = match data_dir() {
        Some(d) => d,
        None => {
            #[cfg(windows)]
            show_error("Uygulama veri klasörü oluşturulamadı.");
            return;
        }
    };

    let reader = BinaryReader::default();

    // If this launcher carries a newer inner exe than what's already extracted,
    // stop any running instance first so the files can be overwritten and the
    // new build starts cleanly (otherwise the locked exe + single-instance guard
    // would silently keep the old version running).
    #[cfg(windows)]
    if needs_update(&reader, &dir) {
        kill_stale_processes(&dir);
        std::thread::sleep(std::time::Duration::from_millis(400));
    }

    let app_exe = match setup(reader, &dir) {
        Some(p) => p,
        None => {
            #[cfg(windows)]
            show_error("Uygulama dosyaları hazırlanamadı.");
            return;
        }
    };

    #[cfg(windows)]
    ensure_desktop_shortcut(&app_exe, &args);

    if !spawn_app(&app_exe, &args, &wrapper_name) {
        #[cfg(windows)]
        show_error(&format!(
            "Uygulama başlatılamadı.\n\n{}",
            app_exe.display()
        ));
    }
}
