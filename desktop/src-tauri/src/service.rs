//! Motor yaşam döngüsü: paket döngüsünü ayrı thread'de yönetir,
//! log/istatistik akışını arayüze event olarak iletir.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::path::Path;
use lru::LruCache;
use std::num::NonZeroUsize;
#[allow(unused_imports)]
use crate::process::resolve_socket_info;
#[cfg(target_os = "macos")]
use anticore_core::transport::PacketTransport;

const MAX_LOG_SIZE: u64 = 5 * 1024 * 1024; // 5 MB

/// ISO-8601 UTC zaman damgası üretir (harici crate olmadan).
pub fn format_iso8601_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let total_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let secs = total_secs % 60;
    let total_mins = total_secs / 60;
    let mins = total_mins % 60;
    let total_hours = total_mins / 60;
    let hours = total_hours % 24;
    let mut days = (total_hours / 24) as i64;

    let mut year = 1970;
    loop {
        let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
        let days_in_year = if leap { 366 } else { 365 };
        if days >= days_in_year {
            days -= days_in_year;
            year += 1;
        } else {
            break;
        }
    }

    let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 30, 31,
    ];
    let mut month = 1;
    for &d in &month_days {
        if days >= d {
            days -= d;
            month += 1;
        } else {
            break;
        }
    }
    let day = days + 1;

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hours, mins, secs
    )
}

/// 5 MB rotasyonlu log dosyası yazıcı.
pub fn write_rotated_log(log_path: &Path, line: &str) {
    use std::io::Write;
    let formatted_line = format!("[{}] {}\n", format_iso8601_now(), line);

    if let Ok(metadata) = std::fs::metadata(log_path) {
        if metadata.len() >= MAX_LOG_SIZE {
            let backup_path = log_path.with_extension("log.1");
            let _ = std::fs::remove_file(&backup_path);
            let _ = std::fs::rename(log_path, &backup_path);
        }
    }

    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
        let _ = f.write_all(formatted_line.as_bytes());
    }
}

#[derive(Debug, Default)]
pub struct Stats {
    pub packets_seen: AtomicU64,
    pub packets_touched: AtomicU64,
    pub passthrough: AtomicU64,
}

/// Motor çalışma yapılandırması.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineConfig {
    /// Gelen sahte RST'leri (port 80/443) çekirdekte düşürür.
    pub pasif_savunma: bool,
    /// QUIC/HTTP3 trafiğini düşürür (tarayıcı TLS'e döner, denetlenebilir).
    pub quic_engelle: bool,
    /// Yerel ağ paylaşımı / Hotspot transit trafiğini de kapsama alır.
    pub lan_share: bool,
    /// Hedef listesini yok sayar; tüm sitelere DPI atlatma uygulanır.
    pub all_sites: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            pasif_savunma: true,
            quic_engelle: true,
            lan_share: false,
            all_sites: true,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CapturedDomainStat {
    pub domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_name: Option<String>,
    pub hit_count: u32,
    pub tx_bytes: u64,
    pub rx_bytes: u64,
}

pub fn extract_domain_from_packet(raw: &[u8]) -> Option<(String, u16)> {
    let view = anticore_core::net::PacketView::parse(raw)?;
    let port = view.src_port();
    let payload = view.payload();
    if let Some(info) = anticore_core::tls::parse_client_hello(payload) {
        if let Some(sni) = info.sni(payload) {
            if let Ok(s) = std::str::from_utf8(sni) {
                let clean = s.trim().to_lowercase();
                if clean.len() >= 3 && clean.contains('.') && !clean.contains(' ') && !clean.contains("localhost") && !clean.contains("127.0.0.1") {
                    return Some((clean, port));
                }
            }
        }
    }
    if let Some(host) = anticore_core::tls::parse_http_host(payload) {
        if let Some(h) = payload.get(host.host_offset..host.host_offset + host.host_len) {
            if let Ok(s) = std::str::from_utf8(h) {
                let clean = s.trim().to_lowercase().split(':').next().unwrap_or("").to_string();
                if clean.len() >= 3 && clean.contains('.') && !clean.contains(' ') && !clean.contains("localhost") && !clean.contains("127.0.0.1") {
                    return Some((clean, port));
                }
            }
        }
    }
    None
}

