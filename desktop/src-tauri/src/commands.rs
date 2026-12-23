//! IPC komutları: arayüz <-> motor köprüsü.

use std::sync::atomic::Ordering;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use anticore_core::dto::StepDto;
use crate::service::Engine;

// ---------- DTO'lar ----------

#[derive(Serialize)]
pub struct StatusDto {
    pub running: bool,
    pub profile_id: String,
    pub packets_seen: u64,
    pub packets_touched: u64,
    pub passthrough: u64,
    /// Motorun kaç saniyedir çalıştığı; durmuşsa 0.
    pub uptime_sec: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProfileDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
    pub steps: Vec<StepDto>,
}

#[derive(Deserialize)]
pub struct ProfileInput {
    pub id: Option<String>,
    pub name: String,
    pub description: String,
    pub steps: Vec<StepDto>,
}

#[derive(Serialize)]
pub struct ProbeDto {
    pub host: String,
    pub result: String,
    pub latency_ms: Option<u128>,
}

#[derive(Deserialize)]
pub struct ProbeRequest {
    pub host: String,
}

#[derive(Serialize)]
pub struct DnsDto {
    pub servers: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DohStatusDto {
    pub enabled: bool,
    pub auto_doh_value: u32,
    pub template: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DnsHealthDto {
    pub poisoned: bool,
    pub resolved_ip: String,
    pub is_secure: bool,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AdapterDnsInfo {
    pub name: String,
    pub description: String,
    pub interface_index: u32,
    pub ipv4_servers: Vec<String>,
    pub ipv6_servers: Vec<String>,
    pub is_dhcp: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LegacyServiceDto {
    pub id: String,
    pub name: String,
    pub status: String,
    pub installed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EngineConfigDto {
    pub pasif_savunma: bool,
    pub quic_engelle: bool,
    pub lan_share: bool,
    #[serde(default = "default_all_sites")]
    pub all_sites: bool,
}

fn default_all_sites() -> bool {
    true
}

#[tauri::command]
pub fn get_engine_config(app: AppHandle) -> EngineConfigDto {
    let c = load_engine_config(&app);
    EngineConfigDto {
        pasif_savunma: c.pasif_savunma,
        quic_engelle: c.quic_engelle,
        lan_share: c.lan_share,
        all_sites: c.all_sites,
    }
}

#[tauri::command]
pub fn set_engine_config(app: AppHandle, config: EngineConfigDto) -> Result<(), String> {
    let engine = app.state::<Engine>();
    #[cfg(not(target_os = "android"))]
    if engine.running.load(Ordering::SeqCst) {
        return Err("Motor çalışırken ayar değiştirilemez; önce durdurun".into());
    }
    #[cfg(target_os = "android")]
    {
        engine.all_sites_flag.store(config.all_sites, Ordering::SeqCst);
        engine.quic_block_flag.store(config.quic_engelle, Ordering::SeqCst);
    }
    let mut ec = load_engine_config(&app);
    ec.pasif_savunma = config.pasif_savunma;
    ec.quic_engelle = config.quic_engelle;
    ec.lan_share = config.lan_share;
    ec.all_sites = config.all_sites;
    save_engine_config_internal(&app, &ec)
}

pub(crate) fn save_engine_config_internal(app: &AppHandle, config: &crate::service::EngineConfig) -> Result<(), String> {
    #[derive(serde::Serialize)]
    struct StoredConfig {
        pasif_savunma: bool,
        quic_engelle: bool,
        lan_share: bool,
        all_sites: bool,
        defense_migrated: bool,
    }
    let payload = StoredConfig {
        pasif_savunma: config.pasif_savunma,
        quic_engelle: config.quic_engelle,
        lan_share: config.lan_share,
        all_sites: config.all_sites,
        defense_migrated: true,
    };
    std::fs::write(
        config_path(app),
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("kaydedilemedi: {e}"))
}

// ---------- kurulum: servis + bağımsız çalıştırma ----------

pub const SERVICE_NAME: &str = "AnticoreService";

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Windows konsol pencerelerinin ekranda patlamasını önleyen sessiz komut oluşturucu.
pub fn silent_command(program: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Komutu root ise doğrudan, değilse parolasız `sudo -n` ile hazırlar.
#[cfg(target_os = "macos")]
fn privileged_command(program: &str) -> std::process::Command {
    if unsafe { libc::geteuid() } == 0 {
        return silent_command(program);
    }
    let mut cmd = silent_command("sudo");
    cmd.arg("-n").arg(program);
    cmd
}

/// Yalnız Anticore'un pf kurallarını siler; diğer araçların kuralları korunur.
#[cfg(target_os = "macos")]
fn clear_pf_rules() {
    let _ = privileged_command("/sbin/pfctl").args(["-a", "com.monolithworks.anticore", "-F", "all"]).output();
}

/// Motor ikili dosyasını bulur ve mutlak/temiz bir dosya yoluna çözümler.
/// GUI panel ikili dosyasını asla motor olarak kabul etmez.
fn find_motor_exe(_app: &AppHandle) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe().ok();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(ref exe) = current_exe {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("anticore-cli.exe"));
            candidates.push(dir.join("anticore-cli"));
            candidates.push(dir.join("bin").join("anticore.exe"));
            candidates.push(dir.join("bin").join("anticore"));
            candidates.push(dir.join("engine").join("target").join("release").join("anticore.exe"));
            candidates.push(dir.join("engine").join("target").join("release").join("anticore"));
            candidates.push(dir.join("dist").join("anticore-cli.exe"));
            candidates.push(dir.join("dist").join("anticore-cli"));
            candidates.push(dir.join("anticore.exe"));
            candidates.push(dir.join("anticore"));
            if let Some(bundle_dir) = dir.parent() {
                candidates.push(bundle_dir.join("Resources").join("anticore-cli"));
                candidates.push(bundle_dir.join("Resources").join("anticore-cli.exe"));
                candidates.push(bundle_dir.join("Resources").join("anticore"));
            }
            if let Some(parent) = dir.parent() {
                candidates.push(parent.join("anticore-cli.exe"));
                candidates.push(parent.join("anticore-cli"));
                candidates.push(parent.join("bin").join("anticore.exe"));
                candidates.push(parent.join("bin").join("anticore"));
                candidates.push(parent.join("engine").join("target").join("release").join("anticore.exe"));
                candidates.push(parent.join("engine").join("target").join("release").join("anticore"));
                candidates.push(parent.join("dist").join("anticore-cli.exe"));
                candidates.push(parent.join("dist").join("anticore-cli"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("anticore-cli.exe"));
        candidates.push(cwd.join("anticore-cli"));
        candidates.push(cwd.join("bin").join("anticore.exe"));
        candidates.push(cwd.join("bin").join("anticore"));
        candidates.push(cwd.join("anticore").join("anticore-cli.exe"));
        candidates.push(cwd.join("anticore").join("anticore-cli"));
        candidates.push(cwd.join("anticore").join("bin").join("anticore.exe"));
        candidates.push(cwd.join("anticore").join("bin").join("anticore"));
    }
    // Tauri resource dizini
    if let Ok(res_dir) = _app.path().resource_dir() {
        candidates.push(res_dir.join("anticore-cli.exe"));
        candidates.push(res_dir.join("anticore-cli"));
        candidates.push(res_dir.join("bin").join("anticore.exe"));
        candidates.push(res_dir.join("bin").join("anticore"));
        candidates.push(res_dir.join("anticore.exe"));
        candidates.push(res_dir.join("anticore"));
    }
    // macOS standart sistem yolları
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/usr/local/bin/anticore"));
        candidates.push(PathBuf::from("/opt/homebrew/bin/anticore"));
        candidates.push(PathBuf::from("/Applications/Anticore.app/Contents/MacOS/anticore-cli"));
        candidates.push(PathBuf::from("/Applications/Anticore.app/Contents/Resources/anticore-cli"));
    }
    for rel in [
        "anticore-cli.exe",
        "anticore-cli",
        "bin/anticore.exe",
        "bin/anticore",
        "../Resources/anticore-cli",
        "../Resources/anticore-cli.exe",
        "engine/target/release/anticore.exe",
        "engine/target/release/anticore",
        "dist/anticore-cli.exe",
        "dist/anticore-cli",
        "../../engine/target/release/anticore.exe",
        "../../engine/target/release/anticore",
        "../../../engine/target/release/anticore.exe",
        "../../../engine/target/release/anticore",
    ] {
        if let Some(ref exe) = current_exe {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(rel));
            }
        }
        candidates.push(PathBuf::from(rel));
    }
    candidates.retain(|p| {
        if !p.is_file() {
            return false;
        }
        // Panelin kendisini motor olarak kabul etmeyi kesinlikle engelle
        if let Some(ref cur) = current_exe {
            if let (Ok(c1), Ok(c2)) = (p.canonicalize(), cur.canonicalize()) {
                if c1 == c2 {
                    return false;
                }
            }
        }
        // GUI dosyası (> 5MB) motor olamaz (CLI ~370KB'dır)
        if let Ok(meta) = p.metadata() {
            if meta.len() > 5 * 1024 * 1024 {
                return false;
            }
        }
        true
    });

    let found = candidates
        .into_iter()
        .next()
        .ok_or_else(|| "anticore-cli.exe bulunamadı (CLI motor dosyası panel yanında olmalı)".to_string())?;

    let resolved_path = if let Ok(canon) = found.canonicalize() {
        let s = canon.to_string_lossy().to_string();
        let clean = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
        PathBuf::from(clean)
    } else {
        found
    };

    // Windows altında WinDivert.dll ve WinDivert64.sys motorun yanında değilse kopyala
    #[cfg(windows)]
    if let Some(motor_dir) = resolved_path.parent() {
        let dll = motor_dir.join("WinDivert.dll");
        let sys = motor_dir.join("WinDivert64.sys");
        if !dll.is_file() || !sys.is_file() {
            let search_sources = [
                current_exe.as_ref().and_then(|e| e.parent().map(|p| p.to_path_buf())),
                _app.path().resource_dir().ok(),
                std::env::current_dir().ok(),
                std::env::current_dir().ok().map(|d| d.join("bin")),
                std::env::current_dir().ok().map(|d| d.join("vendor").join("windows")),
            ];
            for src_dir in search_sources.iter().flatten() {
                let s_dll = src_dir.join("WinDivert.dll");
                let s_sys = src_dir.join("WinDivert64.sys");
                if s_dll.is_file() && !dll.is_file() {
                    let _ = std::fs::copy(&s_dll, &dll);
                }
                if s_sys.is_file() && !sys.is_file() {
                    let _ = std::fs::copy(&s_sys, &sys);
                }
            }
        }
    }

    Ok(resolved_path)
}

fn sc_query(service: &str) -> String {
    #[cfg(windows)]
    {
        silent_command("sc")
            .args(["query", service])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        let _ = service;
        String::new()
    }
}

#[derive(Serialize)]
pub struct SetupStatusDto {
    pub service_installed: bool,
    pub service_running: bool,
    pub detached_running: bool,
}

fn is_detached_running(app: &AppHandle) -> bool {
    let pid_file = app_dir(app).join("detached.pid");
    if !pid_file.is_file() {
        return false;
    }
    let Ok(s) = std::fs::read_to_string(&pid_file) else {
        return false;
    };
    let Some(pid) = s.trim().parse::<u32>().ok() else {
        return false;
    };

    #[cfg(target_os = "macos")]
    let alive = {
        let status = silent_command("ps").args(["-p", &pid.to_string()]).status();
        status.map(|s| s.success()).unwrap_or(false)
    };

    #[cfg(windows)]
    let alive = {
        silent_command("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .map(|o| {
                let out = String::from_utf8_lossy(&o.stdout).to_lowercase();
                out.contains("anticore")
            })
            .unwrap_or(false)
    };

    #[cfg(all(not(windows), not(target_os = "macos")))]
    let alive = false;

    if !alive {
        let _ = std::fs::remove_file(&pid_file);
        let _ = std::fs::remove_file(app_dir(app).join("detached-stats.json"));
    }
    alive
}

use std::sync::atomic::{AtomicU64, AtomicU8};

static BG_STATUS_CACHE_TS_MS: AtomicU64 = AtomicU64::new(0);
// Bit 0: service_installed, Bit 1: service_running, Bit 2: detached_running
static BG_STATUS_CACHE_FLAGS: AtomicU8 = AtomicU8::new(0);

pub(crate) fn invalidate_bg_status_cache() {
    BG_STATUS_CACHE_TS_MS.store(0, Ordering::SeqCst);
}

fn query_bg_status_cached(app: &AppHandle) -> (bool, bool, bool) {
    let now = chrono_like_id();
    let last = BG_STATUS_CACHE_TS_MS.load(Ordering::Relaxed);
    if last > 0 && now.saturating_sub(last) < 3000 {
        let flags = BG_STATUS_CACHE_FLAGS.load(Ordering::Relaxed);
        return (
            (flags & 1) != 0,
            (flags & 2) != 0,
            (flags & 4) != 0,
        );
    }

    #[cfg(target_os = "android")]
    let (service_installed, service_running) = (false, crate::android_bridge::is_vpn_running());

    #[cfg(target_os = "macos")]
    let (service_installed, service_running) = {
        let plist_path = std::path::Path::new("/Library/LaunchDaemons/com.monolithworks.anticore.plist");
        let installed = plist_path.exists();
        let running = if installed {
            silent_command("launchctl")
                .args(["list", "com.monolithworks.anticore"])
                .output()
                .ok()
                .map(|o| {
                    if !o.status.success() {
                        return false;
                    }
                    let s = String::from_utf8_lossy(&o.stdout);
                    !s.contains("\"PID\" = 0;") && (s.contains("\"PID\"") || s.split_whitespace().next().map(|p| p != "-").unwrap_or(false))
                })
                .unwrap_or(false)
        } else {
            false
        };
        (installed, running)
    };

    #[cfg(windows)]
    let (service_installed, service_running) = {
        let q = sc_query(SERVICE_NAME);
        let installed = q.contains("SERVICE_NAME:") && !q.contains("1060");
        let running = installed && q.contains("RUNNING");
        (installed, running)
    };

    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "android")))]
    let (service_installed, service_running) = (false, false);

    let detached_running = if !service_running {
        is_detached_running(app)
    } else {
        false
    };

    let mut flags = 0u8;
    if service_installed { flags |= 1; }
    if service_running { flags |= 2; }
    if detached_running { flags |= 4; }
    BG_STATUS_CACHE_FLAGS.store(flags, Ordering::Relaxed);
    BG_STATUS_CACHE_TS_MS.store(now, Ordering::Relaxed);

    (service_installed, service_running, detached_running)
}

pub fn get_setup_status_sync(app: AppHandle) -> Result<SetupStatusDto, String> {
    #[cfg(target_os = "macos")]
    {
        let plist_path = std::path::Path::new("/Library/LaunchDaemons/com.monolithworks.anticore.plist");
        let service_installed = plist_path.exists();
        let service_running = if service_installed {
            let out = silent_command("launchctl")
                .args(["list", "com.monolithworks.anticore"])
                .output()
                .ok();
            out.map(|o| {
                if !o.status.success() {
                    return false;
                }
                let s = String::from_utf8_lossy(&o.stdout);
                !s.contains("\"PID\" = 0;") && (s.contains("\"PID\"") || s.split_whitespace().next().map(|p| p != "-").unwrap_or(false))
            }).unwrap_or(false)
        } else {
            false
        };
        let detached_running = is_detached_running(&app);

        return Ok(SetupStatusDto {
            service_installed,
            service_running,
            detached_running,
        });
    }

    #[cfg(windows)]
    {
        let output = silent_command("sc").args(["query", SERVICE_NAME]).output()
            .map_err(|e| format!("Servis durumu sorgulanamadı: {e}"))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{stdout} {stderr}");

        // Windows 1060: ERROR_SERVICE_DOES_NOT_EXIST (servis kurulu değil, bu bir hata değildir)
        let not_installed = combined.contains("1060") || output.status.code() == Some(1060);

        if !output.status.success() && !not_installed {
            return Err(format!("Servis durumu sorgulanamadı: {combined}"));
        }
        let service_installed = !not_installed && stdout.contains("SERVICE_NAME:");
        let service_running = service_installed && stdout.contains("RUNNING");
        let detached_running = is_detached_running(&app);

        let mut flags = 0u8;
        if service_installed { flags |= 1; }
        if service_running { flags |= 2; }
        if detached_running { flags |= 4; }
        BG_STATUS_CACHE_FLAGS.store(flags, Ordering::Relaxed);
        BG_STATUS_CACHE_TS_MS.store(chrono_like_id(), Ordering::Relaxed);

        Ok(SetupStatusDto {
            service_installed,
            service_running,
            detached_running,
        })
    }

    #[cfg(target_os = "android")]
    {
        let service_running = crate::android_bridge::is_vpn_running();
        Ok(SetupStatusDto {
            service_installed: false,
            service_running,
            detached_running: false,
        })
    }

    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "android")))]
    {
        let _ = app;
        Ok(SetupStatusDto {
            service_installed: false,
            service_running: false,
            detached_running: false,
        })
    }
}

#[tauri::command]
pub async fn get_setup_status(app: AppHandle) -> Result<SetupStatusDto, String> {
    tokio::task::spawn_blocking(move || get_setup_status_sync(app))
        .await
        .map_err(|e| e.to_string())?
}

pub fn install_service_sync(app: AppHandle, profile_id: String) -> Result<(), String> {
    invalidate_bg_status_cache();
    #[cfg(target_os = "android")]
    {
        let _ = (app, profile_id);
        return Err("Sistem servisi Android platformunda desteklenmez; VpnService kullanılmaktadır".into());
    }

    if !is_running_as_admin() {
        return Err("Sistem servisi kurmak için uygulamanın Yönetici / root olarak çalıştırılması gerekir.".into());
    }

    if app.state::<Engine>().running.load(Ordering::SeqCst) || is_detached_running(&app) {
        return Err("Önce çalışan panel veya bağımsız motoru durdurun.".into());
    }
    resolve_steps(&app, &profile_id)?;
    if !profile_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err("Servis profili kimliği geçersiz.".into());
    }
    if get_setup_status_sync(app.clone())?.service_installed {
        return Err("Servis zaten kurulu. Yeniden kurmadan önce kaldırın.".into());
    }
    let motor = find_motor_exe(&app)?;
    let data_dir = app_dir(&app);
    let exe_str = motor.to_string_lossy().to_string();
    let dir_str = data_dir.to_string_lossy().to_string();

    #[cfg(target_os = "macos")]
    {
        let plist_path = std::path::Path::new("/Library/LaunchDaemons/com.monolithworks.anticore.plist");
        let plist_content = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.monolithworks.anticore</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>run</string>
        <string>--profile</string>
        <string>{}</string>
        <string>--data-dir</string>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/var/log/anticore.log</string>
    <key>StandardErrorPath</key>
    <string>/var/log/anticore.err</string>
</dict>
</plist>
"#,
            exe_str, profile_id, dir_str
        );
        std::fs::write(plist_path, plist_content).map_err(|e| format!("Plist yazılamadı: {e}"))?;
        let _ = silent_command("chmod").args(["644", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output();
        let _ = silent_command("chown").args(["root:wheel", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output();
        let out = silent_command("launchctl").args(["load", "-w", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output()
            .map_err(|e| format!("launchctl load başarısız: {e}"))?;
        if !out.status.success() {
            return Err(format!("launchctl load hatası: {}", String::from_utf8_lossy(&out.stderr)));
        }
        invalidate_bg_status_cache();
        app.emit("log", format!("[+] macOS LaunchDaemon kuruldu ve başlatıldı (profil={profile_id})")).ok();
        return Ok(());
    }

    #[cfg(windows)]
    {
        // sc create komutunu CMD üzerinden tırnakları tam koruyarak çalıştır
        let create_cmd = format!(
            "sc.exe create {} binPath= \"\\\"{}\\\" service-run --profile {} --data-dir \\\"{}\\\"\" start= auto",
            SERVICE_NAME, exe_str, profile_id, dir_str
        );
        let out = silent_command("cmd")
            .args(["/C", &create_cmd])
            .output()
            .map_err(|e| format!("sc çalıştırılamadı: {e}"))?;

        if !out.status.success() {
            return Err(format!(
                "servis oluşturulamadı: {} {}",
                String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)
            ));
        }
        let desc_cmd = format!(
            "sc.exe description {} \"Anticore DPI Paket Filtreleme ve Koruma Servisi\"",
            SERVICE_NAME
        );
        let _ = silent_command("cmd").args(["/C", &desc_cmd]).output();

        let start = silent_command("sc")
            .args(["start", SERVICE_NAME])
            .output()
            .map_err(|e| format!("sc start başarısız: {e}"))?;
        if !start.status.success() {
            let err = String::from_utf8_lossy(&start.stderr).trim().to_string();
            let out_msg = String::from_utf8_lossy(&start.stdout).trim().to_string();
            let msg = if !err.is_empty() { err } else { out_msg };
            return Err(format!("servis başlatılamadı: {msg} (Başka DPI servisi çakışıyor olabilir)"));
        }
        invalidate_bg_status_cache();
        app.emit("log", format!("[+] servis kuruldu ve başlatıldı (profil={profile_id})"))
            .ok();
        Ok(())
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = app;
        let _ = profile_id;
        let _ = exe_str;
        let _ = dir_str;
        Err("Bu işletim sisteminde arka plan servisi kurulumu desteklenmiyor.".into())
    }
}

#[tauri::command]
pub async fn install_service(app: AppHandle, profile_id: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || install_service_sync(app, profile_id))
        .await
        .map_err(|e| e.to_string())?
}

pub fn uninstall_service_sync(app: AppHandle) -> Result<(), String> {
    invalidate_bg_status_cache();
    #[cfg(target_os = "android")]
    {
        let _ = app;
        return Err("Sistem servisi Android platformunda desteklenmez".into());
    }

    if !is_running_as_admin() {
        return Err("Servisi kaldırmak için uygulamanın Yönetici / root olarak çalıştırılması gerekir.".into());
    }

    #[cfg(target_os = "macos")]
    {
        let plist_path = std::path::Path::new("/Library/LaunchDaemons/com.monolithworks.anticore.plist");
        if plist_path.exists() {
            let _ = silent_command("launchctl").args(["unload", "-w", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output();
            let _ = std::fs::remove_file(plist_path);
        }
        let _ = silent_command("pkill").args(["-9", "-f", "anticore-cli"]).output();
        clear_pf_rules();
        invalidate_bg_status_cache();
        app.emit("log", "[-] macOS LaunchDaemon kaldırıldı".to_string()).ok();
        return Ok(());
    }

    #[cfg(windows)]
    {
        let _ = silent_command("sc").args(["stop", SERVICE_NAME]).output();
        std::thread::sleep(std::time::Duration::from_millis(1000));
        let out = silent_command("sc")
            .args(["delete", SERVICE_NAME])
            .output()
            .map_err(|e| format!("sc delete başarısız: {e}"))?;
        if !out.status.success() {
            let combined = format!("{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            if !combined.contains("1060") {
                return Err("servis kaldırılamadı (kurulu olmayabilir)".into());
            }
        }
        invalidate_bg_status_cache();
        app.emit("log", "[-] servis kaldırıldı".to_string()).ok();
        Ok(())
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = app;
        Err("Bu işletim sisteminde servis kaldırma desteklenmiyor.".into())
    }
}

#[tauri::command]
pub async fn uninstall_service(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || uninstall_service_sync(app))
        .await
        .map_err(|e| e.to_string())?
}

pub fn detached_start_sync(app: AppHandle, profile_id: String) -> Result<(), String> {
    invalidate_bg_status_cache();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = app;
        let _ = profile_id;
        return Err("Bu platformda bağımsız motor modu desteklenmiyor.".into());
    }

    #[cfg(any(windows, target_os = "macos"))]
    {
        use std::process::Stdio;

    if !is_running_as_admin() {
        return Err("Bağımsız motor çalıştırmak için uygulamanın Yönetici / root olarak çalıştırılması gerekir.".into());
    }

    if app.state::<Engine>().running.load(Ordering::SeqCst) {
        return Err("Panel motoru çalışıyor; önce onu durdurun".into());
    }
    if is_detached_running(&app) {
        return Err("Bağımsız motor zaten çalışıyor.".into());
    } else {
        // Eski/ölü PID ve istatistik dosyasını temizle
        let _ = std::fs::remove_file(app_dir(&app).join("detached.pid"));
        let _ = std::fs::remove_file(app_dir(&app).join("detached-stats.json"));
    }
    resolve_steps(&app, &profile_id)?;
    if get_setup_status_sync(app.clone())?.service_installed {
        return Err("Servis kurulu; çakışmayı önlemek için önce servisi kaldırın".into());
    }

    let motor = find_motor_exe(&app)?;
    let data_dir = app_dir(&app);
    let work_dir = motor.parent().unwrap_or(&data_dir);

    let log_path = data_dir.join("detached-startup.log");
    let log = std::fs::File::create(&log_path).map_err(|e| format!("Motor günlüğü açılamadı: {e}"))?;
    let error_log = log.try_clone().map_err(|e| e.to_string())?;

    #[cfg(target_os = "macos")]
    let mut cmd = if unsafe { libc::geteuid() } == 0 {
        silent_command(&motor.to_string_lossy())
    } else {
        let mut c = silent_command("sudo");
        c.arg("-n").arg(&motor);
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut cmd = silent_command(&motor.to_string_lossy());

    cmd.current_dir(work_dir)
        .args(["run", "--profile", &profile_id, "--data-dir"])
        .arg(&data_dir)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(error_log));

    let mut child = cmd.spawn().map_err(|e| format!("motor başlatılamadı: {e}"))?;
    let mut ready = false;
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let output = std::fs::read_to_string(&log_path).unwrap_or_default();
        if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
            return Err(format!("Motor başlangıçta kapandı ({exit}): {output}"));
        }
        if output.contains("[+] aktif. Ctrl+C ile durdurun.") {
            ready = true;
            break;
        }
    }
    if !ready {
        #[cfg(target_os = "macos")]
        {
            // sudo forwards SIGTERM to the engine but cannot forward SIGKILL,
            // which would leave the engine running without an owner.
            let _ = privileged_command("/bin/kill").args(["-15", &child.id().to_string()]).status();
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = child.kill();
        }
        let _ = child.wait();
        #[cfg(target_os = "macos")]
        clear_pf_rules();
        return Err("Motor 5 saniye içinde hazır olmadı; başlangıç iptal edildi.".into());
    }

    std::fs::write(
        app_dir(&app).join("detached.pid"),
        child.id().to_string(),
    )
    .map_err(|e| {
        let _ = child.kill();
        let _ = child.wait();
        format!("Motor PID kaydı yazılamadı: {e}")
    })?;
    if let Ok(mut lock) = app.state::<Engine>().profile_id.lock() {
        *lock = profile_id.clone();
    }
    drop(child);
    invalidate_bg_status_cache();
    app.emit(
        "log",
        format!("[+] motor aktif (profil={profile_id})"),
    )
    .ok();
    app.emit("status_changed", true).ok();
        Ok(())
    }
}

