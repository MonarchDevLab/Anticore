//! `--uninstall-cleanup`: run by the uninstallers, without a window, before the
//! program files are removed.

use std::path::{Path, PathBuf};

use crate::commands::{is_driver_inside, restore_network_settings_in, silent_command, SERVICE_NAME};

const FLAG: &str = "--uninstall-cleanup";
/// Tells the uninstaller, which cannot read our exit code, that cleanup failed.
const FAILURE_FILE: &str = "cleanup-failed.txt";
const STOP_COMPONENTS: &str = include_str!("../installer/stop-components.ps1");

/// Returns the exit code when this process was started for cleanup.
pub fn run_if_requested() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == FLAG) {
        return None;
    }
    let install_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let failure_file = install_dir.join(FAILURE_FILE);
    let _ = std::fs::remove_file(&failure_file);
    match cleanup(&install_dir, data_dir(&args)) {
        Ok(()) => Some(0),
        Err(error) => {
            let _ = std::fs::write(&failure_file, error);
            Some(1)
        }
    }
}

/// The MSI passes the folder because it runs us as LocalSystem.
fn data_dir(args: &[String]) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == "--data-dir")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("APPDATA")?).join("com.anticore.desktop")))
}

fn cleanup(install_dir: &Path, data_dir: Option<PathBuf>) -> Result<(), String> {
    let _ = silent_command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", STOP_COMPONENTS])
        .env("ANTICORE_STOP_DIR", install_dir)
        .env("ANTICORE_KEEP_PID", std::process::id().to_string())
        .output();
    // Written by our panic hooks; the uninstallers do not know them, so the folder would stay.
    for log in ["panic.log", "anticore-cli-panic.log"] {
        let _ = std::fs::remove_file(install_dir.join(log));
    }

    let service = windows_registry::LOCAL_MACHINE
        .open(format!("SYSTEM\\CurrentControlSet\\Services\\{SERVICE_NAME}"))
        .and_then(|key| key.get_string("ImagePath"))
        .unwrap_or_default();
    if is_driver_inside(service.trim_start_matches('"'), install_dir) {
        let _ = silent_command("sc").args(["delete", SERVICE_NAME]).output();
    }
    for task in ["Anticore", "AnticoreAutoStart"] {
        let _ = silent_command("schtasks").args(["/Delete", "/TN", task, "/F"]).output();
    }

    let data_dir = data_dir.ok_or("APPDATA is not set")?;
    restore_network_settings_in(&data_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_argument_wins_over_the_profile_folder() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(data_dir(&args(&[FLAG, "--data-dir", r"D:\a b"])), Some(PathBuf::from(r"D:\a b")));
        assert!(data_dir(&args(&[FLAG])).unwrap().ends_with("com.anticore.desktop"));
        assert!(data_dir(&args(&[FLAG, "--data-dir"])).unwrap().ends_with("com.anticore.desktop"));
    }

    #[test]
    fn service_image_path_is_matched_by_folder() {
        let image = r#""C:\Apps\Anticore\anticore-cli.exe" service-run --profile x --data-dir "C:\d""#;
        let image = image.trim_start_matches('"');
        assert!(is_driver_inside(image, Path::new(r"C:\Apps\Anticore")));
        assert!(!is_driver_inside(image, Path::new(r"C:\Apps\Other")));
    }

    #[test]
    fn stop_script_leaves_components_of_other_folders_alone() {
        let dir = std::env::temp_dir().join("anticore-no-such-folder");
        let status = silent_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", STOP_COMPONENTS])
            .env("ANTICORE_STOP_DIR", &dir)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(0));
    }
}