/// Releases the capture when the packet thread ends for any reason, including a
/// panic. An open WinDivert handle without a reader holds back every new
/// connection on the machine, so cleanup must not depend on a normal return.
#[cfg(windows)]
struct WorkerExitGuard<T> {
    handles: Arc<Mutex<Vec<T>>>,
    started_at: Arc<Mutex<Option<Instant>>>,
    running: Arc<AtomicBool>,
}

#[cfg(windows)]
impl<T> Drop for WorkerExitGuard<T> {
    fn drop(&mut self) {
        // Never unwrap here: a second panic while unwinding aborts the process.
        self.handles.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.started_at.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.running.store(false, Ordering::SeqCst);
    }
}

/// The tunnel must never outlive the proxy that serves it, or all traffic on the
/// device goes nowhere. Every Android shutdown and failure path ends here.
#[cfg(target_os = "android")]
fn close_tunnel_then_proxy(proxy: &Mutex<Option<anticore_core::proxy::LanProxy>>) {
    crate::android_bridge::set_socks_port(0);
    let _ = crate::android_bridge::stop_vpn_service();
    crate::android_bridge::wait_tunnel_closed();
    let taken = proxy.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut proxy) = taken {
        tauri::async_runtime::block_on(proxy.stop_and_wait());
    }
}