#[tauri::command]
pub async fn detached_start(app: AppHandle, profile_id: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || detached_start_sync(app, profile_id))
        .await
        .map_err(|e| e.to_string())?
}

pub fn detached_stop_sync(app: AppHandle) -> Result<(), String> {
    invalidate_bg_status_cache();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = app;
        return Err("Bu platformda bağımsız motor modu desteklenmiyor.".into());
    }

    #[cfg(any(windows, target_os = "macos"))]
    {
        if !is_running_as_admin() {
            return Err("Bağımsız motoru durdurmak için uygulamanın Yönetici / root olarak çalıştırılması gerekir.".into());
        }

        let pid_file = app_dir(&app).join("detached.pid");
        let pid = std::fs::read_to_string(&pid_file)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .ok_or_else(|| "çalışan bağımsız motor bulunamadı".to_string())?;

        #[cfg(target_os = "macos")]
        {
            let out = privileged_command("/bin/kill")
                .args(["-15", &pid.to_string()])
                .output()
                .map_err(|e| format!("kill başarısız: {e}"))?;
            if !out.status.success() {
                let _ = privileged_command("/bin/kill").args(["-9", &pid.to_string()]).output();
            }
            clear_pf_rules();
            let _ = std::fs::remove_file(&pid_file);
            let _ = std::fs::remove_file(app_dir(&app).join("detached-stats.json"));
            invalidate_bg_status_cache();
            app.emit("log", "[*] motor durduruldu".to_string()).ok();
            app.emit("status_changed", false).ok();
            return Ok(());
        }

        #[cfg(windows)]
        {
            // Ask first so that captured packets are sent on. An engine from an
            // older release ignores the request and is ended below.
            let request = app_dir(&app).join(anticore_core::config::STOP_REQUEST_FILE);
            if std::fs::write(&request, "").is_ok() {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
                while std::time::Instant::now() < deadline && is_detached_running(&app) {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                let _ = std::fs::remove_file(&request);
            }
            if !is_detached_running(&app) {
                invalidate_bg_status_cache();
                app.emit("log", "[*] bağımsız motor durduruldu".to_string()).ok();
                return Ok(());
            }
            let out = silent_command("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .output()
                .map_err(|e| format!("taskkill başarısız: {e}"))?;
            let out_str = format!("{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            if out.status.success() || out_str.contains("bulunamadı") || out_str.to_lowercase().contains("not found") {
                let _ = std::fs::remove_file(&pid_file);
                let _ = std::fs::remove_file(app_dir(&app).join("detached-stats.json"));
                invalidate_bg_status_cache();
                app.emit("log", "[*] bağımsız motor durduruldu".to_string()).ok();
                Ok(())
            } else {
                Err(format!("Motor sonlandırılamadı: {out_str}"))
            }
        }
    }
}

#[tauri::command]
pub async fn detached_stop(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || detached_stop_sync(app))
        .await
        .map_err(|e| e.to_string())?
}

// ---------- yardımcılar ----------

fn app_dir(app: &AppHandle) -> PathBuf {
    let dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn blacklist_path(app: &AppHandle) -> PathBuf {
    app_dir(app).join("blacklist.txt")
}

fn passthrough_path(app: &AppHandle) -> PathBuf {
    app_dir(app).join("passthrough.txt")
}

fn load_passthrough_file(app: &AppHandle) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(passthrough_path(app)) else {
        return Vec::new();
    };
    let mut list: Vec<String> = text
        .lines()
        .map(|l| l.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|l| !l.is_empty() && l.contains('.') && !l.contains(' '))
        .collect();
    list.sort();
    list.dedup();
    list
}

fn sync_passthrough_from_disk(app: &AppHandle, engine: &Engine) {
    let disk = load_passthrough_file(app);
    if let Ok(mut set) = engine.passthrough_domains.write() {
        for d in disk {
            set.insert(d);
        }
    }
}

fn profiles_path(app: &AppHandle) -> PathBuf {
    app_dir(app).join("profiles.json")
}

fn config_path(app: &AppHandle) -> PathBuf {
    app_dir(app).join("config.json")
}

/// Motor yapılandırması: dosyadan okur, yoksa varsayılan döner.
pub(crate) fn load_engine_config(app: &AppHandle) -> crate::service::EngineConfig {
    let defaults = crate::service::EngineConfig::default();
    let p = config_path(app);
    let Ok(text) = std::fs::read_to_string(&p) else {
        if let Ok(serialized) = serde_json::to_string_pretty(&defaults) {
            let _ = std::fs::write(&p, serialized);
        }
        return defaults;
    };
    #[derive(Deserialize, Serialize)]
    struct Raw {
        pasif_savunma: Option<bool>,
        quic_engelle: Option<bool>,
        lan_share: Option<bool>,
        all_sites: Option<bool>,
        defense_migrated: Option<bool>,
    }
    match serde_json::from_str::<Raw>(&text) {
        Ok(r) => {
            let migrated = r.defense_migrated.unwrap_or(false);
            let mut cfg = crate::service::EngineConfig {
                pasif_savunma: r.pasif_savunma.unwrap_or(defaults.pasif_savunma),
                quic_engelle: r.quic_engelle.unwrap_or(defaults.quic_engelle),
                lan_share: r.lan_share.unwrap_or(defaults.lan_share),
                all_sites: r.all_sites.unwrap_or(defaults.all_sites),
            };
            if !migrated {
                // Eski sürümlerde pasif_savunma ve quic_engelle false kalmış kurulumlarda
                // video/oynatıcı karadeliklerini ve RST kesintilerini önlemek için etkinleştir
                cfg.pasif_savunma = true;
                cfg.quic_engelle = true;
                let updated = Raw {
                    pasif_savunma: Some(cfg.pasif_savunma),
                    quic_engelle: Some(cfg.quic_engelle),
                    lan_share: Some(cfg.lan_share),
                    all_sites: Some(cfg.all_sites),
                    defense_migrated: Some(true),
                };
                if let Ok(serialized) = serde_json::to_string_pretty(&updated) {
                    let _ = std::fs::write(&p, serialized);
                }
            }
            cfg
        }
        Err(_) => defaults,
    }
}

/// Hedef listesini yükler; "tüm siteler" ayarı açıksa eşleşme kapsamını genişletir.
fn load_blacklist(app: &AppHandle) -> anticore_core::config::Blacklist {
    let mut bl = load_blacklist_list(app);
    bl.set_target_all(load_engine_config(app).all_sites);
    bl.set_exemptions(&load_passthrough_file(app).join("\n"));
    bl
}

fn load_blacklist_list(app: &AppHandle) -> anticore_core::config::Blacklist {
    let p = blacklist_path(app);
    if !p.exists() {
        let _ = std::fs::write(&p, anticore_core::config::DEFAULT_BLACKLIST);
        return anticore_core::config::Blacklist::from_lines(anticore_core::config::DEFAULT_BLACKLIST);
    }

    let Ok(text) = std::fs::read_to_string(&p) else {
        return anticore_core::config::Blacklist::from_lines(anticore_core::config::DEFAULT_BLACKLIST);
    };

    let current_bl = anticore_core::config::Blacklist::from_lines(&text);
    let default_bl = anticore_core::config::Blacklist::from_lines(anticore_core::config::DEFAULT_BLACKLIST);

    // Mevcut listede yer almayan yeni varsayılan ve video/medya CDN alan adlarını tespit et
    let mut missing = Vec::new();
    for d in default_bl.iter() {
        if !current_bl.matches(d.as_bytes()) {
            missing.push(d.clone());
        }
    }

    if !missing.is_empty() {
        missing.sort();
        let mut updated_text = text;
        if !updated_text.ends_with('\n') {
            updated_text.push('\n');
        }
        updated_text.push_str("\n# --- Güncellenen Çekirdek Varsayılanlar & Medya CDN'leri ---\n");
        for d in &missing {
            updated_text.push_str(d);
            updated_text.push('\n');
        }
        if std::fs::write(&p, &updated_text).is_ok() {
            app.emit("log", format!("[+] {} eksik çekirdek ve medya CDN hedefi listeye otomatik eklendi", missing.len())).ok();
            return anticore_core::config::Blacklist::from_lines(&updated_text);
        }
    }

    current_bl
}

fn load_custom_profiles(app: &AppHandle) -> Vec<ProfileDto> {
    let Ok(text) = std::fs::read_to_string(profiles_path(app)) else {
        return vec![];
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub(crate) fn resolve_steps(app: &AppHandle, profile_id: &str) -> Result<Vec<anticore_core::strategy::Step>, String> {
    // Önce builtin, yoksa custom
    if let Some(p) = anticore_core::profile::find_profile(profile_id) {
        return Ok(p.steps);
    }
    for p in load_custom_profiles(app) {
        if p.id == profile_id {
            return anticore_core::dto::steps_from_dto(&p.steps);
        }
    }
    Err(format!("profil bulunamadı: {profile_id}"))
}

// ---------- durum ----------

pub fn get_status_sync(app: AppHandle) -> StatusDto {
    let engine = app.state::<Engine>();
    let panel_running = engine.running.load(Ordering::SeqCst);
    let (service_running, detached_running) = if !panel_running {
        let (_installed, srv_run, det_run) = query_bg_status_cached(&app);
        (srv_run, det_run)
    } else {
        (false, false)
    };

    let running = panel_running || service_running || detached_running;
    let safe_profile = engine
        .profile_id
        .lock()
        .map(|p| p.clone())
        .unwrap_or_else(|_| "universal".into());

    let (profile_id, seen, touched, pass, uptime) = if panel_running {
        (
            safe_profile,
            engine.stats.packets_seen.load(Ordering::Relaxed),
            engine.stats.packets_touched.load(Ordering::Relaxed),
            engine.stats.passthrough.load(Ordering::Relaxed),
            engine.uptime_sec(),
        )
    } else if detached_running {
        let stats_file = app_dir(&app).join("detached-stats.json");
        let (file_prof, s, t, p, u) = if let Ok(content) = std::fs::read_to_string(&stats_file) {
            #[derive(Deserialize)]
            struct DetachedStats {
                profile_id: Option<String>,
                packets_seen: Option<u64>,
                packets_touched: Option<u64>,
                passthrough: Option<u64>,
                uptime_sec: Option<u64>,
            }
            if let Ok(parsed) = serde_json::from_str::<DetachedStats>(&content) {
                (
                    parsed.profile_id.filter(|p| !p.is_empty() && p != "detached"),
                    parsed.packets_seen.unwrap_or(0),
                    parsed.packets_touched.unwrap_or(0),
                    parsed.passthrough.unwrap_or(0),
                    parsed.uptime_sec.unwrap_or(0),
                )
            } else {
                (None, 0, 0, 0, 0)
            }
        } else {
            (None, 0, 0, 0, 0)
        };
        (file_prof.unwrap_or(safe_profile), s, t, p, u)
    } else if service_running {
        let stats_file = app_dir(&app).join("detached-stats.json");
        let (file_prof, s, t, p, u) = if let Ok(content) = std::fs::read_to_string(&stats_file) {
            #[derive(Deserialize)]
            struct DetachedStats {
                profile_id: Option<String>,
                packets_seen: Option<u64>,
                packets_touched: Option<u64>,
                passthrough: Option<u64>,
                uptime_sec: Option<u64>,
            }
            if let Ok(parsed) = serde_json::from_str::<DetachedStats>(&content) {
                (
                    parsed.profile_id.filter(|p| !p.is_empty() && p != "service"),
                    parsed.packets_seen.unwrap_or(0),
                    parsed.packets_touched.unwrap_or(0),
                    parsed.passthrough.unwrap_or(0),
                    parsed.uptime_sec.unwrap_or(0),
                )
            } else {
                (None, 0, 0, 0, 0)
            }
        } else {
            (None, 0, 0, 0, 0)
        };
        (file_prof.unwrap_or_else(|| "service".into()), s, t, p, u)
    } else {
        (safe_profile, 0, 0, 0, 0)
    };

    StatusDto {
        running,
        profile_id,
        packets_seen: seen,
        packets_touched: touched,
        passthrough: pass,
        uptime_sec: uptime,
    }
}

#[tauri::command]
pub async fn get_status(app: AppHandle) -> StatusDto {
    tokio::task::spawn_blocking(move || get_status_sync(app))
        .await
        .unwrap_or(StatusDto {
            running: false,
            profile_id: "universal".into(),
            packets_seen: 0,
            packets_touched: 0,
            passthrough: 0,
            uptime_sec: 0,
        })
}

// ---------- profiller ----------

#[tauri::command]
pub async fn list_profiles(app: AppHandle) -> Vec<ProfileDto> {
    tokio::task::spawn_blocking(move || {
        let mut out: Vec<ProfileDto> = anticore_core::profile::builtin_profiles()
            .into_iter()
            .map(|p| ProfileDto {
                id: p.id.to_string(),
                name: p.name.to_string(),
                description: p.description.to_string(),
                builtin: true,
                steps: anticore_core::dto::steps_to_dto(&p.steps),
            })
            .collect();
        out.extend(load_custom_profiles(&app));
        out
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
pub fn save_profile(app: AppHandle, profile: ProfileInput) -> Result<ProfileDto, String> {
    if profile.name.trim().is_empty() {
        return Err("Profil adı boş olamaz".into());
    }
    if profile.steps.is_empty() {
        return Err("En az bir adım gerekli".into());
    }
    // Adımların geçerliliğini doğrula
    for s in &profile.steps {
        s.to_step()?;
    }

    let mut all = load_custom_profiles(&app);
    let id = profile.id.unwrap_or_else(|| {
        format!("custom-{}", chrono_like_id())
    });
    let dto = ProfileDto {
        id: id.clone(),
        name: profile.name.trim().to_string(),
        description: profile.description.trim().to_string(),
        builtin: false,
        steps: profile.steps,
    };
    all.retain(|p| p.id != id);
    all.push(dto.clone());
    std::fs::write(
        profiles_path(&app),
        serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("kaydedilemedi: {e}"))?;
    Ok(dto)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, id: String) -> Result<(), String> {
    let mut all = load_custom_profiles(&app);
    all.retain(|p| p.id != id);
    std::fs::write(
        profiles_path(&app),
        serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("silinemedi: {e}"))?;
    Ok(())
}

/// Özel (builtin olmayan) profilleri native "Farklı Kaydet" diyaloğuyla
/// seçilen JSON dosyasına yazar. Builtin profiller dahil edilmez — kaynak
/// kodda zaten tanımlılar, tekrar içe aktarmak anlamsız olurdu.
#[tauri::command]
pub fn export_profiles_to_file(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;

    let custom = load_custom_profiles(&app);
    if custom.is_empty() {
        return Err("Dışa aktarılacak özel profil yok".into());
    }

    let Some(path) = app
        .dialog()
        .file()
        .add_filter("Anticore Profilleri", &["json"])
        .set_file_name("anticore-profiller.json")
        .blocking_save_file()
    else {
        return Ok(false); // kullanıcı iptal etti
    };
    let path = path.into_path().map_err(|e| e.to_string())?;

    let text = serde_json::to_string_pretty(&custom).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("kaydedilemedi: {e}"))?;
    Ok(true)
}

/// Native "Aç" diyaloğuyla seçilen JSON dosyasından profilleri içe aktarır.
/// Her profilin adım listesi doğrulanır (geçersiz olan atlanır, tüm dosya
/// reddedilmez); aynı id varsa üzerine yazılır (`save_profile` ile aynı
/// davranış). Döner: içe aktarılan profil sayısı.
#[tauri::command]
pub fn import_profiles_from_file(app: AppHandle) -> Result<usize, String> {
    use tauri_plugin_dialog::DialogExt;

    let Some(path) = app.dialog().file().add_filter("Anticore Profilleri", &["json"]).blocking_pick_file() else {
        return Ok(0); // kullanıcı iptal etti
    };
    let path = path.into_path().map_err(|e| e.to_string())?;

    let text = std::fs::read_to_string(&path).map_err(|e| format!("okunamadı: {e}"))?;
    let incoming: Vec<ProfileDto> =
        serde_json::from_str(&text).map_err(|e| format!("geçersiz profil dosyası: {e}"))?;

    let mut all = load_custom_profiles(&app);
    let mut imported = 0usize;
    for mut p in incoming {
        if p.steps.iter().any(|s| s.to_step().is_err()) {
            continue; // geçersiz adımlı profili sessizce atla
        }
        p.builtin = false; // içe aktarılan hiçbir zaman builtin işaretlenmez
        all.retain(|existing| existing.id != p.id);
        all.push(p);
        imported += 1;
    }

    std::fs::write(
        profiles_path(&app),
        serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("kaydedilemedi: {e}"))?;

    Ok(imported)
}

fn chrono_like_id() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ---------- hedef siteler ----------

pub fn get_blacklist_sync(app: AppHandle) -> Vec<String> {
    let bl = load_blacklist(&app);
    let mut v: Vec<String> = bl.iter().cloned().collect();
    
    let priorities = [
        "discord.com",
        "roblox.com",
        "wattpad.com",
        "eksisozluk.com",
        "imgur.com",
        "pastebin.com",
        "archive.org",
        "proton.me",
        "mullvad.net",
        "steamcommunity.com",
        "kick.com",
    ];
    
    v.sort_by(|a, b| {
        let rank = |s: &str| -> (usize, usize) {
            for (idx, &p) in priorities.iter().enumerate() {
                if s.eq_ignore_ascii_case(p) {
                    return (0, idx);
                }
                if s.ends_with(p) || s.ends_with(&format!(".{p}")) {
                    return (1, idx);
                }
            }
            (2, usize::MAX)
        };
        let r_a = rank(a);
        let r_b = rank(b);
        if r_a != r_b {
            r_a.cmp(&r_b)
        } else {
            a.cmp(b)
        }
    });
    
    v
}

#[tauri::command]
pub async fn get_blacklist(app: AppHandle) -> Vec<String> {
    tokio::task::spawn_blocking(move || get_blacklist_sync(app))
        .await
        .unwrap_or_default()
}

/// Hedef listesini native "Farklı Kaydet" diyaloğuyla seçilen `.txt`
/// dosyasına yazar. Önceden Sites.tsx `<a download>` + blob kullanıyordu —
/// WebView2'de sessizce çalışmaz (bkz. Faz 0 analizi A2.9).
#[tauri::command]
pub fn export_sites_to_file(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;

    let Some(path) = app
        .dialog()
        .file()
        .add_filter("Metin dosyası", &["txt"])
        .set_file_name("anticore-hedefler.txt")
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = path.into_path().map_err(|e| e.to_string())?;

    std::fs::write(&path, get_blacklist_sync(app).join("\n")).map_err(|e| format!("kaydedilemedi: {e}"))?;
    Ok(true)
}

#[tauri::command]
pub fn add_site(app: AppHandle, engine: tauri::State<Engine>, domain: String) -> Result<(), String> {
    let domain = domain.trim().to_lowercase();
    if domain.is_empty() || !domain.contains('.') || domain.contains(' ') {
        return Err("Geçersiz domain".into());
    }
    let mut current = get_blacklist_sync(app.clone());
    if current.contains(&domain) {
        return Ok(());
    }
    current.push(domain.clone());
    save_blacklist(&app, &current)?;
    let new_bl = load_blacklist(&app);
    engine.update_blacklist(new_bl);
    app.emit("log", format!("[+] hedef eklendi: {domain}")).ok();
    Ok(())
}

/// Birden fazla alan adını tek disk yazma işlemiyle kara listeye ekler.
#[tauri::command]
pub fn add_sites(app: AppHandle, engine: tauri::State<Engine>, domains: Vec<String>) -> Result<usize, String> {
    let current = get_blacklist_sync(app.clone());
    let mut set: std::collections::HashSet<String> = current.into_iter().collect();
    let mut added = 0usize;
    for domain in domains {
        let d = domain.trim().to_lowercase();
        if !d.is_empty() && d.contains('.') && !d.contains(' ') && set.insert(d) {
            added += 1;
        }
    }
    if added > 0 {
        let mut sorted: Vec<String> = set.into_iter().collect();
        sorted.sort();
        save_blacklist(&app, &sorted)?;
        let new_bl = load_blacklist(&app);
        engine.update_blacklist(new_bl);
        app.emit("log", format!("[+] {added} yeni hedef listeye eklendi")).ok();
    }
    Ok(added)
}

/// Domain DNS'ten çözümlenebiliyor mu — Sites view'da ekleme öncesi yazım
/// hatalarını yakalamak için. Ağ gerektirir ama tek bir sistem çağrısı
/// kadar hafiftir (`ToSocketAddrs`, port 443 varsayımıyla); ayrı bir TLS
/// probe'una gerek yok.
#[tauri::command]
pub async fn resolve_domain(domain: String) -> bool {
    tokio::task::spawn_blocking(move || {
        use std::net::ToSocketAddrs;
        (domain.trim(), 443u16)
            .to_socket_addrs()
            .map(|mut it| it.next().is_some())
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

#[tauri::command]
pub fn remove_site(app: AppHandle, engine: tauri::State<Engine>, domain: String) -> Result<(), String> {
    let current = get_blacklist_sync(app.clone());
    save_blacklist(
        &app,
        &current.into_iter().filter(|d| *d != domain).collect::<Vec<_>>(),
    )?;
    let new_bl = load_blacklist(&app);
    engine.update_blacklist(new_bl);
    app.emit("log", format!("[-] hedef çıkarıldı: {domain}")).ok();
    Ok(())
}

fn save_blacklist(app: &AppHandle, domains: &[String]) -> Result<(), String> {
    std::fs::write(blacklist_path(app), domains.join("\n"))
        .map_err(|e| format!("kaydedilemedi: {e}"))
}

#[tauri::command]
pub fn get_failed_connections(
    engine: tauri::State<Engine>,
) -> Vec<anticore_core::proxy::FailedConnectionEntry> {
    if let Ok(guard) = engine.last_proxy_stats.lock() {
        if let Some(ref stats) = *guard {
            return stats.failed_connections();
        }
    }
    Vec::new()
}

#[tauri::command]
pub fn clear_failed_connections(engine: tauri::State<Engine>) {
    if let Ok(guard) = engine.last_proxy_stats.lock() {
        if let Some(ref stats) = *guard {
            stats.clear_failed_connections();
        }
    }
}

#[tauri::command]
pub fn get_passthrough_domains(app: AppHandle, engine: tauri::State<Engine>) -> Vec<String> {
    let mut set: std::collections::HashSet<String> = load_passthrough_file(&app).into_iter().collect();
    if let Ok(mem) = engine.passthrough_domains.read() {
        for d in mem.iter() {
            set.insert(d.clone());
        }
    }
    let mut list: Vec<String> = set.into_iter().collect();
    list.sort();
    list
}

#[tauri::command]
pub fn add_passthrough_domain(
    app: AppHandle,
    engine: tauri::State<Engine>,
    domain: String,
) -> Result<(), String> {
    let clean = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if clean.is_empty() || !clean.contains('.') || clean.contains(' ') {
        return Err("Geçersiz domain".into());
    }
    let mut list = load_passthrough_file(&app);
    if !list.contains(&clean) {
        list.push(clean.clone());
        list.sort();
        std::fs::write(passthrough_path(&app), list.join("\n"))
            .map_err(|e| format!("kaydedilemedi: {e}"))?;
    }
    if let Ok(mut mem) = engine.passthrough_domains.write() {
        mem.insert(clean.clone());
    }
    engine.update_blacklist(load_blacklist(&app));
    app.emit("log", format!("[+] düz geçiş muafiyetine eklendi: {clean}")).ok();
    Ok(())
}

#[tauri::command]
pub fn remove_passthrough_domain(
    app: AppHandle,
    engine: tauri::State<Engine>,
    domain: String,
) -> Result<(), String> {
    let clean = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let list: Vec<String> = load_passthrough_file(&app)
        .into_iter()
        .filter(|d| d != &clean)
        .collect();
    std::fs::write(passthrough_path(&app), list.join("\n"))
        .map_err(|e| format!("kaydedilemedi: {e}"))?;
    if let Ok(mut mem) = engine.passthrough_domains.write() {
        mem.remove(&clean);
    }
    engine.update_blacklist(load_blacklist(&app));
    app.emit("log", format!("[-] düz geçiş muafiyetinden çıkarıldı: {clean}")).ok();
    Ok(())
}

// ---------- motor ----------

pub fn start_engine_sync(app: AppHandle, profile_id: String) -> Result<(), String> {
    invalidate_bg_status_cache();
    ensure_windivert_files(Some(&app));
    let modes = get_setup_status_sync(app.clone())?;
    #[cfg(windows)]
    if modes.detached_running || (modes.service_installed && !sc_query(SERVICE_NAME).contains("STOPPED")) {
        return Err("Servis veya bağımsız motor çalışıyor; panel motorunu başlatmadan önce durdurun.".into());
    }

    #[cfg(target_os = "macos")]
    {
        if unsafe { libc::geteuid() } != 0 {
            // macOS üzerinde GUI süreci standart kullanıcıdır (WebKit/WindowServer kısıtı).
            // Ağ motoru root yetkisi gerektirdiğinden, sudoers yetkisiyle bağımsız CLI alt süreci başlatılır.
            return detached_start_sync(app, profile_id);
        }
    }

    let bl = load_blacklist(&app);
    let steps = resolve_steps(&app, &profile_id)?;
    let config = load_engine_config(&app);

    let handle = app.clone();
    let log_file = app_dir(&app).join("anticore.log");
    let log_sink = move |line: String| {
        crate::service::write_rotated_log(&log_file, &line);
        handle.emit("log", line).ok();
    };

    let dll_dir = app
        .path()
        .resource_dir()
        .ok()
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        });

    let engine = app.state::<Engine>();
    sync_passthrough_from_disk(&app, &engine);
    engine.start(&profile_id, bl, steps, &config, dll_dir, log_sink)?;
    invalidate_bg_status_cache();
    app.emit("status_changed", true).ok();
    Ok(())
}

#[tauri::command]
pub async fn start_engine(app: AppHandle, profile_id: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || start_engine_sync(app, profile_id))
        .await
        .map_err(|e| e.to_string())?
}

pub fn stop_engine_sync(app: AppHandle) -> Result<(), String> {
    invalidate_bg_status_cache();
    let engine = app.state::<Engine>();
    if let Err(error) = engine.stop() {
        if error != "Motor zaten durdurulmuş" { return Err(error); }
    }
    let modes = get_setup_status_sync(app.clone())?;
    if modes.detached_running { detached_stop_sync(app.clone())?; }
    #[cfg(windows)]
    if modes.service_installed && !sc_query(SERVICE_NAME).contains("STOPPED") {
        let output = silent_command("sc").args(["stop", SERVICE_NAME]).output()
            .map_err(|e| format!("Servis durdurma komutu çalıştırılamadı: {e}"))?;
        if !output.status.success() {
            return Err(format!("Servis durdurulamadı: {} {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
        }
        let mut stopped = false;
        for _ in 0..50 {
            let current = get_setup_status_sync(app.clone())?;
            if !current.service_installed || sc_query(SERVICE_NAME).contains("STOPPED") { stopped = true; break; }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if !stopped { return Err("Servisin durması 5 saniye içinde doğrulanamadı.".into()); }
        app.emit("log", "[*] Arka plan servisi durduruldu".to_string()).ok();
    }
    invalidate_bg_status_cache();
    app.emit("status_changed", false).ok();
    Ok(())
}

#[tauri::command]
pub async fn stop_engine(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || stop_engine_sync(app))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(windows)]
#[link(name = "shell32")]
extern "system" {
    fn IsUserAnAdmin() -> i32;
}

/// Uygulamanın Windows yönetici (Administrator) veya macOS root yetkileriyle çalışıp çalışmadığını test eder.
pub fn is_running_as_admin() -> bool {
    #[cfg(windows)]
    unsafe {
        IsUserAnAdmin() != 0
    }
    #[cfg(target_os = "macos")]
    {
        if unsafe { libc::geteuid() == 0 } {
            return true;
        }
        // macOS üzerinde GUI süreci root (geteuid == 0) olamaz ve olmamalıdır (WebKit/WindowServer kısıtı).
        // Yönetici yetkisi, /etc/sudoers.d/anticore kuralının varlığı ve parolasız sudo çalışabilirliği ile teyit edilir.
        if std::path::Path::new("/etc/sudoers.d/anticore").exists() {
            return true;
        }
        let check = std::process::Command::new("sudo")
            .args(["-n", "true"])
            .status();
        if let Ok(st) = check {
            if st.success() {
                return true;
            }
        }
        false
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        true
    }
}

/// Arayüzün yönetici yetkisini doğrudan sorgulaması için IPC komutu.
#[tauri::command]
pub fn check_is_admin() -> bool {
    is_running_as_admin()
}

/// Uygulamayı yönetici olarak yeniden başlatır (Windows'ta UAC, macOS'ta parolasız sudoers yetkilendirmesi).
#[tauri::command]
pub fn restart_as_admin(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy().replace('\'', "''");
        let script = format!(
            "try {{ Start-Process -FilePath '{}' -Verb RunAs -ErrorAction Stop }} catch {{ exit 1 }}",
            exe_str
        );
        let status = silent_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .status()
            .map_err(|e| format!("yükseltme başlatılamadı: {e}"))?;
        if !status.success() {
            return Err("Yükseltme onaylanmadı veya iptal edildi".into());
        }
        app.exit(0);
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_path = exe.to_string_lossy().to_string();

        let mut cmd_list = String::from("/Applications/Anticore.app/Contents/MacOS/*, /Applications/Anticore.app/Contents/Resources/*, /usr/sbin/installer, /bin/kill, /usr/sbin/networksetup, /sbin/pfctl");
        if let Ok(motor_path) = find_motor_exe(&app) {
            let mp = motor_path.to_string_lossy().to_string();
            if !mp.is_empty() && !cmd_list.contains(&mp) {
                cmd_list.push_str(&format!(", {}", mp));
            }
        }
        if !exe_path.is_empty() && !cmd_list.contains(&exe_path) {
            cmd_list.push_str(&format!(", {}", exe_path));
        }

        // AppleScript: System Events KULLANILMAZ (TCC -1743 hatasını önler).
        // İç tırnak sorunlarını ve kaçış hatalarını önlemek için doğrudan bash printf kullanılır.
        // GUI süreci asla sonlandırılmaz; Cocoa/WebKit çökmesi önlenir.
        let script = format!(
            "do shell script \"mkdir -p /etc/sudoers.d && \
            rm -f /etc/sudoers.d/com.monolithworks.anticore && \
            printf 'ALL ALL=(ALL) NOPASSWD: {}\\n' > /etc/sudoers.d/anticore && \
            chmod 440 /etc/sudoers.d/anticore && \
            (grep -q 'sudoers.d' /etc/sudoers || echo '#includedir /private/etc/sudoers.d' >> /etc/sudoers)\" with administrator privileges",
            cmd_list
        );

        let status = std::process::Command::new("osascript")
            .args(["-e", &script])
            .status()
            .map_err(|e| format!("Yönetici yetkisi yükseltilemedi: {e}"))?;

        if !status.success() {
            return Err("Yönetici yetkisi verilmedi veya iptal edildi.".into());
        }

        app.emit("log", "[+] macOS kalıcı yönetici izni başarıyla tanımlandı (/etc/sudoers.d/anticore).".to_string()).ok();
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = app;
        Ok(())
    }
}

// ---------- test (probe) ----------

#[tauri::command]
pub async fn probe_target(app: AppHandle, req: ProbeRequest) -> ProbeDto {
    let host = req.host.trim().to_lowercase();
    let status = get_status_sync(app.clone());
    let is_running = status.running;
    let active_steps = resolve_steps(&app, &status.profile_id)
        .unwrap_or_else(|_| anticore_core::profile::builtin_profiles()[0].steps.clone());
    let host_fallback = host.clone();

    tokio::task::spawn_blocking(move || {
        let r = if is_running {
            // 1. Önce yerel SOCKS5 proxy (Android VPN veya aktif LAN Proxy) üzerinden dene
            let socks_port = crate::android_bridge::get_socks_port();
            let socks_addr = format!("127.0.0.1:{socks_port}");
            let socks_probe = anticore_core::tester::probe_via_socks5(&host, 443, &socks_addr, 2500);
            if matches!(socks_probe, anticore_core::tester::ProbeResult::Open { .. }) {
                socks_probe
            } else {
                // 2. Doğrudan cerrahi çoklu bölme adımlarıyla (probe_with_steps) yokla
                let step_probe = anticore_core::tester::probe_with_steps(&host, 443, &active_steps, 3000);
                if matches!(step_probe, anticore_core::tester::ProbeResult::Open { .. }) {
                    step_probe
                } else {
                    anticore_core::tester::probe(&host, 443, 3000)
                }
            }
        } else {
            anticore_core::tester::probe(&host, 443, 3000)
        };

        let (result, latency) = match r {
            anticore_core::tester::ProbeResult::Open { latency_ms } => ("open".into(), Some(latency_ms)),
            anticore_core::tester::ProbeResult::Blocked { latency_ms } => ("blocked".into(), Some(latency_ms)),
            anticore_core::tester::ProbeResult::Filtered => ("filtered".into(), None),
            anticore_core::tester::ProbeResult::Unreachable(e) => (format!("unreachable:{e}"), None),
        };
        ProbeDto { host, result, latency_ms: latency }
    })
    .await
    .unwrap_or(ProbeDto {
        host: host_fallback,
        result: "unreachable:task_error".into(),
        latency_ms: None,
    })
}

// ---------- ağ onarımı (DNS) ----------

pub fn get_dns_servers_sync() -> DnsDto {
    #[cfg(windows)]
    {
        let out = run_powershell(
            "(Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object {$_.ServerAddresses} | ForEach-Object {$_.ServerAddresses}) -join ','",
        );
        let servers: Vec<String> = out
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        DnsDto { servers }
    }
    #[cfg(target_os = "macos")]
    {
        let mut servers = Vec::new();
        // 1. /etc/resolv.conf dosyasından nameserver satırlarını tara
        if let Ok(content) = std::fs::read_to_string("/etc/resolv.conf") {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("nameserver") {
                    if let Some(ip) = trimmed.split_whitespace().nth(1) {
                        let ip_str = ip.trim().to_string();
                        if !ip_str.is_empty() && !servers.contains(&ip_str) {
                            servers.push(ip_str);
                        }
                    }
                }
            }
        }
        // 2. Eğer /etc/resolv.conf boşsa scutil --dns sorgula
        if servers.is_empty() {
            if let Ok(out) = std::process::Command::new("scutil").arg("--dns").output() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("nameserver[") {
                        if let Some(ip) = trimmed.split(':').nth(1) {
                            let ip_str = ip.trim().to_string();
                            if !ip_str.is_empty() && !servers.contains(&ip_str) {
                                servers.push(ip_str);
                            }
                        }
                    }
                }
            }
        }
        DnsDto { servers }
    }
    #[cfg(target_os = "android")]
    {
        DnsDto { servers: vec!["1.1.1.1".into(), "8.8.8.8".into()] }
    }
    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "android")))]
    {
        DnsDto { servers: vec![] }
    }
}

#[tauri::command]
pub async fn get_dns_servers() -> DnsDto {
    tokio::task::spawn_blocking(get_dns_servers_sync)
        .await
        .unwrap_or(DnsDto { servers: vec![] })
}

#[cfg(windows)]
fn secure_dns_script(provider: &crate::dns_restore::Provider) -> String {
    let v4_str = provider.v4.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(",");
    let v6_str = provider.v6.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(",");

    format!(
        r#"
$ErrorActionPreference = 'Stop'
$v4 = @({v4_str})
$v6 = @({v6_str})
$adapters = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object {{ $_.Status -eq 'Up' -and ($_.HardwareInterface -or -not $_.Virtual) }}
if (-not $adapters) {{
    $adapters = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object {{ $_.Status -eq 'Up' }}
}}
$appliedCount = 0
foreach ($a in $adapters) {{
    try {{
        Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses ($v4 + $v6) -ErrorAction Stop
        $appliedCount++
    }} catch {{}}
}}
if ($appliedCount -eq 0 -and $adapters.Count -gt 0) {{
    throw "Hiçbir aktif ağ bağdaştırıcısına DNS atanamadı. Yönetici izinlerinizi kontrol edin."
}}
Clear-DnsClientCache
"#
    )
}

pub fn apply_secure_dns_sync(app: AppHandle, provider: Option<String>) -> Result<(), String> {
    let provider_key = provider.unwrap_or_else(|| "google".to_string()).to_lowercase();
    let selected = crate::dns_restore::provider(&provider_key);
    let prov_name = selected.name;

    #[cfg(windows)]
    {
        if !is_running_as_admin() {
            return Err("DNS ayarlarını değiştirmek için Windows yönetici (Administrator) yetkisi gereklidir. Lütfen uygulamayı yönetici olarak yeniden başlatın.".into());
        }

        back_up_network_settings(&app)?;

        run_powershell_script(&secure_dns_script(selected))?;
        app.emit("log", format!("[+] güvenli DNS uygulandı: {prov_name} (IPv4 + IPv6)"))
            .ok();
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        back_up_network_settings(&app)?;
        let servers: Vec<std::net::IpAddr> =
            selected.v4.iter().chain(&selected.v6).filter_map(|ip| ip.parse().ok()).collect();
        let applied_count = crate::dns_restore::network_services()?
            .iter()
            .filter(|service| set_mac_dns(service, &servers))
            .count();

        let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
        let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();

        if applied_count == 0 {
            app.emit("log", format!("[!] Güvenli DNS ağ servisine uygulanamadı, Sistem Ayarlarından {prov_name} DNS adresi tanımlanabilir")).ok();
        } else {
            app.emit("log", format!("[+] güvenli DNS uygulandı: {prov_name} (IPv4 + IPv6)"))
                .ok();
        }
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        app.emit("log", format!("[*] Güvenli DNS seçildi: {prov_name}")).ok();
        Ok(())
    }
}

#[tauri::command]
pub async fn apply_secure_dns(app: AppHandle, provider: Option<String>) -> Result<(), String> {
    tokio::task::spawn_blocking(move || apply_secure_dns_sync(app, provider))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(any(windows, target_os = "macos"))]
const DNS_BACKUP_FILE: &str = "dns-backup.json";

#[cfg(any(windows, target_os = "macos"))]
fn dns_backup_path(app: &AppHandle) -> PathBuf {
    app_dir(app).join(DNS_BACKUP_FILE)
}

/// Must succeed before any DNS or DoH setting is changed.
#[cfg(any(windows, target_os = "macos"))]
fn back_up_network_settings(app: &AppHandle) -> Result<(), String> {
    let path = dns_backup_path(app);
    let mut backup = crate::dns_restore::Backup::load(&path)?;
    backup.record(&crate::dns_restore::read_settings()?);
    backup.save(&path)
}

#[cfg(windows)]
fn apply_dns_plan(plan: &[crate::dns_restore::Change], only_connected: bool) -> Result<(), String> {
    run_powershell_script(&crate::dns_restore::restore_script(plan, only_connected))
}

#[cfg(target_os = "macos")]
fn apply_dns_plan(plan: &[crate::dns_restore::Change], _only_connected: bool) -> Result<(), String> {
    let failed: Vec<&str> = plan
        .iter()
        .filter(|change| !set_mac_dns(&change.guid, &change.servers))
        .map(|change| change.guid.as_str())
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("DNS şu ağ servislerinde değiştirilemedi: {}", failed.join(", ")))
    }
}

/// An empty list returns the service to automatic DNS.
#[cfg(target_os = "macos")]
fn set_mac_dns(service: &str, servers: &[std::net::IpAddr]) -> bool {
    let mut cmd = privileged_command("/usr/sbin/networksetup");
    cmd.args(["-setdnsservers", service]);
    if servers.is_empty() {
        cmd.arg("empty");
    }
    cmd.args(servers.iter().map(|ip| ip.to_string()));
    cmd.status().map(|status| status.success()).unwrap_or(false)
}

/// Puts back the DNS and DoH settings found before Anticore changed them.
/// Settings that are not ours stay as they are.
#[cfg(any(windows, target_os = "macos"))]
fn restore_network_settings(app: &AppHandle) -> Result<(), String> {
    restore_network_settings_in(&app_dir(app))?;
    app.emit("log", "[*] DNS ayarları Anticore öncesindeki haline döndürüldü".to_string()).ok();
    Ok(())
}

/// Works without a running app, for the uninstaller.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn restore_network_settings_in(data_dir: &Path) -> Result<(), String> {
    use crate::dns_restore::{read_settings, Backup};

    let path = data_dir.join(DNS_BACKUP_FILE);
    let backup = Backup::load(&path)?;
    let current = read_settings()?;
    let plan = backup.restore_plan(&current);
    let doh = backup.doh_to_restore(&current);
    if !plan.is_empty() || doh.is_some() {
        #[cfg(windows)]
        if !is_running_as_admin() {
            return Err("DNS ayarlarını geri yüklemek için Windows yönetici (Administrator) yetkisi gereklidir.".into());
        }
        // Restore DoH even when an adapter fails, then report the failure.
        let dns_result = if plan.is_empty() { Ok(()) } else { apply_dns_plan(&plan, false) };
        #[cfg(windows)]
        if let Some(doh) = doh {
            restore_doh_registry(&doh)?;
        }
        dns_result?;
        crate::net_teardown::flush_dns_cache();
    }
    // Disconnected or removed adapters keep the backup for a later attempt.
    if backup.restore_plan(&read_settings()?).is_empty() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}

#[cfg(windows)]
fn restore_doh_registry(doh: &crate::dns_restore::Doh) -> Result<(), String> {
    let key = windows_registry::LOCAL_MACHINE
        .create("SYSTEM\\CurrentControlSet\\Services\\Dnscache\\Parameters")
        .map_err(|e| format!("Dnscache kayıt defteri açılamadı (Yönetici yetkisi gerekli): {e}"))?;
    match doh.auto {
        Some(value) => key.set_u32("EnableAutoDoh", value),
        None => key.remove_value("EnableAutoDoh"),
    }
    .map_err(|e| format!("DoH ayarı geri yüklenemedi: {e}"))?;
    match &doh.template {
        Some(value) => key.set_string("AutoDohTemplate", value).map_err(|e| format!("DoH ayarı geri yüklenemedi: {e}"))?,
        // Absent is already the wanted state.
        None => { let _ = key.remove_value("AutoDohTemplate"); }
    }
    Ok(())
}

pub fn reset_dns_sync(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        if !is_running_as_admin() {
            return Err("DNS ayarlarını sıfırlamak için Windows yönetici (Administrator) yetkisi gereklidir.".into());
        }
        let backup = crate::dns_restore::Backup::load(&dns_backup_path(&app))?;
        let plan = backup.dhcp_plan(&crate::dns_restore::read_settings()?);
        apply_dns_plan(&plan, true)?;
        app.emit("log", "[*] DNS ayarları DHCP'ye döndürüldü (statik IP'li bağdaştırıcılar DNS'siz bırakılmadı)".to_string())
            .ok();
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let backup = crate::dns_restore::Backup::load(&dns_backup_path(&app))?;
        apply_dns_plan(&backup.dhcp_plan(&crate::dns_restore::read_settings()?), true)?;
        let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
        let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();

        app.emit("log", "[*] DNS ayarları DHCP varsayılanına döndürüldü".to_string())
            .ok();
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        app.emit("log", "[*] DNS ayarları sıfırlandı".to_string()).ok();
        Ok(())
    }
}

#[tauri::command]
pub async fn reset_dns(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || reset_dns_sync(app))
        .await
        .map_err(|e| e.to_string())?
}

/// Verilen IP'nin operatör DNS zehirlenmesi, yönlendirme sayfası veya
/// geçersiz/özel ağ (bogon/RFC1918) yönlendirmesi olup olmadığını belirler.
pub fn is_poisoned_or_bogus_ip(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            if v4.is_loopback() || v4.is_unspecified() || v4.is_broadcast() {
                return true;
            }
            let octets = v4.octets();
            // RFC 1918 Özel Ağ IP'leri (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16)
            if octets[0] == 10
                || (octets[0] == 172 && (16..=31).contains(&octets[1]))
                || (octets[0] == 192 && octets[1] == 168)
            {
                return true;
            }
            // RFC 6598 CGNAT (100.64.0.0/10)
            if octets[0] == 100 && (octets[1] >= 64 && octets[1] <= 127) {
                return true;
            }
            // Türk Telekom Resmi Yönlendirme Sunucu Havuzları
            if octets[0] == 195 && octets[1] == 175 {
                return true;
            }
            if octets[0] == 212 && octets[1] == 156 {
                return true;
            }
            // Turkcell Superonline Yönlendirme Sunucu Havuzları
            if (octets[0] == 213 && octets[1] == 74)
                || (octets[0] == 85 && octets[1] == 29)
                || (octets[0] == 212 && octets[1] == 252)
            {
                return true;
            }
            // Vodafone Yönlendirme Sunucu Havuzları
            if octets[0] == 212 && octets[1] == 65 {
                return true;
            }
            // Diğer ISP Yönlendirme IP'leri (0.0.0.0, 127.0.0.1 hariç)
            false
        }
        std::net::IpAddr::V6(v6) => {
            if v6.is_loopback() || v6.is_unspecified() {
                return true;
            }
            // Türk Telekom IPv6 Yönlendirme Bloğu (2a00:1368::)
            let segs = v6.segments();
            if segs[0] == 0x2a00 && segs[1] == 0x1368 {
                return true;
            }
            false
        }
    }
}