pub struct Engine {
    pub running: Arc<AtomicBool>,
    pub stats: Arc<Stats>,
    pub profile_id: Mutex<String>,
    pub blacklist: Arc<std::sync::RwLock<anticore_core::config::Blacklist>>,
    /// Motorun başlatıldığı an — arayüz sekme değiştirse/yeniden monte
    /// olsa bile "Çalışma Süresi" burada, tek gerçek kaynakta durur
    /// (önceden yalnızca Dashboard bileşeninin local state'indeydi ve
    /// sekme değişince sıfırlanıyordu).
    started_at: Arc<Mutex<Option<Instant>>>,
    stop_flag: Arc<AtomicBool>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
    pub captured_domains: Arc<Mutex<std::collections::HashMap<String, CapturedDomainStat>>>,
    #[cfg(windows)]
    active_handles: Arc<Mutex<Vec<Arc<anticore_transport_win::WinDivert>>>>,
    #[cfg(target_os = "macos")]
    active_transport_macos: Arc<Mutex<Option<Arc<anticore_transport_macos::UtunTransport>>>>,
    #[cfg(target_os = "android")]
    active_tun_fd: Arc<std::sync::atomic::AtomicI32>,
    #[cfg(target_os = "android")]
    android_proxy: Arc<Mutex<Option<anticore_core::proxy::LanProxy>>>,
    #[allow(dead_code)]
    pub all_sites_flag: Arc<AtomicBool>,
    #[allow(dead_code)]
    pub quic_block_flag: Arc<AtomicBool>,
    pub passthrough_domains: Arc<std::sync::RwLock<std::collections::HashSet<String>>>,
    pub last_proxy_stats: Arc<Mutex<Option<Arc<anticore_core::proxy::ProxyStats>>>>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            stats: Arc::new(Stats::default()),
            profile_id: Mutex::new("universal".into()),
            blacklist: Arc::new(std::sync::RwLock::new(anticore_core::config::Blacklist::default())),
            started_at: Arc::new(Mutex::new(None)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            worker: Mutex::new(None),
            captured_domains: Arc::new(Mutex::new(std::collections::HashMap::new())),
            #[cfg(windows)]
            active_handles: Arc::new(Mutex::new(Vec::new())),
            #[cfg(target_os = "macos")]
            active_transport_macos: Arc::new(Mutex::new(None)),
            #[cfg(target_os = "android")]
            active_tun_fd: Arc::new(std::sync::atomic::AtomicI32::new(-1)),
            #[cfg(target_os = "android")]
            android_proxy: Arc::new(Mutex::new(None)),
            all_sites_flag: Arc::new(AtomicBool::new(true)),
            quic_block_flag: Arc::new(AtomicBool::new(true)),
            passthrough_domains: Arc::new(std::sync::RwLock::new(std::collections::HashSet::new())),
            last_proxy_stats: Arc::new(Mutex::new(None)),
        }
    }

    /// Çalışan motora anında yeni kara listeyi aktarır (motoru yeniden başlatmaya gerek kalmaz).
    pub fn update_blacklist(&self, bl: anticore_core::config::Blacklist) {
        if let Ok(mut lock) = self.blacklist.write() {
            *lock = bl;
        }
    }

    /// Motor çalışıyorsa geçen saniye sayısı; durmuşsa 0.
    pub fn uptime_sec(&self) -> u64 {
        self.started_at
            .lock()
            .unwrap()
            .map(|t| t.elapsed().as_secs())
            .unwrap_or(0)
    }

    /// Motoru verilen profil ile başlatır. Zaten çalışıyorsa hata döner.
    #[cfg(windows)]
    pub fn start(
        &self,
        profile_id: &str,
        blacklist: anticore_core::config::Blacklist,
        steps: Vec<anticore_core::strategy::Step>,
        config: &EngineConfig,
        dll_dir: Option<std::path::PathBuf>,
        on_log: impl Fn(String) + Send + 'static,
    ) -> Result<(), String> {
        use anticore_transport_win::WinDivert;

        let mut worker = self.worker.lock().unwrap();
        if self.running.load(Ordering::SeqCst) {
            return Err("Motor zaten çalışıyor".into());
        }
        if let Some(previous) = worker.take() {
            // A panicked worker already released its capture through the exit guard.
            let _ = previous.join();
        }
        *self.profile_id.lock().unwrap() = profile_id.to_string();
        self.stop_flag.store(false, Ordering::SeqCst);
        self.stats.packets_seen.store(0, Ordering::Relaxed);
        self.stats.packets_touched.store(0, Ordering::Relaxed);
        self.stats.passthrough.store(0, Ordering::Relaxed);

        let stop = self.stop_flag.clone();
        let stats = self.stats.clone();
        let profile_id = profile_id.to_string();
        let captured_domains_ref = self.captured_domains.clone();

        // Capture only candidates that the core can inspect (including transit/hotspot if lan_share is active).
        let divert = Arc::new(WinDivert::open(
            &anticore_core::dispatch::capture_filter_with_options(&steps, config.lan_share),
            dll_dir.as_deref(),
        )?);

        let mut handles = vec![divert.clone()];

        // Pasif savunma: sahte RST'ler (port 80/443) çekirdekte düşer.
        // DROP handle'ı recv gerektirmez; açık kaldığı sürece filtre etkindir.
        if config.pasif_savunma {
            match WinDivert::open_with_flags(
                "inbound and tcp and !loopback and (tcp.SrcPort == 443 or tcp.SrcPort == 80) and tcp.Rst",
                dll_dir.as_deref(),
                anticore_transport_win::WINDIVERT_FLAG_DROP,
            ) {
                Ok(h) => {
                    handles.push(Arc::new(h));
                    on_log("[+] pasif savunma etkin: sahte RST'ler düşürülüyor".into());
                }
                Err(e) => on_log(format!("[!] pasif savunma açılamadı: {e}")),
            }
        }

        // QUIC engelleme: HTTP/3'ü düşürür → tarayıcı TLS'e döner.
        if config.quic_engelle {
            match WinDivert::open_with_flags(
                "outbound and udp and udp.DstPort == 443 and udp.PayloadLength >= 1200",
                dll_dir.as_deref(),
                anticore_transport_win::WINDIVERT_FLAG_DROP,
            ) {
                Ok(h) => {
                    handles.push(Arc::new(h));
                    on_log("[+] QUIC engelleme etkin: UDP/443 düşürülüyor".into());
                }
                Err(e) => on_log(format!("[!] QUIC engelleme açılamadı: {e}")),
            }
        }

        if let Ok(mut lock) = self.blacklist.write() {
            *lock = blacklist;
        }
        let blacklist_ref = self.blacklist.clone();

        *self.active_handles.lock().unwrap_or_else(|e| e.into_inner()) = handles;
        let exit_guard = WorkerExitGuard {
            handles: self.active_handles.clone(),
            started_at: self.started_at.clone(),
            running: self.running.clone(),
        };
        *self.started_at.lock().unwrap() = Some(Instant::now());
        self.running.store(true, Ordering::SeqCst);

        let handle = std::thread::Builder::new().name("anticore-packets".into()).spawn(move || {
            let exit_guard = exit_guard;
            let initial_count = blacklist_ref.read().map(|b| b.len()).unwrap_or(0);
            on_log(format!(
                "[+] motor aktif | profil={profile_id} | {initial_count} hedef domain",
            ));
            let my_pid = std::process::id();
            let mut pid_cache: LruCache<u16, (u32, Option<String>)> = LruCache::new(NonZeroUsize::new(1000).unwrap());
            let mut buf = vec![0u8; 65_535];
            let mut consecutive_recv_errors = 0u32;
            loop {
                let Some((n, addr)) = divert.recv(&mut buf) else {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    consecutive_recv_errors += 1;
                    if consecutive_recv_errors > 100 {
                        on_log("[!] WinDivert sürücü bağlantısı kesildi (ardışık 100 recv hatası)".into());
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    continue;
                };
                consecutive_recv_errors = 0;
                stats.packets_seen.fetch_add(1, Ordering::Relaxed);

                let raw = &buf[..n];
                use anticore_core::dispatch::{decide_packet, PacketDecision, PassthroughReason};
                let decision = {
                    let bl_guard = blacklist_ref.read().unwrap_or_else(|e| e.into_inner());
                    decide_packet(raw, &bl_guard, &steps)
                };
                match decision {
                    PacketDecision::Passthrough(reason) => {
                        let _ = divert.send(raw, &addr);
                        if matches!(reason, PassthroughReason::TooLarge | PassthroughReason::NotTargeted) {
                            stats.passthrough.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    PacketDecision::Rewrite(segments) => {
                        let mut ok = true;
                        for seg in &segments {
                            if !divert.send(seg, &addr) {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            stats.packets_touched.fetch_add(1, Ordering::Relaxed);
                        }
                        // ponytail: enjeksiyon yarıda kaldıysa orijinali yollama —
                        // TCP state bozulur, DPI uyanır. Paket drop edilir; TCP
                        // yeniden deneme mekanizması bağlantıyı kurtarır.
                    }
                }

                // Statistics come after the send: process lookup must not delay the packet.
                if let Some((domain, port)) = extract_domain_from_packet(raw) {
                    let (pid, process_name) = if let Some((pid, name)) = pid_cache.get(&port) {
                        (*pid, name.clone())
                    } else if let Some((pid, name)) = resolve_socket_info(port) {
                        pid_cache.put(port, (pid, name.clone()));
                        (pid, name)
                    } else {
                        (0, None)
                    };

                    // Kendi ürettiğimiz probe ve telemetri trafiğini KESİNLİKLE tampona alma
                    let is_self = pid == my_pid || process_name.as_deref().map(|n| n.to_lowercase().contains("anticore")).unwrap_or(false);
                    if !is_self {
                        if let Ok(mut map) = captured_domains_ref.lock() {
                            let stat = map.entry(domain.clone()).or_insert_with(|| CapturedDomainStat {
                                domain,
                                process_name: process_name.clone(),
                                hit_count: 0,
                                tx_bytes: 0,
                                rx_bytes: 0,
                            });
                            // Update process name if we didn't have one before
                            if stat.process_name.is_none() && process_name.is_some() {
                                stat.process_name = process_name;
                            }
                            stat.hit_count = stat.hit_count.saturating_add(1);
                            stat.tx_bytes = stat.tx_bytes.saturating_add(raw.len() as u64);
                        }
                    }
                }
            }
            drop(exit_guard);
            on_log("[*] motor durduruldu".into());
        });

        match handle {
            Ok(handle) => *worker = Some(handle),
            // Dropping the unspawned closure runs the exit guard.
            Err(error) => return Err(format!("Motor iş parçacığı başlatılamadı: {error}")),
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn start(
        &self,
        profile_id: &str,
        blacklist: anticore_core::config::Blacklist,
        steps: Vec<anticore_core::strategy::Step>,
        config: &EngineConfig,
        _dll_dir: Option<std::path::PathBuf>,
        on_log: impl Fn(String) + Send + 'static,
    ) -> Result<(), String> {
        use anticore_core::dispatch::{decide_packet, PacketDecision, PassthroughReason};
        use anticore_core::transport::PacketTransport;
        use anticore_transport_macos::UtunTransport;

        let mut worker = self.worker.lock().unwrap();
        if self.running.load(Ordering::SeqCst) {
            return Err("Motor zaten çalışıyor".into());
        }
        if let Some(previous) = worker.take() {
            previous.join().map_err(|_| "Önceki motor iş parçacığı başarısız oldu")?;
        }
        *self.profile_id.lock().unwrap() = profile_id.to_string();
        self.stop_flag.store(false, Ordering::SeqCst);
        self.stats.packets_seen.store(0, Ordering::Relaxed);
        self.stats.packets_touched.store(0, Ordering::Relaxed);
        self.stats.passthrough.store(0, Ordering::Relaxed);

        let running = self.running.clone();
        let stop = self.stop_flag.clone();
        let stats = self.stats.clone();
        let started_at = self.started_at.clone();
        let profile_id = profile_id.to_string();
        let captured_domains_ref = self.captured_domains.clone();

        if unsafe { libc::geteuid() } != 0 {
            return Err("macOS üzerinde ağ motoru (utun/pfctl) ROOT (yönetici) yetkisi gerektirir. Lütfen panel üzerinden 'Kalıcı Yönetici İzni Ver' butonuna tıklayın veya Terminal'den 'sudo /Applications/Anticore.app/Contents/MacOS/anticore-cli run' ile çalıştırın.".into());
        }

        let transport = Arc::new(UtunTransport::open(config.pasif_savunma, config.quic_engelle)?);
        *self.active_transport_macos.lock().unwrap() = Some(transport.clone());
        let active_transport = self.active_transport_macos.clone();

        if let Ok(mut lock) = self.blacklist.write() {
            *lock = blacklist;
        }
        let blacklist_ref = self.blacklist.clone();

        *self.started_at.lock().unwrap() = Some(Instant::now());
        self.running.store(true, Ordering::SeqCst);

        let transport_for_thread = transport.clone();
        let handle = std::thread::Builder::new().name("anticore-packets-macos".into()).spawn(move || {
            let initial_count = blacklist_ref.read().map(|b| b.len()).unwrap_or(0);
            on_log(format!(
                "[+] macOS motoru aktif | profil={profile_id} | {initial_count} hedef domain",
            ));
            let mut buf = vec![0u8; 65_535];
            let mut consecutive_errors = 0u32;
            loop {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Some((n, meta)) = transport_for_thread.recv(&mut buf) else {
                    consecutive_errors += 1;
                    if consecutive_errors > 100 {
                        on_log("[!] utun arabirim bağlantısı koptu (ardışık 100 recv hatası)".into());
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    continue;
                };
                consecutive_errors = 0;
                stats.packets_seen.fetch_add(1, Ordering::Relaxed);

                let raw = &buf[..n];
                if let Some((domain, _port)) = extract_domain_from_packet(raw) {
                    if let Ok(mut map) = captured_domains_ref.lock() {
                        let stat = map.entry(domain.clone()).or_insert_with(|| CapturedDomainStat {
                            domain,
                            process_name: None,
                            hit_count: 0,
                            tx_bytes: 0,
                            rx_bytes: 0,
                        });
                        stat.hit_count = stat.hit_count.saturating_add(1);
                        stat.tx_bytes = stat.tx_bytes.saturating_add(raw.len() as u64);
                    }
                }
                let decision = {
                    let bl_guard = blacklist_ref.read().unwrap();
                    decide_packet(raw, &bl_guard, &steps)
                };
                match decision {
                    PacketDecision::Passthrough(reason) => {
                        let _ = transport_for_thread.send(raw, &meta);
                        if matches!(reason, PassthroughReason::TooLarge | PassthroughReason::NotTargeted) {
                            stats.passthrough.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    PacketDecision::Rewrite(segments) => {
                        let mut ok = true;
                        for seg in &segments {
                            if transport_for_thread.send(seg, &meta).is_err() {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            stats.packets_touched.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            }
            if let Some(t) = active_transport.lock().unwrap().take() {
                t.close();
            }
            *started_at.lock().unwrap() = None;
            running.store(false, Ordering::SeqCst);
            on_log("[*] macOS motoru durduruldu ve pfctl kuralları temizlendi".into());
        });

        match handle {
            Ok(handle) => *worker = Some(handle),
            Err(error) => {
                if let Some(t) = self.active_transport_macos.lock().unwrap().take() {
                    t.close();
                }
                *self.started_at.lock().unwrap() = None;
                self.running.store(false, Ordering::SeqCst);
                return Err(format!("Motor iş parçacığı başlatılamadı: {error}"));
            }
        }
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub fn start(
        &self,
        profile_id: &str,
        blacklist: anticore_core::config::Blacklist,
        steps: Vec<anticore_core::strategy::Step>,
        config: &EngineConfig,
        _dll_dir: Option<std::path::PathBuf>,
        on_log: impl Fn(String) + Send + 'static,
    ) -> Result<(), String> {
        let mut worker = self.worker.lock().unwrap();
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(previous) = worker.take() {
            let _ = previous.join();
        }

        // Önceki çalışmadan kalan yerel SOCKS5 proxy örneği varsa önce tamamen kapat ve portun boşalmasını bekle
        if let Ok(mut lock) = self.android_proxy.lock() {
            if let Some(mut old) = lock.take() {
                tauri::async_runtime::block_on(async {
                    old.stop_and_wait().await;
                });
            }
        }

        // 0. Dış ağ soketlerini Android VpnService tünel döngüsünden muaf tut (protect)
        anticore_core::proxy::set_socket_protector(|fd| {
            crate::android_bridge::protect_socket(fd)
        });

        self.all_sites_flag.store(config.all_sites, Ordering::SeqCst);
        self.quic_block_flag.store(config.quic_engelle, Ordering::SeqCst);
        if let Ok(mut lock) = self.blacklist.write() {
            *lock = blacklist;
        }
        let blacklist_ref = self.blacklist.clone();

        // 1. Android yerel SOCKS5 proxy motorunu başlat (127.0.0.1:10808 veya yedek port)
        let proxy_config = anticore_core::proxy::ProxyConfig {
            bind_addr: std::net::SocketAddr::from(([127, 0, 0, 1], 10808)),
            lan_ip: "127.0.0.1".into(),
            steps,
            blacklist: Some(self.blacklist.clone()),
            all_sites: self.all_sites_flag.clone(),
            block_quic: self.quic_block_flag.clone(),
            passthrough_domains: self.passthrough_domains.clone(),
        };
        let mut proxy = anticore_core::proxy::LanProxy::new(proxy_config);
        let proxy_stats = proxy.stats();
        if let Ok(mut guard) = self.last_proxy_stats.lock() {
            *guard = Some(proxy_stats.clone());
        }

        let bound_port = tauri::async_runtime::block_on(async {
            proxy.start_with_fallback().await
        }).map_err(|e| {
            // On a restart the previous tunnel is still open at this point.
            close_tunnel_then_proxy(&self.android_proxy);
            format!("Yerel Android SOCKS5 proxy sunucusu başlatılamadı: {e}")
        })?;

        crate::android_bridge::set_socks_port(bound_port);

        if let Ok(mut lock) = self.android_proxy.lock() {
            *lock = Some(proxy);
        }

        // 2. Android VpnService'i başlat (hevtunnel aktif SOCKS5 portu üzerinden çalışacak)
        if let Err(e) = crate::android_bridge::start_vpn_service() {
            close_tunnel_then_proxy(&self.android_proxy);
            return Err(e);
        }

        // TUN tanıtıcısının (fd) hazır olmasını bekle (kullanıcı izin onayı için 30 saniye)
        let mut tun_fd = crate::android_bridge::get_tun_fd();
        for _ in 0..300 {
            if tun_fd >= 0 {
                break;
            }
            if crate::android_bridge::is_permission_denied() {
                close_tunnel_then_proxy(&self.android_proxy);
                return Err("VPN izni kullanıcı tarafından reddedildi".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            tun_fd = crate::android_bridge::get_tun_fd();
        }

        if tun_fd < 0 {
            close_tunnel_then_proxy(&self.android_proxy);
            return Err("Android TUN arabirimi zaman aşımına uğradı (İzin onaylanmamış olabilir)".into());
        }

        self.active_tun_fd.store(tun_fd, Ordering::SeqCst);
        *self.profile_id.lock().unwrap() = profile_id.to_string();
        self.stop_flag.store(false, Ordering::SeqCst);
        self.stats.packets_seen.store(0, Ordering::Relaxed);
        self.stats.packets_touched.store(0, Ordering::Relaxed);
        self.stats.passthrough.store(0, Ordering::Relaxed);

        *self.started_at.lock().unwrap() = Some(Instant::now());
        self.running.store(true, Ordering::SeqCst);

        let running = self.running.clone();
        let stop = self.stop_flag.clone();
        let stats = self.stats.clone();
        let started_at = self.started_at.clone();
        let profile_id = profile_id.to_string();
        let captured_domains_ref = self.captured_domains.clone();
        let android_proxy_ref = self.android_proxy.clone();

        let handle = std::thread::Builder::new()
            .name("anticore-packets-android".into())
            .spawn(move || {
                let initial_count = blacklist_ref.read().map(|b| b.len()).unwrap_or(0);
                on_log(format!(
                    "[+] Android VpnService ve SOCKS5 tüneli aktif | profil={profile_id} | {initial_count} hedef domain",
                ));

                while !stop.load(Ordering::SeqCst) && crate::android_bridge::is_vpn_running() {
                    let proxy_alive = android_proxy_ref
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .as_ref()
                        .is_some_and(|proxy| proxy.is_alive());
                    if !proxy_alive {
                        if !stop.load(Ordering::SeqCst) {
                            on_log("[!] Yerel proxy durdu; internet kesilmesin diye VPN tüneli kapatılıyor".into());
                        }
                        break;
                    }

                    let snap = proxy_stats.snapshot();
                    stats.packets_seen.store(snap.total_connections, Ordering::Relaxed);
                    stats.packets_touched.store(snap.total_connections, Ordering::Relaxed);
                    stats.passthrough.store(snap.bytes_transferred, Ordering::Relaxed);

                    for client in &snap.clients {
                        if let Some(ref target) = client.last_target {
                            let domain = target.split(':').next().unwrap_or(target).to_string();
                            if domain.contains('.') && !domain.contains("127.0.0.1") {
                                if let Ok(mut map) = captured_domains_ref.lock() {
                                    let entry = map.entry(domain.clone()).or_insert_with(|| CapturedDomainStat {
                                        domain,
                                        process_name: None,
                                        hit_count: 0,
                                        tx_bytes: 0,
                                        rx_bytes: 0,
                                    });
                                    entry.hit_count = client.total_requests as u32;
                                    entry.tx_bytes = client.bytes_transferred;
                                }
                            }
                        }
                    }

                    std::thread::sleep(std::time::Duration::from_millis(500));
                }

                // When stop or restart was requested, the requester owns the shutdown order.
                if !stop.load(Ordering::SeqCst) {
                    close_tunnel_then_proxy(&android_proxy_ref);
                }
                *started_at.lock().unwrap() = None;
                running.store(false, Ordering::SeqCst);
                on_log("[*] Android motoru durduruldu".into());
            });

        match handle {
            Ok(h) => {
                *worker = Some(h);
                Ok(())
            }
            Err(e) => {
                close_tunnel_then_proxy(&self.android_proxy);
                *self.started_at.lock().unwrap() = None;
                self.running.store(false, Ordering::SeqCst);
                Err(format!("Android motor iş parçacığı başlatılamadı: {e}"))
            }
        }
    }

    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "android")))]
    pub fn start(
        &self,
        _p: &str,
        _b: anticore_core::config::Blacklist,
        _s: Vec<anticore_core::strategy::Step>,
        _c: &EngineConfig,
        _d: Option<std::path::PathBuf>,
        _l: impl Fn(String) + Send + 'static,
    ) -> Result<(), String> {
        Err("Canlı mod bu platformda desteklenmiyor".into())
    }

    /// Stop capture, drain the queue, join the worker, then release handles.
    #[cfg(windows)]
    pub fn stop(&self) -> Result<(), String> {
        let mut worker = self.worker.lock().unwrap();
        if worker.is_none() {
            return Err("Motor zaten durdurulmuş".into());
        }
        self.stop_flag.store(true, Ordering::SeqCst);
        {
            let handles = self.active_handles.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(main) = handles.first() {
                main.shutdown()?;
            }
        }
        if let Some(h) = worker.take() {
            // A panicked worker is stopped too; its capture is already released.
            let _ = h.join();
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn stop(&self) -> Result<(), String> {
        let mut worker = self.worker.lock().unwrap();
        if worker.is_none() {
            return Err("Motor zaten durdurulmuş".into());
        }
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(t) = self.active_transport_macos.lock().unwrap().take() {
            t.close();
        }
        if let Some(h) = worker.take() {
            h.join().map_err(|_| "Motor iş parçacığı başarısız oldu")?;
        }
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub fn stop(&self) -> Result<(), String> {
        let mut worker = self.worker.lock().unwrap();
        if worker.is_none() && !self.running.load(Ordering::SeqCst) {
            // A tunnel may exist without this engine, for example after a process restart.
            close_tunnel_then_proxy(&self.android_proxy);
            return Err("Motor zaten durdurulmuş".into());
        }
        self.stop_flag.store(true, Ordering::SeqCst);
        close_tunnel_then_proxy(&self.android_proxy);
        self.active_tun_fd.store(-1, Ordering::SeqCst);

        if let Some(h) = worker.take() {
            let _ = h.join();
        }
        self.running.store(false, Ordering::SeqCst);
        *self.started_at.lock().unwrap() = None;
        Ok(())
    }

    #[cfg(all(not(windows), not(target_os = "macos"), not(target_os = "android")))]
    pub fn stop(&self) -> Result<(), String> {
        Err("Motor çalışmıyor".into())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn worker_panic_releases_capture_handles_and_running_state() {
        let running = Arc::new(AtomicBool::new(true));
        let started_at = Arc::new(Mutex::new(Some(Instant::now())));
        let capture = Arc::new(());
        let handles = Arc::new(Mutex::new(vec![capture.clone()]));
        let guard = WorkerExitGuard {
            handles: handles.clone(),
            started_at: started_at.clone(),
            running: running.clone(),
        };

        // Poison the handle lock as well: cleanup must survive it.
        let poisoner = handles.clone();
        let _ = std::thread::spawn(move || {
            let _lock = poisoner.lock().unwrap();
            panic!("poison");
        })
        .join();

        let worker = std::thread::spawn(move || {
            let _guard = guard;
            panic!("packet loop failure");
        });
        assert!(worker.join().is_err());

        assert!(!running.load(Ordering::SeqCst));
        assert!(started_at.lock().unwrap().is_none());
        assert_eq!(Arc::strong_count(&capture), 1, "capture handle leaked");
    }

    /// Needs an elevated shell and loads the WinDivert driver:
    /// `cargo test --lib live_panic -- --ignored`
    #[test]
    #[ignore]
    fn live_panic_in_packet_thread_allows_restart() {
        let dll_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor/windivert");
        let engine = Engine::new();
        let start = |on_log: fn(String)| {
            engine.start(
                "universal",
                anticore_core::config::Blacklist::default(),
                Vec::new(),
                &EngineConfig::default(),
                Some(dll_dir.clone()),
                on_log,
            )
        };

        start(|line| {
            if line.contains("motor aktif") {
                panic!("injected packet thread failure");
            }
        })
        .unwrap();
        let deadline = Instant::now() + std::time::Duration::from_secs(3);
        while engine.running.load(Ordering::SeqCst) && Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(!engine.running.load(Ordering::SeqCst), "engine still reports running");
        assert!(engine.active_handles.lock().unwrap().is_empty(), "handles still open");

        start(|_| {}).expect("restart after panic");
        engine.stop().expect("stop after restart");
        assert!(!engine.running.load(Ordering::SeqCst));
    }
}