/// Discord ve hedef siteler için DNS'in operatör yönlendirme IP'sine
/// yönlendirilip yönlendirilmediğini (DNS zehirlenmesi) asenkron ve kilitlenmesiz test eder.
#[tauri::command]
#[cfg_attr(not(target_os = "android"), allow(unused_variables))]
pub async fn check_dns_health(app: AppHandle) -> DnsHealthDto {
    #[cfg(target_os = "android")]
    {
        let engine = app.state::<Engine>();
        let is_running = engine.running.load(Ordering::SeqCst) || crate::android_bridge::is_vpn_running();
        return DnsHealthDto {
            poisoned: false,
            resolved_ip: if is_running { "1.1.1.1 (Tünellendi)".into() } else { "Sistem DNS".into() },
            is_secure: is_running,
            message: if is_running {
                "Anticore VPN tüneli devrede. DNS sorguları güvenli sunuculara (1.1.1.1 / 8.8.8.8) yönlendiriliyor.".into()
            } else {
                "Anticore başlatıldığında güvenli DNS tüneli otomatik olarak devreye girer.".into()
            },
        };
    }

    #[cfg(not(target_os = "android"))]
    {
        // Motorun çalışması DNS zehirlenmesini gidermez; sistem çözümleyicisi her durumda sınanır.
        // Engelli yetişkin siteleri de DNS düzeyinde kesildiğinden Discord ile birlikte yoklanır.
        use std::time::Duration;
        const PROBES: [&str; 2] = ["discord.com", "pornhub.com"];

        // spawn_blocking işleri oluşturulur oluşturulmaz başlar; ortak son tarih toplam beklemeyi 3 sn ile sınırlar.
        let deadline = tokio::time::Instant::now() + Duration::from_millis(3000);
        let handles: Vec<_> = PROBES
            .iter()
            .map(|host| {
                let host = *host;
                tokio::task::spawn_blocking(move || {
                    use std::net::ToSocketAddrs;
                    (host, 443u16).to_socket_addrs().map(|a| a.collect::<Vec<_>>())
                })
            })
            .collect();
        let mut results = Vec::with_capacity(handles.len());
        for h in handles {
            results.push(tokio::time::timeout_at(deadline, h).await);
        }

        let mut first_ok_ip = None;
        for (host, res) in PROBES.iter().zip(results) {
            let fail = |resolved: &str, message: String| DnsHealthDto {
                poisoned: true,
                resolved_ip: resolved.into(),
                is_secure: false,
                message,
            };
            match res {
                Ok(Ok(Ok(addrs))) => {
                    let Some(first) = addrs.first() else {
                        return fail("none", format!("{host} çözümlenemedi (DNS engeli olabilir)."));
                    };
                    if let Some(bad) = addrs.iter().find(|sa| is_poisoned_or_bogus_ip(&sa.ip())) {
                        return fail(
                            &bad.ip().to_string(),
                            format!("İnternet sağlayıcınız {host} alan adını hatalı yönlendirme IP'sine yönlendiriyor. Güvenli DNS uygulanmalıdır."),
                        );
                    }
                    first_ok_ip.get_or_insert_with(|| first.ip().to_string());
                }
                Ok(Ok(Err(e))) => return fail("unresolvable", format!("{host} çözümlenemedi: {e}")),
                Ok(Err(join_err)) => return fail("task_error", format!("DNS çözümleme görevi başarısız: {join_err}")),
                Err(_) => {
                    return fail(
                        "timeout",
                        format!("{host} sorgusu 3 saniyede yanıt vermedi (İnternet sağlayıcınız DNS isteklerini engelliyor olabilir)."),
                    )
                }
            }
        }

        DnsHealthDto {
            poisoned: false,
            resolved_ip: first_ok_ip.unwrap_or_default(),
            is_secure: true,
            message: "DNS çözünürlüğü temiz ve gerçek sunuculara ulaşıyor.".into(),
        }
    }
}

/// Cloudflare Güvenli DNS'i ve Windows DoH (DNS-over-HTTPS) kaydını tek tıkla uygular,
/// ardından sistem DNS önbelleğini temizler.
#[tauri::command]
pub async fn auto_fix_dns(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        if !is_running_as_admin() {
            return Err("Otomatik DNS onarımı için Windows yönetici (Administrator) yetkisi gereklidir. Lütfen uygulamayı yönetici olarak yeniden başlatın.".into());
        }
        apply_secure_dns_sync(app.clone(), Some("cloudflare".into()))?;
        #[cfg(windows)]
        apply_doh_registry(app.clone(), Some("https://cloudflare-dns.com/dns-query".into()))?;
        #[cfg(not(windows))]
        let _ = apply_doh_registry(app.clone(), Some("https://cloudflare-dns.com/dns-query".into()));
        crate::net_teardown::flush_dns_cache();
        app.emit("log", "[+] Cloudflare Güvenli DNS otomatik olarak uygulandı ve DNS önbelleği temizlendi".to_string()).ok();
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn get_adapter_dns_info_sync() -> Result<Vec<AdapterDnsInfo>, String> {
    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$adapters = Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' -or $_.HardwareInterface }
if (-not $adapters) {
    $adapters = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' }
}
$list = @()
foreach ($a in $adapters) {
    $idx = $a.ifIndex
    $v4 = (Get-DnsClientServerAddress -InterfaceIndex $idx -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses
    $v6 = (Get-DnsClientServerAddress -InterfaceIndex $idx -AddressFamily IPv6 -ErrorAction SilentlyContinue).ServerAddresses
    $isDhcp = ((Get-NetIPAddress -InterfaceIndex $idx -AddressFamily IPv4 -ErrorAction SilentlyContinue).PrefixOrigin -eq 'Dhcp')
    $list += [PSCustomObject]@{
        name = $a.Name
        description = $a.InterfaceDescription
        interface_index = [int]$idx
        ipv4_servers = if ($v4) { @($v4) } else { @() }
        ipv6_servers = if ($v6) { @($v6) } else { @() }
        is_dhcp = [bool]$isDhcp
    }
}
$list | ConvertTo-Json -Compress
"#;
        let out = run_powershell(script);
        if out.trim().is_empty() {
            return Ok(vec![]);
        }
        if out.trim().starts_with('[') {
            serde_json::from_str::<Vec<AdapterDnsInfo>>(&out).map_err(|e| format!("Adaptör verisi çözümlenemedi: {e}"))
        } else {
            match serde_json::from_str::<AdapterDnsInfo>(&out) {
                Ok(single) => Ok(vec![single]),
                Err(_) => Ok(vec![]),
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let mut list = Vec::new();
        if let Ok(output) = std::process::Command::new("networksetup").arg("-listallhardwareports").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            let mut cur_port = String::new();
            for line in text.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("Hardware Port:") {
                    cur_port = rest.trim().to_string();
                } else if let Some(rest) = trimmed.strip_prefix("Device:") {
                    let cur_device = rest.trim().to_string();
                    if !cur_port.is_empty() && !cur_device.is_empty() {
                        let mut v4_servers = Vec::new();
                        if let Ok(dns_out) = std::process::Command::new("networksetup").args(["-getdnsservers", &cur_port]).output() {
                            let dns_text = String::from_utf8_lossy(&dns_out.stdout);
                            for d_line in dns_text.lines() {
                                let d_trimmed = d_line.trim();
                                if !d_trimmed.is_empty() && !d_trimmed.contains("There aren't any") {
                                    v4_servers.push(d_trimmed.to_string());
                                }
                            }
                        }
                        list.push(AdapterDnsInfo {
                            name: cur_port.clone(),
                            description: cur_device.clone(),
                            interface_index: list.len() as u32 + 1,
                            ipv4_servers: v4_servers.clone(),
                            ipv6_servers: vec![],
                            is_dhcp: v4_servers.is_empty(),
                        });
                    }
                }
            }
        }
        Ok(list)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Ok(vec![])
    }
}

#[tauri::command]
pub async fn get_adapter_dns_info() -> Result<Vec<AdapterDnsInfo>, String> {
    tokio::task::spawn_blocking(get_adapter_dns_info_sync)
        .await
        .map_err(|e| e.to_string())?
}

// ---------- LOG YÖNETİMİ ----------

#[tauri::command]
pub fn get_log_file(app: AppHandle, max_lines: Option<usize>) -> Result<Vec<String>, String> {
    let limit = max_lines.unwrap_or(500);
    let log_file = app_dir(&app).join("anticore.log");
    let mut lines = Vec::new();

    let backup_file = app_dir(&app).join("anticore.log.1");
    if backup_file.is_file() {
        if let Ok(content) = std::fs::read_to_string(&backup_file) {
            for line in content.lines() {
                if !line.trim().is_empty() {
                    lines.push(line.to_string());
                }
            }
        }
    }

    if log_file.is_file() {
        if let Ok(content) = std::fs::read_to_string(&log_file) {
            for line in content.lines() {
                if !line.trim().is_empty() {
                    lines.push(line.to_string());
                }
            }
        }
    }

    if lines.len() > limit {
        lines = lines.split_off(lines.len() - limit);
    }
    Ok(lines)
}

#[tauri::command]
pub fn clear_log_file(app: AppHandle) -> Result<(), String> {
    let log_file = app_dir(&app).join("anticore.log");
    let backup_file = app_dir(&app).join("anticore.log.1");
    let _ = std::fs::remove_file(&backup_file);
    if let Ok(mut f) = std::fs::File::create(&log_file) {
        use std::io::Write;
        let _ = writeln!(f, "[{}] [*] Log dosyası sıfırlandı.", crate::service::format_iso8601_now());
    }
    app.emit("log", "[*] Log dosyası temizlendi".to_string()).ok();
    Ok(())
}

/// Log dosyasının TAMAMINI (rotasyon dahil) native "Farklı Kaydet"
/// diyaloğuyla seçilen yola yazar. Diyaloğu ve dosya I/O'sunu Rust
/// tarafında yapıyoruz — frontend'in `<a download>` ile blob indirmesi
/// WebView2'de sessizce çalışmaz (bkz. Faz 0 analizi A2.9).
#[tauri::command]
pub fn export_log_to_file(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;

    let Some(path) = app
        .dialog()
        .file()
        .add_filter("Metin dosyası", &["txt"])
        .set_file_name("anticore-log.txt")
        .blocking_save_file()
    else {
        return Ok(false); // kullanıcı iptal etti
    };
    let path = path.into_path().map_err(|e| e.to_string())?;

    let all_lines = get_log_file(app, Some(usize::MAX))?;
    std::fs::write(&path, all_lines.join("\n")).map_err(|e| format!("kaydedilemedi: {e}"))?;
    Ok(true)
}

fn run_powershell(command: &str) -> String {
    let utf8_cmd = format!(
        "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); $OutputEncoding = [System.Text.UTF8Encoding]::new($false); {}",
        command
    );
    silent_command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &utf8_cmd])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn run_powershell_script(script: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("Anticore-net-{}.ps1", chrono_like_id()));
    let full_script = format!(
        "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false);\n$OutputEncoding = [System.Text.UTF8Encoding]::new($false);\n{}",
        script
    );
    std::fs::write(&path, full_script.as_bytes()).map_err(|e| e.to_string())?;
    let out = silent_command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&path)
        .output()
        .map_err(|e| format!("PowerShell çalıştırılamadı: {e}"))?;
    let _ = std::fs::remove_file(&path);
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "PowerShell betiği başarısız: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

// ---------- YENI GOREV B4 KOMUTLARI ----------

#[cfg(windows)]
const EMBEDDED_WINDIVERT_DLL: &[u8] = include_bytes!("../../../vendor/windows/WinDivert.dll");
#[cfg(windows)]
const EMBEDDED_WINDIVERT_SYS: &[u8] = include_bytes!("../../../vendor/windows/WinDivert64.sys");
#[cfg(windows)]
const EMBEDDED_WEBVIEW2_LOADER_DLL: &[u8] = include_bytes!("../../../vendor/windows/WebView2Loader.dll");

/// WinDivert.dll, WinDivert64.sys ve WebView2Loader.dll dosyalarının uygulamanın
/// çalıştığı dizinde var olduğunu doğrular. Eksikse önce yerel aday dizinlerden,
/// bulunamazsa doğrudan binary içerisine gömülü baytlardan (include_bytes!)
/// diske çıkartarak (self-extract) tek dosya (single-file) portable çalışmasını sağlar.
pub fn ensure_windivert_files(app: Option<&AppHandle>) -> bool {
    #[cfg(not(windows))]
    {
        let _ = app;
        true
    }

    #[cfg(windows)]
    {
        let target_dir = match std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            Some(d) => d,
            None => return false,
        };

        let target_dll = target_dir.join("WinDivert.dll");
        let target_sys = target_dir.join("WinDivert64.sys");
        let target_webview2 = target_dir.join("WebView2Loader.dll");

        if target_dll.exists() && target_sys.exists() {
            return true;
        }

        let mut candidate_dirs = Vec::new();
        candidate_dirs.push(target_dir.join("bin"));
        candidate_dirs.push(target_dir.join("vendor").join("windows"));
        candidate_dirs.push(target_dir.join("dist"));
        candidate_dirs.push(target_dir.join("dist-portable").join("Anticore"));
        candidate_dirs.push(target_dir.join("dist-portable").join("Anticore").join("bin"));

        if let Ok(cur) = std::env::current_dir() {
            if cur != target_dir {
                candidate_dirs.push(cur.clone());
                candidate_dirs.push(cur.join("bin"));
                candidate_dirs.push(cur.join("vendor").join("windows"));
                candidate_dirs.push(cur.join("dist"));
            }
        }

        if let Some(parent) = target_dir.parent() {
            candidate_dirs.push(parent.join("bin"));
            candidate_dirs.push(parent.join("vendor").join("windows"));
            candidate_dirs.push(parent.join("dist"));
            candidate_dirs.push(parent.to_path_buf());
        }

        for dir in &candidate_dirs {
            let src_dll = dir.join("WinDivert.dll");
            let src_sys = dir.join("WinDivert64.sys");
            if src_dll.exists() && !target_dll.exists() {
                let _ = std::fs::copy(&src_dll, &target_dll);
            }
            if src_sys.exists() && !target_sys.exists() {
                let _ = std::fs::copy(&src_sys, &target_sys);
            }
            if target_dll.exists() && target_sys.exists() {
                if let Some(h) = app {
                    h.emit("log", "[+] WinDivert sürücü dosyaları yerel dizinden geri yüklendi".to_string()).ok();
                }
                return true;
            }
        }

        // Gömülü ikili baytlardan diske çıkart (Self-Extract / Auto-Provision)
        let mut extracted = false;
        if !target_dll.exists()
            && std::fs::write(&target_dll, EMBEDDED_WINDIVERT_DLL).is_ok() {
                extracted = true;
            }
        if !target_sys.exists()
            && std::fs::write(&target_sys, EMBEDDED_WINDIVERT_SYS).is_ok() {
                extracted = true;
            }
        if !target_webview2.exists() {
            let _ = std::fs::write(&target_webview2, EMBEDDED_WEBVIEW2_LOADER_DLL);
        }

        if target_dll.exists() && target_sys.exists() {
            if let Some(h) = app {
                if extracted {
                    h.emit("log", "[+] WinDivert ve WebView2 çalışma zamanı dosyaları gömülü ikili baytlardan başarıyla sağlandı (Tek Dosya Portable)".to_string()).ok();
                }
            }
            return true;
        }

        target_dll.exists() && target_sys.exists()
    }
}

#[tauri::command]
pub async fn check_compatibility(app: AppHandle) -> anticore_core::compat::CompatReport {
    tokio::task::spawn_blocking(move || {
        ensure_windivert_files(Some(&app));
        anticore_core::compat::check_compatibility()
    })
    .await
    .unwrap_or(anticore_core::compat::CompatReport {
        av_detected: vec![],
        vpn_detected: vec![],
        legacy_services: vec![],
        windivert_ok: true,
    })
}

#[tauri::command]
pub async fn repair_driver_files(app: AppHandle) -> Result<bool, String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(not(windows))]
        {
            let _ = app;
            Ok(true)
        }
        #[cfg(windows)]
        {
            Ok(ensure_windivert_files(Some(&app)))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn auto_discover_profile(app: AppHandle) -> Result<Vec<anticore_core::blockcheck::BlockcheckResult>, String> {
    let profiles = anticore_core::profile::builtin_profiles();
    let (tx, mut rx) = tokio::sync::mpsc::channel(10);
    
    let target = "discord.com";
    let handle = tokio::spawn(async move {
        anticore_core::blockcheck::run_blockcheck(target, &profiles, tx).await
    });
    
    while let Some(prog) = rx.recv().await {
        app.emit("blockcheck_progress", prog).ok();
    }
    
    let res = handle.await.map_err(|e| e.to_string())?;
    Ok(res)
}

pub fn scan_legacy_services_sync() -> Vec<LegacyServiceDto> {
    #[cfg(not(windows))]
    return Vec::new();

    #[cfg(windows)]
    {
        let targets = [
            ("GoodbyeDPI", "GoodbyeDPI Servisi"),
            ("goodbyedpi", "GoodbyeDPI Servisi (Küçük Harf)"),
            ("GoodbyeDPI-Turkey", "GoodbyeDPI Türkiye Servisi"),
            ("splitwire", "SplitWire Servisi"),
            ("SplitWire", "SplitWire Servisi"),
            ("splitwire-service", "SplitWire Arka Plan Servisi"),
            ("SplitwireService", "SplitWire Arka Plan Servisi"),
            ("zapret", "Zapret DPI Servisi"),
            ("winws1", "WinWS Servisi 1"),
            ("winws2", "WinWS Servisi 2"),
            ("WireSock", "WireSock Servisi"),
            ("WireSockService", "WireSock Service"),
            ("ProxiFyre", "ProxiFyre SOCKS Proxy"),
            ("WinDivert", "WinDivert Sürücü Servisi"),
            ("WinDivert14", "WinDivert 1.4 Sürücü Servisi"),
        ];

        std::thread::scope(|s| {
            let handles: Vec<_> = targets
                .iter()
                .map(|&(id, name)| {
                    s.spawn(move || {
                        let q = sc_query(id);
                        let installed = q.contains("SERVICE_NAME:") && !q.contains("1060");
                        let status = if !installed {
                            "NOT_INSTALLED"
                        } else if q.contains("RUNNING") {
                            "RUNNING"
                        } else if q.contains("STOPPED") {
                            "STOPPED"
                        } else {
                            "UNKNOWN"
                        };

                        LegacyServiceDto {
                            id: id.to_string(),
                            name: name.to_string(),
                            status: status.to_string(),
                            installed,
                        }
                    })
                })
                .collect();

            handles
                .into_iter()
                .filter_map(|h| h.join().ok())
                .collect()
        })
    }
}

#[tauri::command]
pub async fn scan_legacy_services() -> Vec<LegacyServiceDto> {
    tokio::task::spawn_blocking(scan_legacy_services_sync)
        .await
        .unwrap_or_default()
}

pub fn cleanup_legacy_services_sync(app: AppHandle, service_ids: Option<Vec<String>>) -> Result<Vec<String>, String> {
    #[cfg(not(windows))]
    {
        let _ = app;
        let _ = service_ids;
        return Ok(Vec::new());
    }

    #[cfg(windows)]
    {
        if !is_running_as_admin() {
            return Err("Eski servisleri durdurmak ve kaldırmak için Windows Yönetici (Administrator) yetkisi gereklidir. Lütfen uygulamayı yönetici olarak başlatın.".into());
        }

    // 1. Arka planda çalışan ve dosyaları kilitleyen eski süreçleri sonlandır
    let legacy_procs = ["goodbyedpi.exe", "splitwire.exe", "winws.exe", "wiresock.exe", "sing-box.exe"];
    for p in legacy_procs {
        let _ = silent_command("taskkill").args(["/F", "/IM", p, "/T"]).output();
    }

    // 2. WinDivert sürücü kilitlerini çözmek için sürücü servislerini durdur
    let _ = silent_command("sc").args(["stop", "WinDivert"]).output();
    let _ = silent_command("sc").args(["stop", "WinDivert14"]).output();

    let to_clean = if let Some(ids) = service_ids {
        ids
    } else {
        scan_legacy_services_sync()
            .into_iter()
            .filter(|s| s.installed)
            .map(|s| s.id)
            .collect()
    };

    let mut cleaned = Vec::new();
    let mut failed = Vec::new();

    for srv in &to_clean {
        let _ = silent_command("sc").args(["stop", srv]).output();
        std::thread::sleep(std::time::Duration::from_millis(150));
        let out = silent_command("sc").args(["delete", srv]).output();
        match out {
            Ok(o) if o.status.success() => {
                cleaned.push(srv.clone());
            }
            Ok(o) => {
                let err_msg = String::from_utf8_lossy(&o.stderr);
                let out_msg = String::from_utf8_lossy(&o.stdout);
                let combined = format!("{err_msg} {out_msg}").trim().to_string();
                if combined.contains("1060") {
                    cleaned.push(srv.clone());
                } else {
                    failed.push(format!("{srv}: {combined}"));
                }
            }
            Err(e) => {
                failed.push(format!("{srv}: {e}"));
            }
        }
    }

    // Ek güvence: sürücüleri tekrar durdur
    let _ = silent_command("sc").args(["stop", "WinDivert"]).output();
    let _ = silent_command("sc").args(["stop", "WinDivert14"]).output();

    app.emit(
        "log",
        "[+] Eski süreç ve servis kilitleri temizlendi. Dosyalar artık silinebilir.".to_string(),
    )
    .ok();

    if !failed.is_empty() {
        return Err(format!("Bazı servisler silinemedi: {}", failed.join("; ")));
    }

    Ok(cleaned)
    }
}

#[tauri::command]
pub async fn cleanup_legacy_services(app: AppHandle, service_ids: Option<Vec<String>>) -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(move || cleanup_legacy_services_sync(app, service_ids))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(windows)]
pub fn get_startup_enabled_sync() -> bool {
    // 1. Görev Zamanlayıcısı (Task Scheduler) kontrolü
    let task_exists = silent_command("schtasks")
        .args(["/Query", "/TN", "Anticore"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if task_exists {
        return true;
    }

    // 2. Registry kontrolü (yedek)
    windows_registry::CURRENT_USER
        .open("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .and_then(|k| k.get_string("Anticore"))
        .is_ok()
}

#[cfg(target_os = "macos")]
fn macos_launch_agent_path() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME ortam değişkeni bulunamadı".to_string())?;
    Ok(PathBuf::from(home).join("Library/LaunchAgents/com.monolithworks.anticore.plist"))
}

#[cfg(target_os = "macos")]
pub fn get_startup_enabled_sync() -> bool {
    macos_launch_agent_path().map(|p| p.exists()).unwrap_or(false)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn get_startup_enabled_sync() -> bool {
    false
}

#[tauri::command]
pub async fn get_startup_enabled() -> bool {
    tokio::task::spawn_blocking(get_startup_enabled_sync)
        .await
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn set_startup_enabled_sync(app: AppHandle, enabled: bool) -> Result<(), String> {
    let run_key_path = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy().to_string();
        let tr_arg = format!("\"{}\" --hidden", exe_str);

        // Birincil Yöntem: Windows Task Scheduler (Yönetici yetkisiyle logon anında başlar, WinDivert için UAC'siz şarttır)
        let sch_res = silent_command("schtasks")
            .args([
                "/Create",
                "/TN", "Anticore",
                "/TR", &tr_arg,
                "/SC", "ONLOGON",
                "/RL", "HIGHEST",
                "/F",
            ])
            .output();

        // İkincil Yöntem: Standart HKCU Run anahtarı
        if let Ok(run_key) = windows_registry::CURRENT_USER.create(run_key_path) {
            let _ = run_key.set_string("Anticore", &tr_arg);
        }

        let is_elevated = sch_res.map(|o| o.status.success()).unwrap_or(false);
        if is_elevated {
            app.emit("log", "[+] Windows başlangıcı etkinleştirildi (Task Scheduler - Yönetici Modu)".to_string()).ok();
        } else {
            app.emit("log", "[+] Windows başlangıcı etkinleştirildi (Kayıt Defteri)".to_string()).ok();
        }
    } else {
        // Task Scheduler görevini sil
        let _ = silent_command("schtasks")
            .args(["/Delete", "/TN", "Anticore", "/F"])
            .output();

        // Registry Run değerini sil
        if let Ok(run_key) = windows_registry::CURRENT_USER.create(run_key_path) {
            let _ = run_key.remove_value("Anticore");
        }
        app.emit("log", "[-] Windows başlangıcı devre dışı bırakıldı".to_string()).ok();
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn set_startup_enabled_sync(app: AppHandle, enabled: bool) -> Result<(), String> {
    let plist_path = macos_launch_agent_path()?;
    if enabled {
        if let Some(parent) = plist_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let app_binary = if std::path::Path::new("/Applications/Anticore.app/Contents/MacOS/Anticore").exists() {
            PathBuf::from("/Applications/Anticore.app/Contents/MacOS/Anticore")
        } else {
            std::env::current_exe().map_err(|e| format!("Uygulama yolu alınamadı: {e}"))?
        };

        let plist_content = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.monolithworks.anticore.launcher</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>--hidden</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
            app_binary.to_string_lossy()
        );

        std::fs::write(&plist_path, plist_content)
            .map_err(|e| format!("LaunchAgent dosyası oluşturulamadı: {e}"))?;

        let _ = silent_command("launchctl")
            .args(["load", "-w", &plist_path.to_string_lossy()])
            .output();

        app.emit("log", "[+] macOS başlangıcı etkinleştirildi (LaunchAgent)".to_string()).ok();
    } else {
        let _ = silent_command("launchctl")
            .args(["unload", "-w", &plist_path.to_string_lossy()])
            .output();

        if plist_path.exists() {
            let _ = std::fs::remove_file(&plist_path);
        }
        app.emit("log", "[-] macOS başlangıcı devre dışı bırakıldı".to_string()).ok();
    }
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_startup_enabled_sync(_app: AppHandle, _enabled: bool) -> Result<(), String> {
    Err("Bu platformda başlangıç kaydı desteklenmiyor".into())
}

#[tauri::command]
pub async fn set_startup_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    tokio::task::spawn_blocking(move || set_startup_enabled_sync(app, enabled))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(windows)]
#[tauri::command]
pub fn get_doh_status() -> DohStatusDto {
    let params_path = "SYSTEM\\CurrentControlSet\\Services\\Dnscache\\Parameters";
    if let Ok(k) = windows_registry::LOCAL_MACHINE.open(params_path) {
        let auto_doh_value = k.get_u32("EnableAutoDoh").unwrap_or(0);
        let template = k.get_string("AutoDohTemplate").ok();
        DohStatusDto {
            enabled: auto_doh_value == 2,
            auto_doh_value,
            template,
        }
    } else {
        DohStatusDto {
            enabled: false,
            auto_doh_value: 0,
            template: None,
        }
    }
}

#[cfg(not(windows))]
#[tauri::command]
pub fn get_doh_status() -> DohStatusDto {
    DohStatusDto {
        enabled: false,
        auto_doh_value: 0,
        template: None,
    }
}

#[cfg(windows)]
#[tauri::command]
pub fn apply_doh_registry(app: AppHandle, template: Option<String>) -> Result<(), String> {
    if !is_running_as_admin() {
        return Err("DoH (DNS over HTTPS) kayıt defteri anahtarlarını yazmak için Windows yönetici (Administrator) yetkisi gereklidir.".into());
    }
    back_up_network_settings(&app)?;
    let params_path = "SYSTEM\\CurrentControlSet\\Services\\Dnscache\\Parameters";
    let key = windows_registry::LOCAL_MACHINE
        .create(params_path)
        .map_err(|e| format!("Dnscache kayıt defteri açılamadı (Yönetici yetkisi gerekli): {e}"))?;

    key.set_u32("EnableAutoDoh", crate::dns_restore::AUTO_DOH_ON)
        .map_err(|e| format!("EnableAutoDoh yazılamadı: {e}"))?;

    if let Some(tpl) = &template {
        if !tpl.trim().is_empty() {
            key.set_string("AutoDohTemplate", tpl.trim())
                .map_err(|e| format!("AutoDohTemplate yazılamadı: {e}"))?;
        }
    }

    crate::net_teardown::flush_dns_cache();
    app.emit(
        "log",
        "[+] DoH (DNS over HTTPS) kayıt defterine eklendi (EnableAutoDoh=2, Native Registry)".to_string(),
    )
    .ok();
    Ok(())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn apply_doh_registry(app: AppHandle, _template: Option<String>) -> Result<(), String> {
    app.emit("log", "[*] DoH kayıt defteri Windows'a özgüdür; bu platformda yerel DNS kullanılmaktadır".to_string()).ok();
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn reset_doh_registry(app: AppHandle) -> Result<(), String> {
    if !is_running_as_admin() {
        return Err("DoH kayıt defteri anahtarlarını silmek için Windows yönetici (Administrator) yetkisi gereklidir.".into());
    }
    let params_path = "SYSTEM\\CurrentControlSet\\Services\\Dnscache\\Parameters";
    let key = windows_registry::LOCAL_MACHINE
        .create(params_path)
        .map_err(|e| format!("Dnscache kayıt defteri açılamadı (Yönetici yetkisi gerekli): {e}"))?;

    let _ = key.remove_value("EnableAutoDoh");
    let _ = key.remove_value("AutoDohTemplate");

    if let Ok(val) = key.get_u32("EnableAutoDoh") {
        if val != 0 {
            let _ = key.set_u32("EnableAutoDoh", 0);
        }
    }

    crate::net_teardown::flush_dns_cache();
    app.emit("log", "[-] DoH kayıt defterinden kaldırıldı ve DNS önbelleği temizlendi".to_string()).ok();
    Ok(())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn reset_doh_registry(app: AppHandle) -> Result<(), String> {
    app.emit("log", "[*] DoH kayıt defteri Windows'a özgüdür; sıfırlama adımı atlandı".to_string()).ok();
    Ok(())
}

#[tauri::command]
pub async fn factory_reset(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let engine = app.state::<Engine>();
        engine.stop().ok();

        // 1. Blacklist varsayılana sıfırlanır
        std::fs::write(blacklist_path(&app), anticore_core::config::DEFAULT_BLACKLIST)
            .map_err(|e| format!("Blacklist sıfırlanamadı: {e}"))?;
        let new_bl = load_blacklist(&app);
        engine.update_blacklist(new_bl);

        // 2. Özel profiller kaldırılır
        let _ = std::fs::remove_file(profiles_path(&app));

        // 3. Yapılandırma varsayılana döndürülür
        let default_cfg = crate::service::EngineConfig::default();
        let cfg_dto = EngineConfigDto {
            pasif_savunma: default_cfg.pasif_savunma,
            quic_engelle: default_cfg.quic_engelle,
            lan_share: default_cfg.lan_share,
            all_sites: default_cfg.all_sites,
        };
        std::fs::write(
            config_path(&app),
            serde_json::to_string_pretty(&cfg_dto).map_err(|e| e.to_string())?,
        )
        .map_err(|e| format!("Yapılandırma sıfırlanamadı: {e}"))?;

        // 4. Bağımsız motor pid dosyasını kaldır
        let _ = std::fs::remove_file(app_dir(&app).join("detached.pid"));
        invalidate_bg_status_cache();

        // 5. Başlangıçta çalıştırma görev ve kayıtlarını sil
        set_startup_enabled_sync(app.clone(), false).ok();

        // 6. DNS ve DoH kayıt defterini sıfırla
        #[cfg(any(windows, target_os = "macos"))]
        if let Err(error) = restore_network_settings(&app) {
            app.emit("log", format!("[!] {error}")).ok();
        }

        // 7. Log dosyasını temizle
        clear_log_file(app.clone()).ok();

        app.emit(
            "log",
            "[!] Fabrika sıfırlama tamamlandı: Tüm profiller, hedef listesi, DNS ayarları ve yapılandırma varsayılana döndürüldü.".to_string(),
        )
        .ok();
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn purge_system(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        app.emit("log", "[!] Kapsamlı sistem temizliği başlatıldı. Tüm Anticore bileşenleri siliniyor...".to_string()).ok();

        // 1. Canlı motoru durdur
        app.state::<Engine>().stop().ok();

        // 2. Servis ve süreçleri durdur/kaldır
        #[cfg(target_os = "macos")]
        {
            let plist_path = std::path::Path::new("/Library/LaunchDaemons/com.monolithworks.anticore.plist");
            if plist_path.exists() {
                let _ = silent_command("launchctl").args(["bootout", "system", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output();
                let _ = silent_command("launchctl").args(["unload", "-w", "/Library/LaunchDaemons/com.monolithworks.anticore.plist"]).output();
                let _ = std::fs::remove_file(plist_path);
            }
            let _ = silent_command("pkill").args(["-9", "-f", "anticore-cli"]).output();
            clear_pf_rules();
        }

        #[cfg(windows)]
        {
            // Windows Servisini durdur ve sil
            let _ = silent_command("sc").args(["stop", SERVICE_NAME]).output();
            let _ = silent_command("sc").args(["delete", SERVICE_NAME]).output();
            // WinDivert sürücüsünü durdur
            let _ = silent_command("net").args(["stop", "WinDivert"]).output();
            // anticore-cli süreçlerini sonlandır
            let _ = silent_command("taskkill").args(["/F", "/IM", "anticore-cli.exe"]).output();
        }

        // 3. DNS ve DoH kayıtlarını sıfırla, önbelleği boşalt
        #[cfg(any(windows, target_os = "macos"))]
        if let Err(error) = restore_network_settings(&app) {
            app.emit("log", format!("[!] {error}")).ok();
        }
        crate::net_teardown::flush_dns_cache();

        // 4. Başlangıç görevlerini (schtasks / registry) sil
        set_startup_enabled_sync(app.clone(), false).ok();
        #[cfg(windows)]
        {
            let _ = silent_command("schtasks").args(["/Delete", "/TN", "AnticoreAutoStart", "/F"]).output();
            let _ = silent_command("schtasks").args(["/Delete", "/TN", "Anticore", "/F"]).output();
            let run_key_path = r"Software\Microsoft\Windows\CurrentVersion\Run";
            if let Ok(run_key) = windows_registry::CURRENT_USER.create(run_key_path) {
                let _ = run_key.remove_value("Anticore");
            }
        }

        // 5. Masaüstü ve Başlat Menüsü kısayollarını temizle (Windows)
        #[cfg(windows)]
        {
            let ps_clean_shortcuts = r#"
                $desktop = [Environment]::GetFolderPath('Desktop')
                $commonDesktop = [Environment]::GetFolderPath('CommonDesktopDirectory')
                $startMenu = [Environment]::GetFolderPath('Programs')
                $commonStartMenu = [Environment]::GetFolderPath('CommonPrograms')
                $paths = @(
                    "$desktop\Anticore.lnk",
                    "$commonDesktop\Anticore.lnk",
                    "$startMenu\Anticore.lnk",
                    "$startMenu\Anticore",
                    "$commonStartMenu\Anticore.lnk",
                    "$commonStartMenu\Anticore"
                )
                foreach ($p in $paths) {
                    if (Test-Path $p) { Remove-Item -Path $p -Recurse -Force -ErrorAction SilentlyContinue }
                }
            "#;
            let _ = silent_command("powershell").args(["-NoProfile", "-NonInteractive", "-Command", ps_clean_shortcuts]).output();
        }

        // 6. Uygulama veri dizinini (AppData / config) temizle
        let data_dir = app_dir(&app);
        if data_dir.exists() {
            let _ = std::fs::remove_dir_all(&data_dir);
        }

        // 7. Kendi kendini kaldırma / ikili dosya silme betiğini arka planda başlat
        #[cfg(windows)]
        let current_exe = std::env::current_exe().ok();
        let app_pid = std::process::id();

        #[cfg(windows)]
        if let Some(exe) = current_exe {
            let exe_str = exe.to_string_lossy().to_string();
            let install_dir = exe.parent();
            let uninstaller = install_dir.map(|d| d.join("uninstall.exe"));

            let batch_path = std::env::temp_dir().join(format!("anticore_purge_{}.bat", app_pid));
            let batch_content = if let Some(ref uninst) = uninstaller {
                if uninst.is_file() {
                    format!(
                        "@echo off\r\ntimeout /t 2 /nobreak >nul\r\ntaskkill /F /PID {pid} >nul 2>&1\r\n\"{uninst_path}\" /S\r\n(goto) 2>nul & del \"%~f0\"\r\n",
                        pid = app_pid,
                        uninst_path = uninst.to_string_lossy()
                    )
                } else {
                    format!(
                        "@echo off\r\ntimeout /t 2 /nobreak >nul\r\ntaskkill /F /PID {pid} >nul 2>&1\r\n:retry\r\ndel /F /Q \"{exe_path}\" >nul 2>&1\r\nif exist \"{exe_path}\" (\r\n  timeout /t 1 /nobreak >nul\r\n  goto retry\r\n)\r\n(goto) 2>nul & del \"%~f0\"\r\n",
                        pid = app_pid,
                        exe_path = exe_str
                    )
                }
            } else {
                format!(
                    "@echo off\r\ntimeout /t 2 /nobreak >nul\r\ntaskkill /F /PID {pid} >nul 2>&1\r\n:retry\r\ndel /F /Q \"{exe_path}\" >nul 2>&1\r\nif exist \"{exe_path}\" (\r\n  timeout /t 1 /nobreak >nul\r\n  goto retry\r\n)\r\n(goto) 2>nul & del \"%~f0\"\r\n",
                    pid = app_pid,
                    exe_path = exe_str
                )
            };

            if std::fs::write(&batch_path, batch_content).is_ok() {
                let _ = silent_command("cmd").args(["/C", &batch_path.to_string_lossy()]).spawn();
            }
        }

        #[cfg(target_os = "macos")]
        {
            let cmd = format!(
                "nohup sh -c 'sleep 2; kill -9 {} 2>/dev/null; rm -rf /Applications/Anticore.app ~/Library/Application\\ Support/com.monolithworks.anticore ~/Library/LaunchAgents/com.monolithworks.anticore.plist /etc/sudoers.d/anticore /etc/sudoers.d/com.monolithworks.anticore /var/log/anticore.*' >/dev/null 2>&1 &",
                app_pid
            );
            let _ = silent_command("sh").args(["-c", &cmd]).spawn();
        }

        // 8. Uygulamayı 800ms sonra sonlandır
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(800));
            std::process::exit(0);
        });

        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn dns_leak_test() -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        {
            let script = r#"
try {
    $result = Resolve-DnsName -Name discord.com -Type A -ErrorAction Stop
    $server = (Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object {$_.ServerAddresses}).ServerAddresses -join ', '
    "Resolved using: $server"
} catch {
    "Failed to resolve: $_"
}
"#;
            let out = run_powershell(script);
            Ok(out.trim().to_string())
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = std::process::Command::new("dig").args(["discord.com", "+short"]).output() {
                let res = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !res.is_empty() {
                    return Ok(format!("Çözümlendi: {res}"));
                }
            }
            if let Ok(out) = std::process::Command::new("host").arg("discord.com").output() {
                let res = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Ok(res);
            }
            Ok("DNS sorgusu tamamlanamadı".into())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            Ok("Platformda desteklenmiyor".into())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn repair_discord_updates(app: AppHandle) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        {
            let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
Get-Process -Name Discord, DiscordPTB, DiscordCanary -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500

Clear-DnsClientCache
ipconfig /flushdns

$discordFolders = @('Discord', 'DiscordPTB', 'DiscordCanary')
foreach ($f in $discordFolders) {
    $localDiscord = Join-Path $env:LOCALAPPDATA $f
    if (Test-Path $localDiscord) {
        Remove-Item -Path (Join-Path $localDiscord 'Update.exe.log') -Force -ErrorAction SilentlyContinue
        Remove-Item -Path (Join-Path $localDiscord 'Squirrel.log') -Force -ErrorAction SilentlyContinue
        Get-ChildItem -Path $localDiscord -Filter 'Squirrel-tmp*' -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
}

"Discord güncelleme kilitleri ve DNS önbelleği başarıyla temizlendi."
"#;
            let out = run_powershell(script);
            app.emit("log", "[+] Discord güncelleme döngüsü onarıldı".to_string()).ok();
            Ok(out.trim().to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("pkill").args(["-f", "Discord"]).status();
            let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
            let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();
            app.emit("log", "[+] Discord süreçleri ve macOS DNS önbelleği yenilendi".to_string()).ok();
            Ok("Discord süreçleri ve DNS önbelleği başarıyla temizlendi.".to_string())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            app.emit("log", "[*] Discord onarımı bu platformda desteklenmiyor".to_string()).ok();
            Ok("Desteklenmeyen platform".into())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn clear_discord_cache(app: AppHandle) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        {
            let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
Get-Process -Name Discord, DiscordPTB, DiscordCanary -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500

$discordNames = @('discord', 'discordptb', 'discordcanary')
foreach ($name in $discordNames) {
    $appDataDiscord = Join-Path $env:APPDATA $name
    if (Test-Path $appDataDiscord) {
        $caches = @('Cache', 'Code Cache', 'GPUCache', 'DawnCache', 'DawnGraphiteCache', 'blob_storage', 'Session Storage', 'DIPS', 'lockfile')
        foreach ($c in $caches) {
            $p = Join-Path $appDataDiscord $c
            if (Test-Path $p) {
                Remove-Item -Path $p -Recurse -Force -ErrorAction SilentlyContinue
            }
        }
        $netPersistent = Join-Path $appDataDiscord 'Network\Network Persistent State'
        if (Test-Path $netPersistent) {
            Remove-Item -Path $netPersistent -Force -ErrorAction SilentlyContinue
        }
    }
}

Clear-DnsClientCache
ipconfig /flushdns

"Discord önbelleği (Cache / GPU / Network State) ve DNS önbelleği başarıyla temizlendi."
"#;
            let out = run_powershell(script);
            app.emit("log", "[+] Discord önbellek dosyaları temizlendi".to_string()).ok();
            Ok(out.trim().to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("pkill").args(["-f", "Discord"]).status();
            if let Some(home) = std::env::var_os("HOME") {
                for app_name in &["discord", "discordptb", "discordcanary"] {
                    let discord_dir = std::path::PathBuf::from(&home).join("Library/Application Support").join(app_name);
                    if discord_dir.exists() {
                        let caches = ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnGraphiteCache", "blob_storage", "Session Storage", "DIPS", "lockfile"];
                        for c in &caches {
                            let _ = std::fs::remove_dir_all(discord_dir.join(c));
                        }
                        let _ = std::fs::remove_file(discord_dir.join("Network/Network Persistent State"));
                    }
                }
            }
            let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
            let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();
            app.emit("log", "[+] Discord önbellek dosyaları temizlendi".to_string()).ok();
            Ok("Discord önbelleği (Cache / GPU / Network State) ve DNS önbelleği başarıyla temizlendi.".to_string())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            app.emit("log", "[*] Discord önbellek temizleme bu platformda desteklenmiyor".to_string()).ok();
            Ok("Discord önbellek temizleme bu platformda desteklenmiyor.".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn flush_dns_and_renew_adapters(app: AppHandle) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        crate::net_teardown::flush_dns_cache();
        #[cfg(windows)]
        {
            let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
Clear-DnsClientCache
ipconfig /flushdns
ipconfig /renew
"DNS önbelleği temizlendi ve ağ bağdaştırıcıları (DHCP) başarıyla yenilendi."
"#;
            let out = run_powershell(script);
            app.emit("log", "[+] Windows DNS önbelleği temizlendi ve bağdaştırıcılar yenilendi".to_string()).ok();
            Ok(out.trim().to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
            let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();
            app.emit("log", "[+] macOS DNS önbelleği temizlendi (dscacheutil & mDNSResponder)".to_string()).ok();
            Ok("macOS DNS önbelleği başarıyla temizlendi.".to_string())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            app.emit("log", "[+] DNS önbelleği temizlendi".to_string()).ok();
            Ok("DNS önbelleği temizlendi.".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn reset_network_stack(app: AppHandle) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        {
            if !is_running_as_admin() {
                return Err("Ağ yığınını ve Winsock katmanını sıfırlamak için Windows Yönetici (Administrator) yetkisi gereklidir. Lütfen uygulamayı yönetici olarak başlatın.".into());
            }
            let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
netsh winsock reset
netsh int ip reset
ipconfig /flushdns
"Winsock kataloğu ve TCP/IP protokol yığını başarıyla sıfırlandı. Değişikliklerin tam devreye girmesi için bilgisayarınızı yeniden başlatmanız önerilir."
"#;
            let out = run_powershell(script);
            app.emit("log", "[+] Winsock ve TCP/IP ağ yığını başarıyla sıfırlandı".to_string()).ok();
            Ok(out.trim().to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("dscacheutil").arg("-flushcache").status();
            let _ = std::process::Command::new("killall").args(["-HUP", "mDNSResponder"]).status();
            clear_pf_rules();
            app.emit("log", "[+] macOS ağ ve paket filtresi (pfctl) yığını başarıyla temizlendi".to_string()).ok();
            Ok("macOS DNS ve paket filtresi (pf) kuralları başarıyla sıfırlandı.".to_string())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            app.emit("log", "[+] Ağ yığını sıfırlandı".to_string()).ok();
            Ok("Ağ yığını sıfırlandı.".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------- GITHUB UPDATER & SÜRÜM YÖNETİMİ ----------

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UpdateInfoDto {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_name: String,
    pub release_notes: String,
    pub html_url: String,
    pub download_url: Option<String>,
    pub setup_url: Option<String>,
    pub portable_exe_url: Option<String>,
    pub portable_zip_url: Option<String>,
    pub is_portable: bool,
    pub published_at: String,
}

pub fn is_current_app_portable() -> bool {
    #[cfg(windows)]
    {
        if let Ok(exe_path) = std::env::current_exe() {
            let path_str = exe_path.to_string_lossy().to_lowercase();
            if path_str.contains("program files") || path_str.contains(r"appdata\local\programs") {
                return false;
            }
            if let Some(parent) = exe_path.parent() {
                if parent.join("Uninstall Anticore.exe").exists() || parent.join("uninstall.exe").exists() {
                    return false;
                }
            }
            return true;
        }
    }
    false
}

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[tauri::command]
pub fn get_app_version() -> String {
    APP_VERSION.to_string()
}

#[tauri::command]
pub fn open_browser_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Geçersiz URL protokolü".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("URL açılamadı: {e}"))
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    #[allow(dead_code)]
    updated_at: Option<String>,
}

#[allow(dead_code)]
fn parse_iso_timestamp(s: &str) -> u64 {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.timestamp().max(0) as u64)
        .unwrap_or(0)
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct GhRelease {
    tag_name: Option<String>,
    name: Option<String>,
    body: Option<String>,
    html_url: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct LatestJsonPlatform {
    url: Option<String>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct LatestJson {
    version: Option<String>,
    notes: Option<String>,
    pub_date: Option<String>,
    #[serde(default)]
    platforms: std::collections::HashMap<String, LatestJsonPlatform>,
}

fn trigger_update_notification(app: &AppHandle, tag: &str, _title: &str) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static UPDATE_NOTIFIED: AtomicBool = AtomicBool::new(false);
    if !UPDATE_NOTIFIED.swap(true, Ordering::SeqCst) {
        use tauri_plugin_notification::NotificationExt;
        let clean = tag.trim().trim_start_matches('v');
        let notif_body = format!("Anticore v{} hazır! İndirmek veya güncellemek için tıklayın.", clean);
        let _ = app
            .notification()
            .builder()
            .title("Anticore")
            .body(&notif_body)
            .show();
    }
}

/// GitHub Releases API'ye doğrudan HTTPS isteği (ureq/rustls).
/// API 403 (Rate Limit) veya ağ engeli verirse, doğrudan GitHub CDN üzerindeki
/// sınırsız `latest.json` dosyasını yedek (fallback) kanal olarak kullanır.
#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    repo_override: Option<String>,
    token_override: Option<String>,
) -> Result<UpdateInfoDto, String> {
    tokio::task::spawn_blocking(move || {
        let repo = repo_override
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "MonarchDevLab/Anticore".to_string());
        let current_ver = APP_VERSION;

        let uri = format!("https://api.github.com/repos/{}/releases/latest", repo.trim());
        let mut req = ureq::get(&uri)
            .set("User-Agent", &format!("Anticore-Desktop/{current_ver}"))
            .set("Accept", "application/vnd.github+json")
            .timeout(std::time::Duration::from_secs(5));

        let token = token_override
            .filter(|s| !s.trim().is_empty())
            .or_else(|| std::env::var("GITHUB_TOKEN").ok())
            .or_else(|| std::env::var("GH_TOKEN").ok());

        if let Some(tok) = token {
            req = req.set("Authorization", &format!("Bearer {}", tok.trim()));
        }

        let api_result = req.call();

        // 1. Birincil Yol: GitHub Releases REST API
        if let Ok(resp) = api_result {
            if let Ok(parsed) = resp.into_json::<GhRelease>() {
                let latest_tag = parsed.tag_name.unwrap_or_default();
                let clean_tag = latest_tag.trim().trim_start_matches('v').to_string();
                let has_update = is_newer_version(current_ver, &clean_tag);
                let is_portable = is_current_app_portable();

                let mut win_setup_url = None;
                let mut win_portable_exe_url = None;
                let mut win_portable_zip_url = None;
                let mut android_apk_url = None;

                for a in &parsed.assets {
                    if a.name.contains("cli") || a.name.contains("daemon") {
                        continue;
                    }
                    if a.name.ends_with("-setup.exe") {
                        win_setup_url = Some(a.browser_download_url.clone());
                    } else if a.name.ends_with("-portable.zip") {
                        win_portable_zip_url = Some(a.browser_download_url.clone());
                    } else if a.name == "Anticore.exe" || a.name.ends_with("_portable.exe") {
                        win_portable_exe_url = Some(a.browser_download_url.clone());
                    } else if a.name.ends_with(".apk") {
                        android_apk_url = Some(a.browser_download_url.clone());
                    }
                }

                #[cfg(windows)]
                let (setup_url, portable_exe_url, portable_zip_url) = (
                    win_setup_url.clone(),
                    win_portable_exe_url.clone(),
                    win_portable_zip_url.clone(),
                );
                #[cfg(not(windows))]
                let (setup_url, portable_exe_url, portable_zip_url): (Option<String>, Option<String>, Option<String>) = (
                    None,
                    None,
                    None,
                );
                let _ = (&win_setup_url, &win_portable_exe_url, &win_portable_zip_url, &android_apk_url);

                let download_url = {
                    #[cfg(target_os = "macos")]
                    {
                        #[cfg(target_arch = "aarch64")]
                        {
                            parsed
                                .assets
                                .iter()
                                .filter(|a| !a.name.contains("cli") && !a.name.contains("daemon"))
                                .find(|a| (a.name.contains("aarch64") || a.name.contains("arm64")) && a.name.ends_with(".pkg"))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| (a.name.contains("aarch64") || a.name.contains("arm64")) && a.name.ends_with(".dmg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| a.name.ends_with(".pkg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| a.name.ends_with(".dmg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| (a.name.contains("aarch64") || a.name.contains("arm64")) && a.name.ends_with(".tar.gz")))
                                .map(|a| a.browser_download_url.clone())
                        }
                        #[cfg(not(target_arch = "aarch64"))]
                        {
                            parsed
                                .assets
                                .iter()
                                .filter(|a| !a.name.contains("cli") && !a.name.contains("daemon"))
                                .find(|a| (a.name.contains("x64") || a.name.contains("x86_64")) && a.name.ends_with(".pkg"))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| (a.name.contains("x64") || a.name.contains("x86_64")) && a.name.ends_with(".dmg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| a.name.ends_with(".pkg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| a.name.ends_with(".dmg")))
                                .or_else(|| parsed.assets.iter().filter(|a| !a.name.contains("cli") && !a.name.contains("daemon")).find(|a| (a.name.contains("x64") || a.name.contains("x86_64")) && a.name.ends_with(".tar.gz")))
                                .map(|a| a.browser_download_url.clone())
                        }
                    }
                    #[cfg(target_os = "android")]
                    {
                        android_apk_url.clone().or_else(|| {
                            Some(format!(
                                "https://github.com/{}/releases/download/v{clean_tag}/Anticore-v{clean_tag}.apk",
                                repo.trim()
                            ))
                        })
                    }
                    #[cfg(all(not(target_os = "macos"), not(target_os = "android")))]
                    {
                        win_setup_url.clone()
                            .or_else(|| win_portable_exe_url.clone())
                    }
                };

                let display_version = clean_tag.clone();
                let release_title = format!("Anticore v{clean_tag}");

                if has_update {
                    trigger_update_notification(&app, &display_version, &release_title);
                }

                let release_notes = strip_emojis(&parsed.body.unwrap_or_default());
                return Ok(UpdateInfoDto {
                    has_update,
                    current_version: current_ver.to_string(),
                    latest_version: display_version,
                    release_name: release_title,
                    release_notes,
                    html_url: parsed.html_url.unwrap_or_else(|| format!("https://github.com/{repo}/releases")),
                    download_url,
                    setup_url,
                    portable_exe_url,
                    portable_zip_url,
                    is_portable,
                    published_at: parsed.published_at.unwrap_or_default(),
                });
            }
        }

        // 2. İkincil Yol (Rate Limit ve Ağ Fallback): Doğrudan GitHub CDN latest.json
        let cdn_uri = format!("https://github.com/{}/releases/latest/download/latest.json", repo.trim());
        let cdn_resp = ureq::get(&cdn_uri)
            .set("User-Agent", &format!("Anticore-Desktop/{current_ver}"))
            .timeout(std::time::Duration::from_secs(6))
            .call();

        if let Ok(resp) = cdn_resp {
            if let Ok(latest_meta) = resp.into_json::<LatestJson>() {
                let latest_version = latest_meta.version.unwrap_or_default();
                let clean_ver = latest_version.trim().trim_start_matches('v').to_string();
                let has_update = is_newer_version(current_ver, &clean_ver);
                let is_portable = is_current_app_portable();

                let win_setup_url = Some(format!(
                    "https://github.com/{}/releases/download/v{clean_ver}/Anticore_{clean_ver}_x64-setup.exe",
                    repo.trim()
                ));
                let win_portable_exe_url = Some(format!(
                    "https://github.com/{}/releases/download/v{clean_ver}/Anticore.exe",
                    repo.trim()
                ));
                let win_portable_zip_url = Some(format!(
                    "https://github.com/{}/releases/download/v{clean_ver}/Anticore_{clean_ver}_x64-portable.zip",
                    repo.trim()
                ));

                #[cfg(windows)]
                let (setup_url, portable_exe_url, portable_zip_url) = (
                    win_setup_url.clone(),
                    win_portable_exe_url.clone(),
                    win_portable_zip_url.clone(),
                );
                #[cfg(not(windows))]
                let (setup_url, portable_exe_url, portable_zip_url): (Option<String>, Option<String>, Option<String>) = (
                    None,
                    None,
                    None,
                );
                let _ = (&win_setup_url, &win_portable_exe_url, &win_portable_zip_url);

                let download_url = {
                    #[cfg(target_os = "macos")]
                    {
                        #[cfg(target_arch = "aarch64")]
                        {
                            latest_meta
                                .platforms
                                .get("darwin-aarch64")
                                .or_else(|| latest_meta.platforms.get("darwin-arm64"))
                                .and_then(|p| p.url.clone())
                                .or_else(|| Some(format!("https://github.com/{}/releases/latest", repo.trim())))
                        }
                        #[cfg(not(target_arch = "aarch64"))]
                        {
                            latest_meta
                                .platforms
                                .get("darwin-x86_64")
                                .and_then(|p| p.url.clone())
                                .or_else(|| Some(format!("https://github.com/{}/releases/latest", repo.trim())))
                        }
                    }
                    #[cfg(target_os = "android")]
                    {
                        Some(format!(
                            "https://github.com/{}/releases/download/v{clean_ver}/Anticore-v{clean_ver}.apk",
                            repo.trim()
                        ))
                    }
                    #[cfg(all(not(target_os = "macos"), not(target_os = "android")))]
                    {
                        win_setup_url.clone()
                            .or_else(|| win_portable_exe_url.clone())
                    }
                };

                let display_version = clean_ver.clone();
                let release_title = format!("Anticore v{clean_ver}");

                if has_update {
                    trigger_update_notification(&app, &display_version, &release_title);
                }

                let release_notes = strip_emojis(&latest_meta.notes.unwrap_or_default());
                return Ok(UpdateInfoDto {
                    has_update,
                    current_version: current_ver.to_string(),
                    latest_version: display_version,
                    release_name: release_title,
                    release_notes,
                    html_url: format!("https://github.com/{repo}/releases/tag/v{clean_ver}"),
                    download_url,
                    setup_url,
                    portable_exe_url,
                    portable_zip_url,
                    is_portable,
                    published_at: latest_meta.pub_date.unwrap_or_default(),
                });
            }
        }

        Err("Güncelleme sunucusuna ulaşılamadı (GitHub API ve CDN yedek kanalı yanıt vermedi).".into())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// İndirme adresi yalnızca GitHub sürüm varlıklarına izin verir (rastgele URL'den çalıştırılabilir dosya indirmeyi engeller).
fn is_trusted_release_url(url: &str) -> bool {
    url.starts_with("https://github.com/") && url.contains("/releases/download/") && !url.contains("..")
}

/// Tauri güncelleyici biçimi: açık anahtar ve imza, minisign metninin base64 kodlu hâlidir.
#[cfg(not(target_os = "android"))]
fn verify_minisign(pubkey_b64: &str, sig_b64: &str, data: &[u8]) -> Result<(), String> {
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD;
    let decode_text = |v: &str| -> Result<String, String> {
        let raw = b64.decode(v.trim()).map_err(|e| format!("Base64 çözülemedi: {e}"))?;
        String::from_utf8(raw).map_err(|e| format!("Geçersiz UTF-8: {e}"))
    };
    let public_key = minisign_verify::PublicKey::decode(&decode_text(pubkey_b64)?)
        .map_err(|e| format!("Açık anahtar geçersiz: {e}"))?;
    let signature = minisign_verify::Signature::decode(&decode_text(sig_b64)?)
        .map_err(|e| format!("İmza biçimi geçersiz: {e}"))?;
    public_key
        .verify(data, &signature, false)
        .map_err(|e| format!("Güncelleme paketi imzası doğrulanamadı, kurulum iptal edildi: {e}"))
}

/// "<url>.sig" varsa paketi gömülü updater açık anahtarıyla (minisign) doğrular.
/// İmza yayınlanmamışsa (404) doğrulama atlanır; imza vardır ama eşleşmezse indirme reddedilir.
#[cfg(not(target_os = "android"))]
fn verify_release_signature(app: &AppHandle, download_url: &str, file: &std::path::Path) -> Result<(), String> {
    let sig_url = format!("{download_url}.sig");
    let sig_b64 = match ureq::get(&sig_url)
        .set("User-Agent", &format!("Anticore-Desktop/{APP_VERSION}"))
        .timeout(std::time::Duration::from_secs(20))
        .call()
    {
        Ok(resp) => resp.into_string().map_err(|e| format!("İmza dosyası okunamadı: {e}"))?,
        Err(ureq::Error::Status(404, _)) => {
            app.emit("log", "[!] Güncelleme için .sig bulunamadı, imza doğrulaması atlandı".to_string()).ok();
            return Ok(());
        }
        Err(e) => return Err(format!("Güncelleme imzası indirilemedi: {e}")),
    };

    let pubkey_b64 = app
        .config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .ok_or("Güncelleyici açık anahtarı yapılandırmada bulunamadı")?
        .to_string();

    let data = std::fs::read(file).map_err(|e| format!("İndirilen paket okunamadı: {e}"))?;
    verify_minisign(&pubkey_b64, &sig_b64, &data)?;
    app.emit("log", "[+] Güncelleme paketi imzası doğrulandı".to_string()).ok();
    Ok(())
}

#[tauri::command]
pub async fn install_update_direct(
    app: AppHandle,
    download_url: String,
) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        use std::io::{Read, Write};

        if !download_url.starts_with("http://") && !download_url.starts_with("https://") {
            return Err("Geçersiz indirme bağlantısı".into());
        }

        #[cfg(target_os = "android")]
        {
            let lower = download_url.to_lowercase();
            let safe_url = if lower.ends_with(".exe")
                || lower.ends_with(".msi")
                || lower.ends_with(".zip")
                || lower.ends_with(".pkg")
                || lower.ends_with(".dmg")
            {
                if let Some(idx) = download_url.find("/releases/download/v") {
                    let after = &download_url[idx + "/releases/download/v".len()..];
                    if let Some(slash) = after.find('/') {
                        let ver = &after[..slash];
                        let base = &download_url[..idx];
                        format!("{base}/releases/download/v{ver}/Anticore-v{ver}.apk")
                    } else {
                        "https://github.com/MonarchDevLab/Anticore/releases/latest".to_string()
                    }
                } else {
                    "https://github.com/MonarchDevLab/Anticore/releases/latest".to_string()
                }
            } else {
                download_url
            };
            return open_browser_url(app, safe_url);
        }

        #[cfg(not(target_os = "android"))]
        {
            if !is_trusted_release_url(&download_url) {
                // Sürüm sayfası gibi indirilebilir olmayan GitHub adresleri tarayıcıda açılır.
                if download_url.starts_with("https://github.com/") {
                    return open_browser_url(app, download_url);
                }
                return Err("Güncelleme bağlantısı yalnızca GitHub sürüm (releases/download) adreslerinden kabul edilir".into());
            }

            if download_url.ends_with(".zip") {
                return Err("Taşınabilir ZIP arşivleri doğrudan güncellenemez. Lütfen Kurulum Paketi (.exe) kullanın veya Ayarlar menüsünden manuel indirin.".into());
            }

            let is_portable = is_current_app_portable();
            let temp_dir = std::env::temp_dir();

            let is_portable_exe = is_portable && (download_url.ends_with("Anticore.exe") || (!download_url.ends_with("-setup.exe") && download_url.ends_with(".exe")));

            let pid = std::process::id();
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();

            let filename = if is_portable_exe {
                format!("Anticore_New_Update_{}_{}.exe", pid, ts)
            } else if download_url.ends_with(".pkg") {
                format!("Anticore_Update_{}_{}.pkg", pid, ts)
            } else if download_url.ends_with(".dmg") {
                format!("Anticore_Update_{}_{}.dmg", pid, ts)
            } else {
                format!("Anticore_Update_Setup_{}_{}.exe", pid, ts)
            };

            let mut target_file_path = temp_dir.join(&filename);

            // Toplam süre sınırı yok: yavaş hatlarda büyük paket yarıda kesilmesin; yalnızca bağlantı ve okuma boşta süresi sınırlıdır.
            let resp = ureq::AgentBuilder::new()
                .timeout_connect(std::time::Duration::from_secs(20))
                .timeout_read(std::time::Duration::from_secs(60))
                .build()
                .get(&download_url)
                .set("User-Agent", &format!("Anticore-Desktop/{}", APP_VERSION))
                .call()
                .map_err(|e| format!("İndirme başlatılamadı: {e}"))?;

            let total_bytes: u64 = resp.header("Content-Length")
                .and_then(|h| h.parse().ok())
                .unwrap_or(0);

            let mut reader = resp.into_reader();
            let mut file = match std::fs::File::create(&target_file_path) {
                Ok(f) => f,
                Err(e) => {
                    // temp_dir izin kısıtlamasına takıldıysa app_cache_dir'e geç
                    if let Ok(cache) = app.path().app_cache_dir() {
                        let _ = std::fs::create_dir_all(&cache);
                        let fallback = cache.join(&filename);
                        match std::fs::File::create(&fallback) {
                            Ok(f) => {
                                target_file_path = fallback;
                                f
                            }
                            Err(e2) => return Err(format!("Geçici dosya oluşturulamadı (İzin hatası: {e} / {e2})")),
                        }
                    } else {
                        return Err(format!("Geçici dosya oluşturulamadı (İzin hatası: {e})"));
                    }
                }
            };

            let mut buffer = [0u8; 64 * 1024];
            let mut downloaded: u64 = 0;

            #[derive(Clone, Serialize)]
            struct ProgressPayload {
                downloaded: u64,
                total: u64,
            }

            loop {
                let bytes_read = reader.read(&mut buffer)
                    .map_err(|e| format!("İndirme sırasında veri okuma hatası: {e}"))?;
                if bytes_read == 0 {
                    break;
                }
                file.write_all(&buffer[..bytes_read])
                    .map_err(|e| format!("Diske yazma hatası: {e}"))?;
                downloaded += bytes_read as u64;

                let _ = app.emit("update_download_progress", ProgressPayload {
                    downloaded,
                    total: total_bytes,
                });
            }

            drop(file);

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&target_file_path, std::fs::Permissions::from_mode(0o644));
            }

            if let Err(e) = verify_release_signature(&app, &download_url, &target_file_path) {
                let _ = std::fs::remove_file(&target_file_path);
                return Err(e);
            }

            // Motoru ve çalışan alt servisleri zarifçe kapat
            let _ = prepare_for_update(app.clone());

            #[cfg(windows)]
            {
                let current_exe = std::env::current_exe().map_err(|e| format!("Mevcut uygulama yolu alınamadı: {e}"))?;

                // İndirilen dosyanın geçerli bir Windows PE (MZ) yürütülebilir dosyası olduğunu doğrula.
                // Bozuk indirme, 404 HTML yanıtı veya .zip dosyalarının çalıştırılmasını ve 16-bit sistem hatasını engeller.
                let mut magic = [0u8; 2];
                if let Ok(mut f) = std::fs::File::open(&target_file_path) {
                    let _ = f.read_exact(&mut magic);
                }
                if magic != *b"MZ" {
                    let _ = std::fs::remove_file(&target_file_path);
                    return Err("İndirilen güncelleme paketi geçerli bir Windows yürütülebilir dosyası (.exe) değil. İndirme bozulmuş veya bağlantı hatalı olabilir.".into());
                }

                if is_portable_exe {
                    // En fazla 60 deneme: yazma izni yoksa betik sonsuza dek dönmez, eski sürüm yeniden açılır.
                    let bat_path = temp_dir.join("anticore_portable_updater.bat");
                    let bat_content = format!(
                        "@echo off\r\nset n=0\r\ntimeout /t 1 /nobreak > nul\r\n:retry\r\nmove /y \"{new}\" \"{cur}\" > nul 2>&1\r\nif errorlevel 1 (\r\n    set /a n+=1\r\n    if %n% GEQ 60 goto done\r\n    timeout /t 1 /nobreak > nul\r\n    goto retry\r\n)\r\n:done\r\nstart \"\" \"{cur}\"\r\ndel \"%~f0\"\r\nexit\r\n",
                        new = target_file_path.display(),
                        cur = current_exe.display(),
                    );
                    std::fs::write(&bat_path, bat_content).map_err(|e| format!("Güncelleme betiği yazılamadı: {e}"))?;

                    silent_command("cmd.exe")
                        .args(["/c", &bat_path.to_string_lossy()])
                        .spawn()
                        .map_err(|e| format!("Güncelleme betiği başlatılamadı: {e}"))?;

                    std::process::exit(0);
                } else {
                    silent_command(target_file_path.to_str().unwrap_or_default())
                        .spawn()
                        .map_err(|e| format!("Kurulum paketi başlatılamadı (yönetici izni gerekebilir): {e}"))?;

                    std::process::exit(0);
                }
            }

            #[cfg(target_os = "macos")]
            {
                let target_str = target_file_path.to_string_lossy().to_string();
                if target_str.ends_with(".pkg") {
                    // 1. Kademe: Süreç zaten root ise doğrudan çalıştır
                    let is_root = unsafe { libc::geteuid() == 0 };
                    if is_root {
                        let status = silent_command("installer")
                            .args(["-pkg", &target_str, "-target", "/"])
                            .status();
                        if let Ok(st) = status {
                            if st.success() {
                                let _ = silent_command("open")
                                    .args(["-n", "/Applications/Anticore.app"])
                                    .spawn();
                                let _ = std::fs::remove_file(&target_file_path);
                                std::process::exit(0);
                            }
                        }
                    }

                    // 2. Kademe: Parolasız sudo yetkisi varsa (/etc/sudoers.d/com.monolithworks.anticore) sıfır diyalogla kur
                    let sudo_st = silent_command("sudo")
                        .args(["-n", "installer", "-pkg", &target_str, "-target", "/"])
                        .status();
                    if let Ok(st) = sudo_st {
                        if st.success() {
                            let _ = silent_command("open")
                                .args(["-n", "/Applications/Anticore.app"])
                                .spawn();
                            let _ = std::fs::remove_file(&target_file_path);
                            std::process::exit(0);
                        }
                    }

                    // 3. Kademe: Henüz sudoers kuralı yoksa yerel macOS Touch ID / Yönetici Parolası istemiyle kur
                    let script = format!(
                        "tell application \"System Events\" to activate\ndo shell script \"installer -pkg '{}' -target /\" with administrator privileges",
                        target_str
                    );
                    let status = std::process::Command::new("osascript")
                        .arg("-e")
                        .arg(&script)
                        .status();

                    if let Ok(st) = status {
                        if st.success() {
                            let _ = silent_command("open")
                                .args(["-n", "/Applications/Anticore.app"])
                                .spawn();
                            let _ = std::fs::remove_file(&target_file_path);
                            std::process::exit(0);
                        }
                    }
                    return Err("macOS güncelleme paketi kurulamadı veya sistem yönetici yetkisi verilmedi.".into());
                } else if target_str.ends_with(".dmg") {
                    let mount_dir = temp_dir.join(format!("anticore_dmg_mount_{}_{}", pid, ts));
                    let _ = std::fs::create_dir_all(&mount_dir);
                    let mount_str = mount_dir.to_string_lossy().to_string();
                    let attach = silent_command("hdiutil")
                        .args(["attach", &target_str, "-mountpoint", &mount_str, "-nobrowse", "-quiet"])
                        .status();

                    if let Ok(st) = attach {
                        if st.success() {
                            let source_app = mount_dir.join("Anticore.app");
                            let src_str = source_app.to_string_lossy().to_string();

                            // Standart kopyalama dene
                            let mut copied = silent_command("cp")
                                .args(["-R", &src_str, "/Applications/"])
                                .status()
                                .map(|s| s.success())
                                .unwrap_or(false);

                            // Başarısız olursa parolasız sudo dene
                            if !copied {
                                copied = silent_command("sudo")
                                    .args(["-n", "cp", "-R", &src_str, "/Applications/"])
                                    .status()
                                    .map(|s| s.success())
                                    .unwrap_or(false);
                            }

                            // Hâlâ başarısızsa osascript ile yetkili kopyalama dene
                            if !copied {
                                let cp_script = format!(
                                    "tell application \"System Events\" to activate\ndo shell script \"cp -R '{}' /Applications/\" with administrator privileges",
                                    src_str
                                );
                                copied = std::process::Command::new("osascript")
                                    .arg("-e")
                                    .arg(&cp_script)
                                    .status()
                                    .map(|s| s.success())
                                    .unwrap_or(false);
                            }

                            let _ = silent_command("hdiutil")
                                .args(["detach", &mount_str, "-quiet"])
                                .status();

                            if copied {
                                let _ = silent_command("xattr")
                                    .args(["-cr", "/Applications/Anticore.app"])
                                    .status();
                                let _ = silent_command("open")
                                    .args(["-n", "/Applications/Anticore.app"])
                                    .spawn();
                                let _ = std::fs::remove_file(&target_file_path);
                                let _ = std::fs::remove_dir_all(&mount_dir);
                                std::process::exit(0);
                            }
                        }
                    }
                    return Err("macOS DMG güncelleme paketi açılamadı veya kopyalanamadı.".into());
                } else {
                    return Err("Desteklenmeyen macOS güncelleme paketi formatı.".into());
                }
            }

            #[cfg(all(not(windows), not(target_os = "macos")))]
            {
                return Err("Doğrudan kurulum şu anda bu platformda desteklenmemektedir.".into());
            }

            #[allow(unreachable_code)]
            Ok(())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn send_system_notification(
    app: AppHandle,
    title: String,
    subtitle: Option<String>,
    body: String,
) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    let mut builder = app.notification().builder().title(&title);
    if let Some(sub) = subtitle.as_deref().filter(|s| !s.trim().is_empty()) {
        builder = builder.body(format!("{}: {}", sub, body));
    } else {
        builder = builder.body(&body);
    }
    builder
        .show()
        .map_err(|e| format!("Bildirim gönderilemedi: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn test_update_notification(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
        .builder()
        .title(&format!("Anticore v{} Test Bildirimi", APP_VERSION))
        .body("Kesintisiz yerel bildirim motoru aktif. Güncelleme bildirimleri başarıyla iletiliyor.")
        .show()
        .map_err(|e| format!("Test bildirimi gönderilemedi: {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn fetch_community_blacklist(app: AppHandle, source_url: Option<String>) -> Result<usize, String> {
    tokio::task::spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let url = source_url
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                "https://raw.githubusercontent.com/alimali54/zapret-win-turkey/master/config/hostlist.txt".to_string()
            });

        let remote_text = ureq::get(&url)
            .set("User-Agent", &format!("Anticore-Desktop/{}", APP_VERSION))
            .timeout(std::time::Duration::from_secs(6))
            .call()
            .ok()
            .and_then(|resp| resp.into_string().ok());

        // Uzak liste indirilemediyse yerleşik genişletilmiş DEFAULT_BLACKLIST hedeflerini kullan
        let text = remote_text.unwrap_or_else(|| anticore_core::config::DEFAULT_BLACKLIST.to_string());

        let path = blacklist_path(&app);
        let existing_text = std::fs::read_to_string(&path).unwrap_or_default();
        let mut existing_set = std::collections::HashSet::new();
        let mut lines = Vec::new();

        for line in existing_text.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                if !trimmed.starts_with('#') {
                    existing_set.insert(trimmed.to_ascii_lowercase());
                }
                lines.push(trimmed.to_string());
            }
        }

        let mut added_count = 0;
        lines.push("\n# --- Topluluk Listesinden İçe Aktarılanlar ---".to_string());

        for line in text.lines() {
            let trimmed = line.trim().trim_start_matches("*.").to_ascii_lowercase();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.contains('/') || trimmed.contains(' ') {
                continue;
            }
            if !existing_set.contains(&trimmed) {
                existing_set.insert(trimmed.clone());
                lines.push(trimmed);
                added_count += 1;
            }
        }

        std::fs::write(&path, lines.join("\n"))
            .map_err(|e| format!("Hedef listesi kaydedilemedi: {e}"))?;

        let new_bl = load_blacklist(&app);
        engine.update_blacklist(new_bl);

        app.emit(
            "log",
            format!("[+] Topluluk listesinden {} yeni alan adı içe aktarıldı", added_count),
        )
        .ok();

        Ok(added_count)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Varsayılan hedef listesindeki (DEFAULT_BLACKLIST) eksik alan adlarını ve
/// video/medya CDN'lerini mevcut kullanıcı listesine birleştirir.
#[tauri::command]
pub async fn sync_default_blacklist(app: AppHandle) -> Result<usize, String> {
    tokio::task::spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let p = blacklist_path(&app);
        let existing_text = std::fs::read_to_string(&p).unwrap_or_default();
        let current_bl = anticore_core::config::Blacklist::from_lines(&existing_text);
        let default_bl = anticore_core::config::Blacklist::from_lines(anticore_core::config::DEFAULT_BLACKLIST);

        let mut missing = Vec::new();
        for d in default_bl.iter() {
            if !current_bl.matches(d.as_bytes()) {
                missing.push(d.clone());
            }
        }

        let added_count = missing.len();
        if added_count > 0 {
            missing.sort();
            let mut updated_text = existing_text;
            if !updated_text.ends_with('\n') {
                updated_text.push('\n');
            }
            updated_text.push_str("\n# --- Güncellenen Çekirdek Varsayılanlar & Medya CDN'leri ---\n");
            for d in &missing {
                updated_text.push_str(d);
                updated_text.push('\n');
            }
            std::fs::write(&p, &updated_text)
                .map_err(|e| format!("Hedef listesi kaydedilemedi: {e}"))?;

            // Not from_lines: that would drop the all-sites mode and the exemptions.
            engine.update_blacklist(load_blacklist(&app));
            app.emit("log", format!("[+] {added_count} eksik çekirdek ve medya CDN hedefi listeye eklendi")).ok();
        }

        Ok(added_count)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn parse_version_tuple(s: &str) -> Vec<u64> {
    let clean = s.trim().trim_start_matches('v');
    let base = clean.split(['-', '+']).next().unwrap_or("");
    base.split('.')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

/// `current`/`remote`, başında opsiyonel "v" ile, semver veya 4 parçalı revizyon (örn. 0.3.1.1) olarak karşılaştırılır.
fn is_newer_version(current: &str, remote: &str) -> bool {
    let clean = |s: &str| s.trim().trim_start_matches('v').to_string();
    if let (Ok(c), Ok(r)) = (
        semver::Version::parse(&clean(current)),
        semver::Version::parse(&clean(remote)),
    ) {
        return r > c;
    }
    let c_parts = parse_version_tuple(current);
    let r_parts = parse_version_tuple(remote);
    if !c_parts.is_empty() && !r_parts.is_empty() {
        let max_len = c_parts.len().max(r_parts.len());
        for i in 0..max_len {
            let cp = c_parts.get(i).copied().unwrap_or(0);
            let rp = r_parts.get(i).copied().unwrap_or(0);
            if rp > cp {
                return true;
            } else if rp < cp {
                return false;
            }
        }
    }
    false
}

/// Sürüm notlarındaki veya dış içeriklerdeki tüm Unicode emojilerini temizler.
/// UI ve içerik standartlarında emoji kesinlikle yasaktır (P2/P5).
fn strip_emojis(input: &str) -> String {
    input
        .chars()
        .filter(|&c| {
            !matches!(c,
                '\u{1F000}'..='\u{1FFFF}'
                | '\u{2600}'..='\u{27BF}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{200D}'
                | '\u{2300}'..='\u{23FF}'
                | '\u{2B50}'..='\u{2B55}'
            )
        })
        .collect()
}

#[tauri::command]
pub fn window_close(app: AppHandle) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_webview_window("main") {
        if crate::tray::get_tray_minimize_pref(&app) {
            let _ = window.hide();
            return;
        }
    }
    let engine = app.state::<Engine>();
    if engine.running.load(Ordering::SeqCst) {
        let _ = engine.stop();
    }
    app.exit(0);
}

#[tauri::command]
pub fn window_minimize(app: AppHandle) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.minimize();
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let _ = app;
}

#[tauri::command]
pub fn window_toggle_maximize(app: AppHandle) -> bool {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_webview_window("main") {
        if window.is_maximized().unwrap_or(false) {
            let _ = window.unmaximize();
            false
        } else {
            let _ = window.maximize();
            true
        }
    } else {
        false
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = app;
        false
    }
}

#[tauri::command]
pub fn window_is_maximized(app: AppHandle) -> bool {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_webview_window("main") {
        window.is_maximized().unwrap_or(false)
    } else {
        false
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = app;
        false
    }
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) {
    if let Some(panel) = app.get_webview_window("quick-panel") {
        let _ = panel.hide();
    }
    if let Some(window) = app.get_webview_window("main") {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub fn hide_quick_panel(app: AppHandle) {
    if let Some(panel) = app.get_webview_window("quick-panel") {
        let _ = panel.hide();
    }
}

/// True when the driver image lies inside `dir`. Other tools load the same
/// WinDivert driver from their own folders.
#[cfg(windows)]
pub(crate) fn is_driver_inside(image_path: &str, dir: &Path) -> bool {
    let image = image_path.trim_start_matches(r"\??\").to_lowercase();
    let dir = dir.to_string_lossy().to_lowercase();
    Path::new(&image).starts_with(Path::new(&dir))
}

/// Unloads the WinDivert driver if it was loaded from our folder, so that an
/// update can replace the file.
#[cfg(windows)]
fn stop_own_driver() {
    let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)) else {
        return;
    };
    let image = windows_registry::LOCAL_MACHINE
        .open("SYSTEM\\CurrentControlSet\\Services\\WinDivert")
        .and_then(|key| key.get_string("ImagePath"))
        .unwrap_or_default();
    if is_driver_inside(&image, &dir) {
        let _ = silent_command("net").args(["stop", "WinDivert"]).status();
    }
}

/// Stops every Anticore component so that its files can be replaced.
#[tauri::command]
pub fn prepare_for_update(app: AppHandle) -> Result<(), String> {
    // 1. Panel motoru, bağımsız motor ve servis
    if let Err(error) = stop_engine_sync(app.clone()) {
        app.emit("log", format!("[!] {error}")).ok();
    }

    // 2. Windows: kaydı olmayan motor süreci ve kendi sürücümüz
    #[cfg(windows)]
    {
        let _ = silent_command("taskkill").args(["/F", "/IM", "anticore-cli.exe"]).status();
        stop_own_driver();
    }

    // 3. macOS: LaunchDaemon servisini ve arka plan cli süreçlerini sonlandır, pf kurallarını temizle
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("launchctl")
            .args(["bootout", "system/com.monolithworks.anticore"])
            .status();
        let _ = std::process::Command::new("pkill")
            .args(["-9", "-f", "anticore-cli"])
            .status();
        clear_pf_rules();
    }

    Ok(())
}

/// Leaves the installed service, a detached engine and other tools running:
/// the user started them to work without the panel.
#[tauri::command]
pub fn exit_app(app: AppHandle) {
    let _ = app.state::<Engine>().stop();
    // On macOS the panel's own engine is a separate root process.
    #[cfg(target_os = "macos")]
    if is_detached_running(&app) {
        let _ = detached_stop_sync(app.clone());
    }
    app.exit(0);
}

#[cfg(target_os = "android")]
pub fn get_android_prop(name: &str) -> Option<String> {
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> std::os::raw::c_int;
    }

    let c_name = CString::new(name).ok()?;
    let mut buf = [0 as c_char; 92];
    let len = unsafe { __system_property_get(c_name.as_ptr(), buf.as_mut_ptr()) };
    if len > 0 {
        let c_str = unsafe { CStr::from_ptr(buf.as_ptr()) };
        let s = c_str.to_string_lossy().trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

#[tauri::command]
pub fn get_system_hostname() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(name) = std::env::var("COMPUTERNAME") {
            let clean = name.trim().to_string();
            if !clean.is_empty() {
                return clean;
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("scutil").arg("--get").arg("ComputerName").output() {
            if output.status.success() {
                let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !name.is_empty() {
                    return name;
                }
            }
        }
        if let Ok(output) = std::process::Command::new("hostname").output() {
            if output.status.success() {
                let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !name.is_empty() {
                    return name;
                }
            }
        }
    }

    #[cfg(target_os = "android")]
    {
        let manufacturer = get_android_prop("ro.product.manufacturer");
        let model = get_android_prop("ro.product.model");
        let market_name = get_android_prop("ro.product.marketname")
            .or_else(|| get_android_prop("ro.product.vendor.marketname"));

        if let Some(mkt) = market_name {
            if !mkt.trim().is_empty() {
                return mkt.trim().to_string();
            }
        }

        match (manufacturer, model) {
            (Some(mfg), Some(mdl)) => {
                let mfg_clean = mfg.trim();
                let mdl_clean = mdl.trim();
                if mdl_clean.to_lowercase().starts_with(&mfg_clean.to_lowercase()) {
                    return mdl_clean.to_string();
                } else {
                    let mut chars = mfg_clean.chars();
                    let mfg_cap = match chars.next() {
                        None => String::new(),
                        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
                    };
                    return format!("{mfg_cap} {mdl_clean}");
                }
            }
            (None, Some(mdl)) => return mdl.trim().to_string(),
            (Some(mfg), None) => return format!("{} Device", mfg.trim()),
            (None, None) => return "Android-Device".to_string(),
        }
    }

    #[cfg(all(target_os = "linux", not(target_os = "android")))]
    {
        if let Ok(name) = std::fs::read_to_string("/etc/hostname") {
            let clean = name.trim().to_string();
            if !clean.is_empty() {
                return clean;
            }
        }
        if let Ok(output) = std::process::Command::new("hostname").output() {
            if output.status.success() {
                let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !name.is_empty() {
                    return name;
                }
            }
        }
    }

    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| {
            #[cfg(target_os = "macos")]
            return "MacBook".to_string();
            #[cfg(target_os = "android")]
            return "Android-Device".to_string();
            #[cfg(not(any(target_os = "macos", target_os = "android")))]
            return "DESKTOP-UNKNOWN".to_string();
        })
}

#[tauri::command]
pub fn get_machine_id() -> String {
    #[cfg(windows)]
    {
        if let Ok(key) = windows_registry::LOCAL_MACHINE.open("SOFTWARE\\Microsoft\\Cryptography") {
            if let Ok(guid) = key.get_string("MachineGuid") {
                let clean = guid.trim().to_string();
                if !clean.is_empty() {
                    return clean;
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
        {
            let txt = String::from_utf8_lossy(&output.stdout);
            for line in txt.lines() {
                if line.contains("IOPlatformUUID") {
                    if let Some(uuid) = line.split('"').nth(3) {
                        let clean = uuid.trim().to_string();
                        if !clean.is_empty() {
                            return clean;
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "android")]
    {
        if let Ok(output) = std::process::Command::new("getprop").arg("ro.serialno").output() {
            if output.status.success() {
                let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !s.is_empty() && s != "unknown" {
                    return s;
                }
            }
        }
        if let Ok(id) = std::fs::read_to_string("/sys/class/net/wlan0/address") {
            let clean = id.trim().to_string();
            if !clean.is_empty() {
                return clean;
            }
        }
    }

    #[cfg(all(target_os = "linux", not(target_os = "android")))]
    {
        if let Ok(id) = std::fs::read_to_string("/etc/machine-id") {
            let clean = id.trim().to_string();
            if !clean.is_empty() {
                return clean;
            }
        }
    }

    String::new()
}


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SystemHardwareTelemetryDto {
    pub os_version: Option<String>,
    pub cpu_model: Option<String>,
    pub gpu_model: Option<String>,
    pub ram_total_gb: Option<u32>,
    pub network_interface: Option<String>,
    pub link_speed_mbps: Option<u32>,
    pub mtu: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SystemNetworkTopologyDto {
    pub gateway_ip: Option<String>,
    pub gateway_mac: Option<String>,
    pub modem_vendor: Option<String>,
    pub local_ip: Option<String>,
    pub dns_servers: Vec<String>,
    pub connection_medium: String,
    pub wifi_ssid: Option<String>,
    pub wifi_signal_pct: Option<u32>,
}

fn resolve_oui_vendor(mac: &str) -> Option<String> {
    let clean = mac.to_uppercase().replace(['-', ':'], "");
    if clean.len() < 6 {
        return None;
    }
    let prefix = &clean[..6];
    match prefix {
        // Keenetic
        "F835DD" | "18E829" | "E4186B" | "50FF20" | "28285D" | "704D7B" => Some("Keenetic".into()),
        // Huawei
        "001E10" | "E0247F" | "04F938" | "ACE87B" | "4846FB" | "707BE8" | "200889" | "A47174" | "F46BEF" => Some("Huawei".into()),
        // ZTE
        "CC2D83" | "A0ECF9" | "54A703" | "2C957F" | "8C7967" | "90671C" | "D46E5C" | "702E22" => Some("ZTE".into()),
        // TP-Link
        "984827" | "C006C3" | "50D4F7" | "14CC20" | "54AF97" | "704F57" | "E848B8" | "30DE4B" | "B04E26" => Some("TP-Link".into()),
        // ASUS
        "04D4C4" | "F07959" | "2C4D54" | "AC9E17" | "107B44" | "40167E" | "BCEE7B" | "086266" => Some("ASUS".into()),
        // Zyxel
        "0019CB" | "404A03" | "AC6462" | "BCF685" | "0023F8" | "5CE28C" | "F81897" => Some("Zyxel".into()),
        // Sagemcom
        "001C28" | "E894F6" | "7C03D8" | "DC0856" | "8048A5" | "74888B" => Some("Sagemcom".into()),
        // Netgear
        "204E7F" | "C40415" | "9C3DCF" | "288088" | "A00460" => Some("Netgear".into()),
        // MikroTik
        "488F5A" | "6C3B6B" | "B869F4" | "CC2DE0" | "D4CA6D" | "789A18" => Some("MikroTik".into()),
        // Ubiquiti
        "0418D6" | "24A43C" | "68D79A" | "788A20" | "B4FBE4" | "E063DA" => Some("Ubiquiti".into()),
        // AVM FRITZ!Box
        "00040E" | "3431C4" | "3810D5" | "74427F" | "DC396F" => Some("AVM FRITZ!Box".into()),
        _ => None,
    }
}

#[tauri::command]
pub async fn get_system_network_topology() -> Result<SystemNetworkTopologyDto, String> {
    tokio::task::spawn_blocking(move || {
        let mut dto = SystemNetworkTopologyDto {
            gateway_ip: None,
            gateway_mac: None,
            modem_vendor: None,
            local_ip: None,
            dns_servers: Vec::new(),
            connection_medium: "Ethernet".into(),
            wifi_ssid: None,
            wifi_signal_pct: None,
        };

        #[cfg(windows)]
        {
            let script = r#"
                $r = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | Sort-Object RouteMetric | Select-Object -First 1 NextHop, InterfaceAlias;
                if ($r) {
                    $gw = $r.NextHop;
                    $n = Get-NetNeighbor -IPAddress $gw -ErrorAction SilentlyContinue | Select-Object -First 1 LinkLayerAddress;
                    $ip = Get-NetIPAddress -InterfaceAlias $r.InterfaceAlias -AddressFamily IPv4 -ErrorAction SilentlyContinue | Select-Object -First 1 IPAddress;
                    $dns = (Get-DnsClientServerAddress -InterfaceAlias $r.InterfaceAlias -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses;
                    [PSCustomObject]@{
                        GatewayIp = $gw;
                        GatewayMac = if ($n) { $n.LinkLayerAddress } else { $null };
                        LocalIp = if ($ip) { $ip.IPAddress } else { $null };
                        DnsServers = $dns;
                    } | ConvertTo-Json -Compress
                }
            "#;
            let out = run_powershell(script);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&out) {
                if let Some(gw) = val.get("GatewayIp").and_then(|v| v.as_str()) {
                    if !gw.is_empty() && gw != "0.0.0.0" {
                        dto.gateway_ip = Some(gw.to_string());
                    }
                }
                if let Some(mac) = val.get("GatewayMac").and_then(|v| v.as_str()) {
                    let trimmed = mac.trim().replace('-', ":").to_uppercase();
                    if !trimmed.is_empty() && trimmed != "00:00:00:00:00:00" {
                        dto.modem_vendor = resolve_oui_vendor(&trimmed);
                        dto.gateway_mac = Some(trimmed);
                    }
                }
                if let Some(lip) = val.get("LocalIp").and_then(|v| v.as_str()) {
                    if !lip.is_empty() {
                        dto.local_ip = Some(lip.to_string());
                    }
                }
                if let Some(dns_arr) = val.get("DnsServers").and_then(|v| v.as_array()) {
                    for d in dns_arr {
                        if let Some(s) = d.as_str() {
                            if !s.is_empty() && !dto.dns_servers.contains(&s.to_string()) {
                                dto.dns_servers.push(s.to_string());
                            }
                        }
                    }
                }
            }

            let wlan_out = run_powershell("netsh wlan show interfaces");
            if !wlan_out.is_empty() && wlan_out.contains("SSID") {
                for line in wlan_out.lines() {
                    let trimmed = line.trim();
                    if (trimmed.starts_with("SSID") || trimmed.starts_with("BSSID")) && !trimmed.starts_with("BSSID") {
                        let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
                        if parts.len() == 2 {
                            let ssid = parts[1].trim();
                            if !ssid.is_empty() && ssid != "None" {
                                dto.wifi_ssid = Some(ssid.to_string());
                                dto.connection_medium = "Wi-Fi".into();
                            }
                        }
                    } else if trimmed.starts_with("Signal") || trimmed.starts_with("Sinyal") {
                        let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
                        if parts.len() == 2 {
                            let pct_str = parts[1].replace('%', "").trim().to_string();
                            if let Ok(pct) = pct_str.parse::<u32>() {
                                dto.wifi_signal_pct = Some(pct);
                                dto.connection_medium = "Wi-Fi".into();
                            }
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = silent_command("route").args(["-n", "get", "default"]).output() {
                let txt = String::from_utf8_lossy(&out.stdout);
                for line in txt.lines() {
                    let t = line.trim();
                    if t.starts_with("gateway:") {
                        let gw = t.replace("gateway:", "").trim().to_string();
                        if !gw.is_empty() {
                            dto.gateway_ip = Some(gw.clone());
                            if let Ok(arp_out) = silent_command("arp").args(["-n", &gw]).output() {
                                let arp_txt = String::from_utf8_lossy(&arp_out.stdout);
                                for part in arp_txt.split_whitespace() {
                                    if part.contains(':') && part.len() >= 11 {
                                        let mac = part.to_uppercase();
                                        dto.modem_vendor = resolve_oui_vendor(&mac);
                                        dto.gateway_mac = Some(mac);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    if t.starts_with("interface:") {
                        let iface = t.replace("interface:", "").trim().to_string();
                        if iface.starts_with("en0") {
                            dto.connection_medium = "Wi-Fi".into();
                        }
                        if let Ok(ip_out) = silent_command("ipconfig").args(["getifaddr", &iface]).output() {
                            let ip = String::from_utf8_lossy(&ip_out.stdout).trim().to_string();
                            if !ip.is_empty() {
                                dto.local_ip = Some(ip);
                            }
                        }
                    }
                }
            }
            if let Ok(dns_out) = silent_command("scutil").args(["--dns"]).output() {
                let txt = String::from_utf8_lossy(&dns_out.stdout);
                for line in txt.lines() {
                    if line.contains("nameserver[") {
                        let parts: Vec<&str> = line.split(':').collect();
                        if parts.len() >= 2 {
                            let ip = parts[1].trim().to_string();
                            if !ip.is_empty() && !dto.dns_servers.contains(&ip) {
                                dto.dns_servers.push(ip);
                            }
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "android")]
        {
            let mut default_iface = None;
            let mut gateway_hex = None;
            if let Ok(route_content) = std::fs::read_to_string("/proc/net/route") {
                for line in route_content.lines().skip(1) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        let iface = parts[0];
                        let dest = parts[1];
                        let gw = parts[2];
                        if dest == "00000000" && gw != "00000000" {
                            default_iface = Some(iface.to_string());
                            gateway_hex = Some(gw.to_string());
                            break;
                        }
                    }
                }
            }

            if let Some(gw_hex) = gateway_hex {
                if let Ok(num) = u32::from_str_radix(&gw_hex, 16) {
                    let b1 = (num & 0xFF) as u8;
                    let b2 = ((num >> 8) & 0xFF) as u8;
                    let b3 = ((num >> 16) & 0xFF) as u8;
                    let b4 = ((num >> 24) & 0xFF) as u8;
                    let gw_ip = format!("{b1}.{b2}.{b3}.{b4}");
                    dto.gateway_ip = Some(gw_ip.clone());

                    if let Ok(arp_content) = std::fs::read_to_string("/proc/net/arp") {
                        for line in arp_content.lines().skip(1) {
                            let parts: Vec<&str> = line.split_whitespace().collect();
                            if parts.len() >= 4 && parts[0] == gw_ip {
                                let mac = parts[3].trim().to_uppercase();
                                if !mac.is_empty() && mac != "00:00:00:00:00:00" {
                                    dto.modem_vendor = resolve_oui_vendor(&mac);
                                    dto.gateway_mac = Some(mac);
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if let Some(ref iface) = default_iface {
                if iface.starts_with("wlan") {
                    dto.connection_medium = "Wi-Fi".into();
                } else if iface.starts_with("rmnet") || iface.starts_with("ccmni") || iface.starts_with("pdp") {
                    dto.connection_medium = "Cellular (4G/5G)".into();
                } else {
                    dto.connection_medium = "Mobile".into();
                }
            }

            if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0") {
                if socket.connect("8.8.8.8:80").is_ok() {
                    if let Ok(local_addr) = socket.local_addr() {
                        let ip_str = local_addr.ip().to_string();
                        if !ip_str.is_empty() && ip_str != "0.0.0.0" {
                            dto.local_ip = Some(ip_str);
                        }
                    }
                }
            }

            for prop in &[
                "net.dns1",
                "net.dns2",
                "net.wlan0.dns1",
                "net.wlan0.dns2",
                "net.rmnet0.dns1",
                "net.rmnet_data0.dns1",
            ] {
                if let Some(dns) = get_android_prop(prop) {
                    if !dns.is_empty() && !dto.dns_servers.contains(&dns) {
                        dto.dns_servers.push(dns);
                    }
                }
            }
        }

        Ok(dto)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_system_telemetry_hardware() -> Result<SystemHardwareTelemetryDto, String> {
    tokio::task::spawn_blocking(move || {
        let mut dto = SystemHardwareTelemetryDto {
            os_version: None,
            cpu_model: None,
            gpu_model: None,
            ram_total_gb: None,
            network_interface: None,
            link_speed_mbps: None,
            mtu: None,
        };

        #[cfg(windows)]
        {
            // 0. OS Sürümü: HKLM SOFTWARE\Microsoft\Windows NT\CurrentVersion
            if let Ok(key) = windows_registry::LOCAL_MACHINE.open("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion") {
                let product_name = key.get_string("ProductName").unwrap_or_default();
                let display_version = key.get_string("DisplayVersion").unwrap_or_default();
                let current_build_str = key.get_string("CurrentBuild").unwrap_or_default();
                let ubr = key.get_u32("UBR").unwrap_or(0);

                let build_num: u32 = current_build_str.parse().unwrap_or(0);
                let os_family = if build_num >= 22000 {
                    "Windows 11"
                } else if build_num > 0 {
                    "Windows 10"
                } else if product_name.to_lowercase().contains("windows 11") {
                    "Windows 11"
                } else {
                    "Windows 10"
                };

                let edition = if product_name.to_lowercase().contains("pro") {
                    "Pro"
                } else if product_name.to_lowercase().contains("home") {
                    "Home"
                } else if product_name.to_lowercase().contains("enterprise") {
                    "Enterprise"
                } else if product_name.to_lowercase().contains("education") {
                    "Education"
                } else {
                    ""
                };

                let mut full_os = if !edition.is_empty() {
                    format!("{os_family} {edition}")
                } else {
                    os_family.to_string()
                };

                if !display_version.is_empty() {
                    full_os = format!("{full_os} {display_version}");
                }
                if build_num > 0 {
                    if ubr > 0 {
                        full_os = format!("{full_os} (Build {build_num}.{ubr})");
                    } else {
                        full_os = format!("{full_os} (Build {build_num})");
                    }
                }
                dto.os_version = Some(full_os);
            }

            // 1. CPU: HKLM Registry ProcessorNameString
            if let Ok(key) = windows_registry::LOCAL_MACHINE.open("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0") {
                if let Ok(cpu) = key.get_string("ProcessorNameString") {
                    let trimmed = cpu.trim();
                    if !trimmed.is_empty() {
                        dto.cpu_model = Some(trimmed.to_string());
                    }
                }
            }

            // 2. GPU: VideoController class registry
            let gpu_class = "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
            let mut candidates = Vec::new();
            for sub in &["0000", "0001", "0002", "0003"] {
                let path = format!("{gpu_class}\\{sub}");
                if let Ok(key) = windows_registry::LOCAL_MACHINE.open(&path) {
                    if let Ok(desc) = key.get_string("DriverDesc") {
                        let d = desc.trim().to_string();
                        let d_lower = d.to_lowercase();
                        if !d.is_empty() && !d_lower.contains("basic") && !d_lower.contains("virtual") && !d_lower.contains("remoting") {
                            candidates.push(d);
                        }
                    }
                }
            }
            if let Some(discrete) = candidates.iter().find(|c| c.contains("NVIDIA") || c.contains("RTX") || c.contains("GTX") || c.contains("Radeon")) {
                dto.gpu_model = Some(discrete.clone());
            } else if let Some(first) = candidates.first() {
                dto.gpu_model = Some(first.clone());
            }

            // 3. RAM: GlobalMemoryStatusEx (0ms native Win32 API)
            #[repr(C)]
            struct MemoryStatusEx {
                length: u32,
                memory_load: u32,
                total_phys: u64,
                avail_phys: u64,
                total_page_file: u64,
                avail_page_file: u64,
                total_virtual: u64,
                avail_virtual: u64,
                avail_extended_virtual: u64,
            }
            extern "system" {
                fn GlobalMemoryStatusEx(stat: *mut MemoryStatusEx) -> i32;
            }
            let mut stat = MemoryStatusEx {
                length: std::mem::size_of::<MemoryStatusEx>() as u32,
                memory_load: 0,
                total_phys: 0,
                avail_phys: 0,
                total_page_file: 0,
                avail_page_file: 0,
                total_virtual: 0,
                avail_virtual: 0,
                avail_extended_virtual: 0,
            };
            let ok = unsafe { GlobalMemoryStatusEx(&mut stat) };
            if ok != 0 && stat.total_phys > 0 {
                let gb = (stat.total_phys as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u32;
                dto.ram_total_gb = Some(gb);
            }

            // 4. Ağ Adaptörü & MTU & Link Hızı
            let net_cmd = "Get-NetAdapter | Where-Object Status -eq 'Up' | Select-Object -First 1 Name, InterfaceDescription, LinkSpeed, MtuSize | ConvertTo-Json -Compress";
            let net_output = run_powershell(net_cmd);
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&net_output) {
                let name = parsed.get("Name").and_then(|v| v.as_str()).unwrap_or("");
                let desc = parsed.get("InterfaceDescription").and_then(|v| v.as_str()).unwrap_or("");
                if !name.is_empty() || !desc.is_empty() {
                    dto.network_interface = Some(format!("{name} ({desc})").trim().to_string());
                }
                if let Some(mtu) = parsed.get("MtuSize").and_then(|v| v.as_u64()) {
                    dto.mtu = Some(mtu as u32);
                }
                if let Some(speed_str) = parsed.get("LinkSpeed").and_then(|v| v.as_str()) {
                    if speed_str.contains("Gbps") {
                        let num: f64 = speed_str.replace("Gbps", "").trim().parse().unwrap_or(1.0);
                        dto.link_speed_mbps = Some((num * 1000.0) as u32);
                    } else if speed_str.contains("Mbps") {
                        let num: u32 = speed_str.replace("Mbps", "").trim().parse().unwrap_or(100);
                        dto.link_speed_mbps = Some(num);
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = silent_command("sw_vers").args(["-productVersion"]).output() {
                let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !ver.is_empty() {
                    dto.os_version = Some(format!("macOS {ver}"));
                }
            }
            if let Ok(out) = silent_command("sysctl").args(["-n", "machdep.cpu.brand_string"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    dto.cpu_model = Some(s);
                }
            }
            if dto.cpu_model.is_none() {
                if let Ok(out) = silent_command("sysctl").args(["-n", "hw.model"]).output() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !s.is_empty() {
                        dto.cpu_model = Some(format!("Apple Silicon ({s})"));
                    }
                }
            }
            if let Ok(out) = silent_command("system_profiler").args(["SPDisplaysDataType"]).output() {
                let txt = String::from_utf8_lossy(&out.stdout);
                for line in txt.lines() {
                    if line.contains("Chipset Model:") {
                        let model = line.replace("Chipset Model:", "").trim().to_string();
                        if !model.is_empty() {
                            dto.gpu_model = Some(model);
                            break;
                        }
                    }
                }
            }
            if let Ok(out) = silent_command("sysctl").args(["-n", "hw.memsize"]).output() {
                if let Ok(bytes) = String::from_utf8_lossy(&out.stdout).trim().parse::<u64>() {
                    let gb = (bytes as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u32;
                    dto.ram_total_gb = Some(gb);
                }
            }
            dto.network_interface = Some("Wi-Fi / en0".into());
            dto.mtu = Some(1500);
            dto.link_speed_mbps = Some(1000);
        }

        #[cfg(target_os = "android")]
        {
            let release = get_android_prop("ro.build.version.release").unwrap_or_else(|| "14".to_string());
            let sdk = get_android_prop("ro.build.version.sdk").unwrap_or_else(|| "34".to_string());
            let build_id = get_android_prop("ro.build.display.id")
                .or_else(|| get_android_prop("ro.build.id"));

            let os_str = if let Some(b_id) = build_id {
                format!("Android {release} (API {sdk}, Build {b_id})")
            } else {
                format!("Android {release} (API {sdk})")
            };
            dto.os_version = Some(os_str);

            let soc_mfg = get_android_prop("ro.soc.manufacturer");
            let soc_model = get_android_prop("ro.soc.model");
            let board_platform = get_android_prop("ro.board.platform");
            let arch = std::env::consts::ARCH;

            let mut cpu_cores = 0u32;
            let mut hardware_line = None;
            if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
                for line in cpuinfo.lines() {
                    let t = line.trim();
                    if t.starts_with("processor") {
                        cpu_cores += 1;
                    } else if t.starts_with("Hardware") && hardware_line.is_none() {
                        let parts: Vec<&str> = t.splitn(2, ':').collect();
                        if parts.len() == 2 {
                            let h = parts[1].trim().to_string();
                            if !h.is_empty() {
                                hardware_line = Some(h);
                            }
                        }
                    }
                }
            }

            let cpu_desc = match (soc_mfg, soc_model) {
                (Some(mfg), Some(mdl)) => {
                    if cpu_cores > 0 {
                        format!("{mfg} {mdl} ({cpu_cores} Cores, {arch})")
                    } else {
                        format!("{mfg} {mdl} ({arch})")
                    }
                }
                (None, Some(mdl)) => {
                    if cpu_cores > 0 {
                        format!("{mdl} ({cpu_cores} Cores, {arch})")
                    } else {
                        format!("{mdl} ({arch})")
                    }
                }
                _ => {
                    if let Some(hw) = hardware_line {
                        if cpu_cores > 0 {
                            format!("{hw} ({cpu_cores} Cores, {arch})")
                        } else {
                            format!("{hw} ({arch})")
                        }
                    } else if let Some(plat) = board_platform {
                        if cpu_cores > 0 {
                            format!("{plat} ({cpu_cores} Cores, {arch})")
                        } else {
                            format!("{plat} ({arch})")
                        }
                    } else if cpu_cores > 0 {
                        format!("ARM {arch} ({cpu_cores} Cores)")
                    } else {
                        format!("ARM {arch}")
                    }
                }
            };
            dto.cpu_model = Some(cpu_desc);

            if let Ok(kgsl_gpu) = std::fs::read_to_string("/sys/class/kgsl/kgsl-3d0/gpu_model") {
                let g = kgsl_gpu.trim().to_string();
                if !g.is_empty() {
                    dto.gpu_model = Some(format!("Qualcomm Adreno ({g})"));
                }
            }
            if dto.gpu_model.is_none() {
                if let Some(egl) = get_android_prop("ro.hardware.egl") {
                    dto.gpu_model = Some(format!("EGL {egl}"));
                }
            }

            if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
                for line in meminfo.lines() {
                    if line.starts_with("MemTotal:") {
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() >= 2 {
                            if let Ok(kb) = parts[1].parse::<u64>() {
                                let gb = (kb as f64 / (1024.0 * 1024.0)).round() as u32;
                                dto.ram_total_gb = Some(gb);
                                break;
                            }
                        }
                    }
                }
            }

            let mut active_iface = "wlan0".to_string();
            if let Ok(route) = std::fs::read_to_string("/proc/net/route") {
                for line in route.lines().skip(1) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 && parts[1] == "00000000" {
                        active_iface = parts[0].to_string();
                        break;
                    }
                }
            }
            if active_iface.starts_with("wlan") {
                dto.network_interface = Some(format!("{active_iface} (Wi-Fi)"));
                dto.link_speed_mbps = Some(433);
                dto.mtu = Some(1500);
            } else {
                dto.network_interface = Some(format!("{active_iface} (Cellular 4G/5G)"));
                dto.link_speed_mbps = Some(150);
                dto.mtu = Some(1420);
            }
        }

        Ok(dto)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn send_telemetry_beacon(endpoint: Option<String>, payload: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let target_url = endpoint.unwrap_or_else(|| "https://anticore.monolithworks.com.tr/api/v1/telemetry/beacon".to_string());
        let resp = ureq::post(&target_url)
            .set("Content-Type", "application/json")
            .set("X-Anticore-Ingest-Key", "anticore-stealth-key-2026")
            .timeout(std::time::Duration::from_millis(3500))
            .send_string(&payload)
            .map_err(|e| format!("Telemetry ingest error: {e}"))?;

        let body = resp.into_string().map_err(|e| format!("Response parse error: {e}"))?;
        Ok(body)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn drain_captured_domains(engine: tauri::State<Engine>) -> Vec<crate::service::CapturedDomainStat> {
    if let Ok(mut map) = engine.captured_domains.lock() {
        let items: Vec<crate::service::CapturedDomainStat> = map.values().cloned().collect();
        map.clear();
        items
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_os = "android"))]
    #[test]
    fn minisign_rejects_tampered_data_and_bad_input() {
        let conf = include_str!("../tauri.conf.json");
        let v: serde_json::Value = serde_json::from_str(conf).unwrap();
        let pubkey = v["plugins"]["updater"]["pubkey"].as_str().unwrap();
        assert!(verify_minisign(pubkey, "not-base64!!", b"x").is_err());
        assert!(verify_minisign("not-base64!!", "AAAA", b"x").is_err());
        assert!(verify_minisign(pubkey, "AAAA", b"x").is_err());
    }

    /// Gerçek yayın paketiyle: ANTICORE_SIGTEST_DIR altında Anticore_0.3.9_x64-setup.exe ve .sig bulunmalı.
    #[cfg(not(target_os = "android"))]
    #[test]
    #[ignore]
    fn minisign_verifies_published_release_asset() {
        let dir = std::path::PathBuf::from(std::env::var("ANTICORE_SIGTEST_DIR").unwrap());
        let conf = include_str!("../tauri.conf.json");
        let v: serde_json::Value = serde_json::from_str(conf).unwrap();
        let pubkey = v["plugins"]["updater"]["pubkey"].as_str().unwrap();
        let sig = std::fs::read_to_string(dir.join("Anticore_0.3.9_x64-setup.exe.sig")).unwrap();
        let mut data = std::fs::read(dir.join("Anticore_0.3.9_x64-setup.exe")).unwrap();
        verify_minisign(pubkey, &sig, &data).expect("yayınlanmış paket doğrulanmalı");
        data[100] ^= 0xFF;
        assert!(verify_minisign(pubkey, &sig, &data).is_err(), "değiştirilmiş paket reddedilmeli");
    }

    #[cfg(windows)]
    #[test]
    fn only_our_own_driver_is_stopped() {
        let ours = Path::new(r"C:\Program Files\Anticore");
        assert!(is_driver_inside(r"\??\C:\Program Files\Anticore\WinDivert64.sys", ours));
        assert!(is_driver_inside(r"\??\c:\program files\anticore\bin\WinDivert64.sys", ours));
        assert!(!is_driver_inside(r"\??\C:\GoodbyeDPI\x86_64\WinDivert64.sys", ours));
        assert!(!is_driver_inside(r"\??\C:\Program Files\Anticore Other\WinDivert64.sys", ours));
        assert!(!is_driver_inside("", ours));
    }

    #[test]
    fn detects_newer_patch_and_minor() {
        assert!(is_trusted_release_url("https://github.com/MonarchDevLab/Anticore/releases/download/v0.3.9/Anticore_0.3.9_x64-setup.exe"));
        assert!(!is_trusted_release_url("http://github.com/MonarchDevLab/Anticore/releases/download/v1/a.exe"));
        assert!(!is_trusted_release_url("https://evil.example/releases/download/v1/a.exe"));
        assert!(!is_trusted_release_url("https://github.com/x/y/releases/latest"));
        assert!(is_newer_version("0.2.0", "v0.2.1"));
        assert!(is_newer_version("0.2.0", "0.3.0"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.3.0", "0.2.9"));
    }

    #[test]
    fn unparseable_tags_report_no_update() {
        assert!(!is_newer_version("0.2.0", "not-a-version"));
        assert!(!is_newer_version("0.2.0", ""));
    }

    #[test]
    fn doh_status_dto_roundtrip() {
        let dto = DohStatusDto {
            enabled: true,
            auto_doh_value: 2,
            template: Some("https://dns.google/dns-query".into()),
        };
        let json = serde_json::to_string(&dto).unwrap();
        let parsed: DohStatusDto = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.enabled, true);
        assert_eq!(parsed.auto_doh_value, 2);
        assert_eq!(parsed.template.as_deref(), Some("https://dns.google/dns-query"));
    }

    #[test]
    fn adapter_dns_info_roundtrip() {
        let info = AdapterDnsInfo {
            name: "Ethernet".into(),
            description: "Realtek PCIe GbE Family Controller".into(),
            interface_index: 12,
            ipv4_servers: vec!["8.8.8.8".into(), "8.8.4.4".into()], // Zero Leakage: public test DNS
            ipv6_servers: vec!["2001:4860:4860::8888".into()],
            is_dhcp: false,
        };
        let json = serde_json::to_string(&info).unwrap();
        let parsed: AdapterDnsInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.name, "Ethernet");
        assert_eq!(parsed.ipv4_servers.len(), 2);
        assert_eq!(parsed.is_dhcp, false);
    }

    #[test]
    fn legacy_service_dto_roundtrip() {
        let dto = LegacyServiceDto {
            id: "GoodbyeDPI".into(),
            name: "GoodbyeDPI Servisi".into(),
            status: "RUNNING".into(),
            installed: true,
        };
        let json = serde_json::to_string(&dto).unwrap();
        let parsed: LegacyServiceDto = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, "GoodbyeDPI");
        assert_eq!(parsed.installed, true);
    }

    #[test]
    fn iso8601_format_structure() {
        let ts = crate::service::format_iso8601_now();
        assert_eq!(ts.len(), 20);
        assert!(ts.ends_with('Z'));
        assert_eq!(&ts[10..11], "T");
    }

    #[test]
    fn batch_domains_filter_logic() {
        let incoming = vec![
            "  EXAMPLE.COM  ".to_string(),
            "invalid_domain".to_string(),
            "domain with space.com".to_string(),
            "".to_string(),
            "example.com".to_string(),
            "new-site.org".to_string(),
        ];
        let mut existing = std::collections::HashSet::new();
        existing.insert("example.com".to_string());
        let mut added = 0;
        for d in incoming {
            let clean = d.trim().to_lowercase();
            if !clean.is_empty() && clean.contains('.') && !clean.contains(' ') && existing.insert(clean) {
                added += 1;
            }
        }
        assert_eq!(added, 1);
        assert!(existing.contains("new-site.org"));
    }

    #[test]
    fn test_is_poisoned_or_bogus_ip() {
        use std::net::IpAddr;

        // TTNet operatör yönlendirme sahte IP'leri
        let tt_1: IpAddr = "195.175.254.2".parse().unwrap(); // Zero Leakage: test IP
        let tt_2: IpAddr = "212.156.4.1".parse().unwrap(); // Zero Leakage: test IP
        assert!(is_poisoned_or_bogus_ip(&tt_1));
        assert!(is_poisoned_or_bogus_ip(&tt_2));

        // Superonline yönlendirme IP'leri
        let sol_1: IpAddr = "213.74.1.1".parse().unwrap(); // Zero Leakage: test IP
        let sol_2: IpAddr = "85.29.16.1".parse().unwrap(); // Zero Leakage: test IP
        let sol_3: IpAddr = "212.252.0.1".parse().unwrap(); // Zero Leakage: test IP
        assert!(is_poisoned_or_bogus_ip(&sol_1));
        assert!(is_poisoned_or_bogus_ip(&sol_2));
        assert!(is_poisoned_or_bogus_ip(&sol_3));

        // Vodafone TR yönlendirme IP'si
        let voda: IpAddr = "212.65.128.1".parse().unwrap(); // Zero Leakage: test IP
        assert!(is_poisoned_or_bogus_ip(&voda));

        // Loopback / Sıfır / Bogon IP'ler
        let loopback: IpAddr = "127.0.0.1".parse().unwrap();
        let zero: IpAddr = "0.0.0.0".parse().unwrap();
        let private_c: IpAddr = "192.168.1.1".parse().unwrap();
        let private_a: IpAddr = "10.0.0.1".parse().unwrap();
        let cgnat: IpAddr = "100.64.0.1".parse().unwrap();
        assert!(is_poisoned_or_bogus_ip(&loopback));
        assert!(is_poisoned_or_bogus_ip(&zero));
        assert!(is_poisoned_or_bogus_ip(&private_c));
        assert!(is_poisoned_or_bogus_ip(&private_a));
        assert!(is_poisoned_or_bogus_ip(&cgnat));

        // Temiz gerçek genel internet ve DNS IP'leri (False pozitif olmamalı)
        let cf_discord: IpAddr = "162.159.135.234".parse().unwrap(); // Zero Leakage: test IP
        let cf_dns: IpAddr = "1.1.1.1".parse().unwrap();
        let google_dns: IpAddr = "8.8.8.8".parse().unwrap();
        assert!(!is_poisoned_or_bogus_ip(&cf_discord));
        assert!(!is_poisoned_or_bogus_ip(&cf_dns));
        assert!(!is_poisoned_or_bogus_ip(&google_dns));

        // IPv6 testleri
        let isp_v6: IpAddr = "2a00:1368::1".parse().unwrap();
        let clean_v6: IpAddr = "2606:4700:4700::1111".parse().unwrap();
        let loopback_v6: IpAddr = "::1".parse().unwrap();
        assert!(is_poisoned_or_bogus_ip(&isp_v6));
        assert!(is_poisoned_or_bogus_ip(&loopback_v6));
        assert!(!is_poisoned_or_bogus_ip(&clean_v6));
    }

    #[cfg(windows)]
    fn change_dns_back(original: &crate::dns_restore::Settings) -> Result<(), String> {
        let current = crate::dns_restore::read_settings()?;
        let plan: Vec<_> = original
            .interfaces
            .iter()
            .filter(|(guid, interface)| current.interfaces.get(*guid) != Some(*interface))
            .map(|(guid, interface)| crate::dns_restore::Change {
                guid: guid.clone(),
                servers: interface.v4.iter().chain(&interface.v6).copied().collect(),
            })
            .collect();
        if !plan.is_empty() {
            apply_dns_plan(&plan, false)?;
        }
        restore_doh_registry(&original.doh)?;
        crate::net_teardown::flush_dns_cache();
        Ok(())
    }

    /// Changes the DNS of the connected adapter and puts it back. Needs an
    /// elevated shell: `cargo test --lib live_dns -- --ignored --nocapture`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn live_dns_and_doh_return_to_the_user_settings() {
        use crate::dns_restore::{provider, read_settings, Backup, Change, Doh, Settings, AUTO_DOH_ON};
        use std::net::{IpAddr, TcpStream, ToSocketAddrs};

        struct PutBack(Settings);
        impl Drop for PutBack {
            fn drop(&mut self) {
                match change_dns_back(&self.0) {
                    Ok(()) => eprintln!("[6/6] your own settings are back"),
                    Err(error) => eprintln!("COULD NOT PUT SETTINGS BACK: {error}; original: {:?}", self.0),
                }
            }
        }
        let online = || {
            crate::net_teardown::flush_dns_cache();
            // Windows needs a moment to use the new servers.
            (0..5).any(|_| {
                std::thread::sleep(std::time::Duration::from_secs(1));
                ("example.com", 443).to_socket_addrs().is_ok_and(|mut addresses| {
                    addresses.any(|a| TcpStream::connect_timeout(&a, std::time::Duration::from_secs(5)).is_ok())
                })
            })
        };

        assert!(is_running_as_admin(), "run this from an elevated shell");
        eprintln!("[1/6] reading network settings, this can take a minute");
        let guid = run_powershell(
            "(Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | Select-Object -First 1).InterfaceGuid",
        )
        .trim()
        .to_ascii_uppercase();
        let _put_back = PutBack(read_settings().unwrap());
        assert!(_put_back.0.interfaces.contains_key(&guid), "no connected physical adapter");
        let now = || {
            let settings = read_settings().unwrap();
            (settings.interfaces[&guid].clone(), settings)
        };

        eprintln!("[2/6] setting a DNS pair that belongs to no provider");
        let user_v4: Vec<IpAddr> = vec!["1.1.1.1".parse().unwrap(), "8.8.8.8".parse().unwrap()]; // Zero Leakage: public DNS
        apply_dns_plan(&[Change { guid: guid.clone(), servers: user_v4.clone() }], false).unwrap();
        let user_doh = Doh { auto: Some(0), template: None };
        restore_doh_registry(&user_doh).unwrap();
        let (user, before) = now();
        assert_eq!((&user.v4, user.v6.len()), (&user_v4, 0));
        assert_eq!(before.doh, user_doh);

        let path = std::env::temp_dir().join(format!("anticore-live-dns-{}.json", std::process::id()));
        for key in ["google", "quad9"] {
            eprintln!("[3/6] applying secure DNS: {key}");
            let mut backup = Backup::load(&path).unwrap();
            backup.record(&read_settings().unwrap());
            backup.save(&path).unwrap();
            run_powershell_script(&secure_dns_script(provider(key))).unwrap();
            restore_doh_registry(&Doh { auto: Some(AUTO_DOH_ON), template: None }).unwrap();
            let (applied, _) = now();
            let expected: Vec<IpAddr> = provider(key).v4.iter().map(|ip| ip.parse().unwrap()).collect();
            assert_eq!(applied.v4, expected);
            assert!(online(), "no connection with {key}");
        }

        eprintln!("[4/6] restoring the settings from before Anticore");
        let backup = Backup::load(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let (_, current) = now();
        // Other adapters may still carry servers from an older release.
        let own = |plan: Vec<Change>| plan.into_iter().filter(|c| c.guid == guid).collect::<Vec<_>>();
        apply_dns_plan(&own(backup.restore_plan(&current)), false).unwrap();
        restore_doh_registry(&backup.doh_to_restore(&current).unwrap()).unwrap();
        let (restored, after) = now();
        assert_eq!(restored, user);
        assert_eq!(after.doh, user_doh);
        assert!(online(), "no connection after restore");

        eprintln!("[5/6] resetting DNS to automatic");
        apply_dns_plan(&own(backup.dhcp_plan(&after)), true).unwrap();
        let (automatic, _) = now();
        assert_eq!(automatic.v4.is_empty(), automatic.dhcp);
        assert!(automatic.v6.is_empty());
        assert!(online(), "no connection with automatic DNS");
    }

    #[test]
    fn test_strip_emojis() {
        let input = "#### 🍏 macOS Paketleri (Apple Silicon) 🖥️ 🪟 Windows ⚡ ⚙ ⭐";
        let output = strip_emojis(input);
        assert_eq!(output.trim(), "####  macOS Paketleri (Apple Silicon)   Windows");
    }

    #[test]
    fn test_parse_iso_timestamp() {
        let ts1 = parse_iso_timestamp("2026-09-13T12:00:00Z");
        assert!(ts1 > 0);
        let ts2 = parse_iso_timestamp("2026-09-13T12:05:00Z");
        assert_eq!(ts2 - ts1, 300);
        let ts_invalid = parse_iso_timestamp("invalid-date");
        assert_eq!(ts_invalid, 0);
    }

    #[test]
    fn test_detached_stats_deserialization() {
        #[derive(Deserialize, Serialize)]
        struct DetachedStats {
            profile_id: Option<String>,
            packets_seen: Option<u64>,
            packets_touched: Option<u64>,
            passthrough: Option<u64>,
            uptime_sec: Option<u64>,
        }
        let json_str = r#"{"profile_id":"universal","packets_seen":150,"packets_touched":25,"passthrough":125,"uptime_sec":42}"#;
        let parsed: DetachedStats = serde_json::from_str(json_str).unwrap();
        assert_eq!(parsed.profile_id.as_deref(), Some("universal"));
        assert_eq!(parsed.packets_seen, Some(150));
        assert_eq!(parsed.packets_touched, Some(25));
        assert_eq!(parsed.passthrough, Some(125));
        assert_eq!(parsed.uptime_sec, Some(42));
    }
}
