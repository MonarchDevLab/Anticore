//! Yerel Ağ Cihaz Paylaşım Proxy Sunucusu (SOCKS5 & HTTP CONNECT & PAC).
//!
//! Ağdaki mobil cihazlar (iOS/Android) ve diğer bilgisayarlar, yerel
//! Wi-Fi proxy ayarlarıyla bu sunucuya bağlanarak Anticore'un DPI
//! korumasından şeffaf bir şekilde yararlanabilir.

use crate::config::{contains_domain, is_builtin_safe_passthrough};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

/// Varsayılan LAN Proxy dinleme portu.
pub const DEFAULT_PROXY_PORT: u16 = 10808;

const MAX_FAILURE_ENTRIES: usize = 50;

/// How long to wait for the rest of a segmented ClientHello. Tests get more,
/// because a busy machine can suspend them for longer than the real value.
const CLIENT_HELLO_WINDOW: std::time::Duration =
    std::time::Duration::from_millis(if cfg!(test) { 5_000 } else { 25 });
const DNS_CACHE_TTL_SECS: u64 = 120;
const DNS_CACHE_MAX_ENTRIES: usize = 512;

#[cfg(target_os = "android")]
static IPV6_ENABLED: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_os = "android"))]
static IPV6_ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_ipv6_enabled(on: bool) {
    IPV6_ENABLED.store(on, Ordering::SeqCst);
}

pub fn is_ipv6_enabled() -> bool {
    IPV6_ENABLED.load(Ordering::SeqCst)
}

type SocketProtectorFn = Box<dyn Fn(i32) -> bool + Send + Sync>;
static SOCKET_PROTECTOR: std::sync::OnceLock<SocketProtectorFn> = std::sync::OnceLock::new();

type DohResolverFn = Box<dyn Fn(&[u8]) -> Option<Vec<u8>> + Send + Sync>;
static DOH_RESOLVER: std::sync::OnceLock<DohResolverFn> = std::sync::OnceLock::new();

static DNS_WIRE_CACHE: std::sync::OnceLock<Mutex<HashMap<(String, u16), (Vec<u8>, Instant)>>> =
    std::sync::OnceLock::new();

fn dns_wire_cache() -> &'static Mutex<HashMap<(String, u16), (Vec<u8>, Instant)>> {
    DNS_WIRE_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// DNS-over-HTTPS (RFC 8484) çözümleyici kancasını kaydeder.
pub fn set_doh_resolver<F>(f: F)
where
    F: Fn(&[u8]) -> Option<Vec<u8>> + Send + Sync + 'static,
{
    let _ = DOH_RESOLVER.set(Box::new(f));
}

/// Android VpnService soket koruma kancasını kaydeder.
pub fn set_socket_protector<F>(f: F)
where
    F: Fn(i32) -> bool + Send + Sync + 'static,
{
    let _ = SOCKET_PROTECTOR.set(Box::new(f));
}

/// Dış ağ soketlerini VPN tünel döngüsünden muaf tutar (VpnService.protect).
pub fn protect_raw_fd(fd: i32) -> bool {
    if let Some(protector) = SOCKET_PROTECTOR.get() {
        protector(fd)
    } else {
        true
    }
}

/// Bağlı istemci için anlık metrik özeti.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ClientStatsSnapshot {
    pub ip: String,
    pub active_streams: usize,
    pub total_requests: u64,
    pub bytes_transferred: u64,
    pub last_seen_epoch_secs: u64,
    pub last_target: Option<String>,
}

#[derive(Debug, Default)]
struct ClientTracker {
    active_streams: usize,
    total_requests: u64,
    bytes_transferred: u64,
    last_seen_epoch_secs: u64,
    last_target: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct FailedConnectionEntry {
    pub domain: String,
    pub stage: String,
    pub reason: String,
    pub timestamp_epoch_secs: u64,
    pub auto_exempted: bool,
    pub hit_count: u32,
}

/// Canlı proxy sunucu istatistikleri.
#[derive(Debug, Default)]
pub struct ProxyStats {
    pub active_connections: AtomicUsize,
    pub total_connections: AtomicU64,
    pub bytes_transferred: AtomicU64,
    clients: Mutex<HashMap<IpAddr, ClientTracker>>,
    failures: Mutex<std::collections::VecDeque<FailedConnectionEntry>>,
    ip_to_domain: Mutex<HashMap<IpAddr, String>>,
}

impl ProxyStats {
    pub fn record_failure(&self, domain: &str, stage: &str, reason: &str, auto_exempted: bool) {
        let clean = domain.trim().trim_end_matches('.').to_ascii_lowercase();
        if clean.is_empty() {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        if let Ok(mut lock) = self.failures.lock() {
            if let Some(pos) = lock.iter().position(|e| e.domain == clean && e.stage == stage) {
                let mut entry = lock.remove(pos).unwrap();
                entry.hit_count = entry.hit_count.saturating_add(1);
                entry.reason = reason.to_string();
                entry.timestamp_epoch_secs = now;
                entry.auto_exempted |= auto_exempted;
                lock.push_front(entry);
            } else {
                lock.push_front(FailedConnectionEntry {
                    domain: clean,
                    stage: stage.to_string(),
                    reason: reason.to_string(),
                    timestamp_epoch_secs: now,
                    auto_exempted,
                    hit_count: 1,
                });
                while lock.len() > MAX_FAILURE_ENTRIES {
                    lock.pop_back();
                }
            }
        }
    }

    pub fn failed_connections(&self) -> Vec<FailedConnectionEntry> {
        if let Ok(lock) = self.failures.lock() {
            lock.iter().cloned().collect()
        } else {
            Vec::new()
        }
    }

    pub fn clear_failed_connections(&self) {
        if let Ok(mut lock) = self.failures.lock() {
            lock.clear();
        }
    }

    pub fn record_ip_domain(&self, ip: IpAddr, domain: &str) {
        let clean = domain.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return;
        }
        if let Ok(mut lock) = self.ip_to_domain.lock() {
            if lock.len() >= 2048 {
                lock.clear();
            }
            lock.insert(ip, clean);
        }
    }

    pub fn lookup_domain_by_ip(&self, ip: IpAddr) -> Option<String> {
        self.ip_to_domain.lock().ok().and_then(|l| l.get(&ip).cloned())
    }

    pub fn lookup_domain_by_ip_str(&self, host: &str) -> Option<String> {
        host.parse::<IpAddr>().ok().and_then(|ip| self.lookup_domain_by_ip(ip))
    }

    pub fn snapshot(&self) -> ProxyStatsSnapshot {
        let clients = if let Ok(lock) = self.clients.lock() {
            let mut list: Vec<ClientStatsSnapshot> = lock
                .iter()
                .map(|(ip, t)| ClientStatsSnapshot {
                    ip: ip.to_string(),
                    active_streams: t.active_streams,
                    total_requests: t.total_requests,
                    bytes_transferred: t.bytes_transferred,
                    last_seen_epoch_secs: t.last_seen_epoch_secs,
                    last_target: t.last_target.clone(),
                })
                .collect();
            list.sort_by(|a, b| {
                b.active_streams
                    .cmp(&a.active_streams)
                    .then_with(|| b.last_seen_epoch_secs.cmp(&a.last_seen_epoch_secs))
            });
            list
        } else {
            Vec::new()
        };

        ProxyStatsSnapshot {
            active_connections: self.active_connections.load(Ordering::Relaxed),
            total_connections: self.total_connections.load(Ordering::Relaxed),
            bytes_transferred: self.bytes_transferred.load(Ordering::Relaxed),
            clients,
        }
    }

    pub fn on_client_connect(&self, ip: IpAddr) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut lock) = self.clients.lock() {
            let entry = lock.entry(ip).or_default();
            entry.active_streams += 1;
            entry.total_requests += 1;
            entry.last_seen_epoch_secs = now;
        }
    }

    pub fn on_client_disconnect(&self, ip: IpAddr) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut lock) = self.clients.lock() {
            if let Some(entry) = lock.get_mut(&ip) {
                entry.active_streams = entry.active_streams.saturating_sub(1);
                entry.last_seen_epoch_secs = now;
            }
        }
    }

    pub fn on_client_bytes(&self, ip: IpAddr, bytes: u64) {
        if let Ok(mut lock) = self.clients.lock() {
            if let Some(entry) = lock.get_mut(&ip) {
                entry.bytes_transferred += bytes;
            }
        }
    }

    pub fn on_client_target(&self, ip: IpAddr, target: &str) {
        if let Ok(mut lock) = self.clients.lock() {
            if let Some(entry) = lock.get_mut(&ip) {
                entry.last_target = Some(target.to_string());
            }
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ProxyStatsSnapshot {
    pub active_connections: usize,
    pub total_connections: u64,
    pub bytes_transferred: u64,
    #[serde(default)]
    pub clients: Vec<ClientStatsSnapshot>,
}

/// Proxy çalıştırma seçenekleri.
#[derive(Debug, Clone)]
pub struct ProxyConfig {
    pub bind_addr: SocketAddr,
    pub lan_ip: String,
    pub steps: Vec<crate::strategy::Step>,
    pub blacklist: Option<Arc<std::sync::RwLock<crate::config::Blacklist>>>,
    pub all_sites: Arc<std::sync::atomic::AtomicBool>,
    pub block_quic: Arc<std::sync::atomic::AtomicBool>,
    pub passthrough_domains: Arc<std::sync::RwLock<std::collections::HashSet<String>>>,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], DEFAULT_PROXY_PORT)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            blacklist: None,
            all_sites: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            block_quic: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            passthrough_domains: Arc::new(std::sync::RwLock::new(std::collections::HashSet::new())),
        }
    }
}

/// Proxy sunucusu ana yöneticisi.
pub struct LanProxy {
    config: ProxyConfig,
    stats: Arc<ProxyStats>,
    shutdown_tx: Option<watch::Sender<bool>>,
    accept_task: Option<tokio::task::JoinHandle<()>>,
    bound_port: Option<u16>,
}

#[derive(Clone)]
struct ProxyRuntime {
    steps: Arc<Vec<crate::strategy::Step>>,
    blacklist: Option<Arc<std::sync::RwLock<crate::config::Blacklist>>>,
    all_sites: Arc<AtomicBool>,
    block_quic: Arc<AtomicBool>,
    passthrough_domains: Arc<std::sync::RwLock<std::collections::HashSet<String>>>,
}

impl LanProxy {
    pub fn new(config: ProxyConfig) -> Self {
        Self {
            config,
            stats: Arc::new(ProxyStats::default()),
            shutdown_tx: None,
            accept_task: None,
            bound_port: None,
        }
    }

    pub fn stats(&self) -> Arc<ProxyStats> {
        self.stats.clone()
    }

    pub fn bound_port(&self) -> Option<u16> {
        self.bound_port
    }

    /// False once the accept loop has ended, whatever the reason. Checked
    /// without a probe connection, which would fail under fd exhaustion and
    /// inflate the connection counters.
    pub fn is_alive(&self) -> bool {
        self.accept_task.as_ref().is_some_and(|task| !task.is_finished())
    }

    async fn bind_listener_with_retry(addr: SocketAddr) -> Result<TcpListener, std::io::Error> {
        let mut last_err = None;
        for attempt in 0..6 {
            match TcpListener::bind(addr).await {
                Ok(listener) => return Ok(listener),
                Err(e) => {
                    let is_addr_in_use = e.kind() == std::io::ErrorKind::AddrInUse;
                    last_err = Some(e);
                    if is_addr_in_use && attempt < 5 {
                        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
                        continue;
                    }
                    break;
                }
            }
        }
        Err(last_err.unwrap_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::AddrInUse, "Address already in use")
        }))
    }

    fn spawn_accept_loop(&mut self, listener: TcpListener) {
        let actual_port = listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or_else(|_| self.config.bind_addr.port());
        self.bound_port = Some(actual_port);

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        self.shutdown_tx = Some(shutdown_tx);

        let stats = self.stats.clone();
        let lan_ip = self.config.lan_ip.clone();
        let port = actual_port;
        let runtime = ProxyRuntime {
            steps: Arc::new(self.config.steps.clone()),
            blacklist: self.config.blacklist.clone(),
            all_sites: self.config.all_sites.clone(),
            block_quic: self.config.block_quic.clone(),
            passthrough_domains: self.config.passthrough_domains.clone(),
        };

        let handle = tokio::spawn(async move {
            let mut rx = shutdown_rx;
            let mut consecutive_errors = 0u32;
            loop {
                tokio::select! {
                    accept_res = listener.accept() => {
                        match accept_res {
                            Ok((stream, client_addr)) => {
                                consecutive_errors = 0;
                                let stats = stats.clone();
                                let lan_ip = lan_ip.clone();
                                let runtime = runtime.clone();
                                tokio::spawn(async move {
                                    handle_client(stream, client_addr, stats, lan_ip, port, runtime).await;
                                });
                            }
                            // Aborted handshakes and fd exhaustion are usually transient.
                            // Give up after about 5 s so that is_alive() can report it.
                            Err(_) => {
                                consecutive_errors += 1;
                                if consecutive_errors > 100 {
                                    break;
                                }
                                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                            }
                        }
                    }
                    _ = rx.changed() => {
                        if *rx.borrow() {
                            break;
                        }
                    }
                }
            }
        });
        self.accept_task = Some(handle);
    }

    /// Proxy sunucusunu arka planda başlatır.
    pub async fn start(&mut self) -> Result<(), String> {
        self.stop_and_wait().await;
        let listener = Self::bind_listener_with_retry(self.config.bind_addr)
            .await
            .map_err(|e| format!("Proxy soketi bağlanamadı ({}): {e}", self.config.bind_addr))?;

        self.spawn_accept_loop(listener);
        Ok(())
    }

    /// Birincil port (örn. 10808) başka bir süreç tarafından tutuluyorsa otomatik olarak
    /// ardışık boş porta (veya işletim sisteminin atadığı dinamik porta) geçerek başlatır.
    pub async fn start_with_fallback(&mut self) -> Result<u16, String> {
        self.stop_and_wait().await;
        let primary_addr = self.config.bind_addr;
        if let Ok(listener) = Self::bind_listener_with_retry(primary_addr).await {
            self.spawn_accept_loop(listener);
            return Ok(self.bound_port.unwrap_or(primary_addr.port()));
        }

        let ip = primary_addr.ip();
        let base_port = primary_addr.port();
        for offset in 1..=20u16 {
            let candidate_port = base_port.saturating_add(offset);
            let candidate_addr = SocketAddr::new(ip, candidate_port);
            if let Ok(listener) = TcpListener::bind(candidate_addr).await {
                self.spawn_accept_loop(listener);
                return Ok(self.bound_port.unwrap_or(candidate_port));
            }
        }

        let dynamic_addr = SocketAddr::new(ip, 0);
        let listener = TcpListener::bind(dynamic_addr)
            .await
            .map_err(|e| format!("Proxy soketi bağlanamadı ({primary_addr}): {e}"))?;
        self.spawn_accept_loop(listener);
        Ok(self.bound_port.unwrap_or(0))
    }

    /// Proxy sunucusunu durdurur ve dinleyici görevini iptal eder.
    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(true);
        }
        if let Some(handle) = self.accept_task.take() {
            handle.abort();
        }
        self.bound_port = None;
    }

    /// Proxy sunucusunu durdurur ve dinleyici soketin işletim sistemi düzeyinde kapanmasını bekler.
    pub async fn stop_and_wait(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(true);
        }
        if let Some(handle) = self.accept_task.take() {
            handle.abort();
            let _ = handle.await;
        }
        self.bound_port = None;
    }
}

impl Drop for LanProxy {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Gelen istemci bağlantısını protokolüne göre otomatik ayrıştırır (SOCKS5, HTTP CONNECT, PAC, Status, Plain HTTP).
async fn handle_client(
    mut stream: TcpStream,
    client_addr: SocketAddr,
    stats: Arc<ProxyStats>,
    lan_ip: String,
    proxy_port: u16,
    runtime: ProxyRuntime,
) {
    let client_ip = client_addr.ip();
    stats.active_connections.fetch_add(1, Ordering::Relaxed);
    stats.total_connections.fetch_add(1, Ordering::Relaxed);
    stats.on_client_connect(client_ip);

    let res = handle_client_inner(&mut stream, &stats, &lan_ip, proxy_port, client_ip, runtime).await;
    let _ = res;

    stats.on_client_disconnect(client_ip);
    stats.active_connections.fetch_sub(1, Ordering::Relaxed);
}

async fn handle_client_inner(
    stream: &mut TcpStream,
    stats: &Arc<ProxyStats>,
    lan_ip: &str,
    proxy_port: u16,
    client_ip: IpAddr,
    runtime: ProxyRuntime,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut peek_buf = [0u8; 8];
    let n = stream.peek(&mut peek_buf).await?;
    if n == 0 {
        return Ok(());
    }

    if peek_buf[0] == 0x05 {
        // SOCKS5 Protokolü
        handle_socks5(stream, stats, client_ip, runtime).await
    } else {
        // HTTP / HTTP CONNECT / PAC / Status / Plain HTTP isteği
        handle_http(stream, stats, lan_ip, proxy_port, client_ip, runtime).await
    }
}

/// Covers three SYN retries. The system default keeps an unreachable target
/// waiting for a minute or more, and every wait holds two sockets.
const CONNECT_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

async fn within<T>(
    limit: std::time::Duration,
    attempt: impl std::future::Future<Output = std::io::Result<T>>,
) -> std::io::Result<T> {
    tokio::time::timeout(limit, attempt)
        .await
        .unwrap_or_else(|_| Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "bağlantı zaman aşımı")))
}

/// Güvenli soket bağlantı kurucu: soketi oluşturur, Android'de protect çağırır ve hedefe bağlanır.
async fn connect_to_addr(addr: SocketAddr) -> Result<TcpStream, std::io::Error> {
    let socket = match addr {
        SocketAddr::V4(_) => tokio::net::TcpSocket::new_v4()?,
        SocketAddr::V6(_) => tokio::net::TcpSocket::new_v6()?,
    };

    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let fd = socket.as_raw_fd();
        protect_raw_fd(fd);
    }

    // Finds connections that died silently, for example after switching networks.
    // Rare probes on purpose: each one wakes the radio of a phone.
    let keepalive = socket2::TcpKeepalive::new()
        .with_time(std::time::Duration::from_secs(300))
        .with_interval(std::time::Duration::from_secs(30));
    let _ = socket2::SockRef::from(&socket).set_tcp_keepalive(&keepalive);

    within(CONNECT_LIMIT, socket.connect(addr)).await
}

/// Hedefe bağlanırken yerel sistem DNS zehirlemesine (0.0.0.0 vb.) karşı güvenli genel DNS yedekli bağlantı kurucu.
async fn connect_target(host: &str, port: u16) -> Result<TcpStream, Box<dyn std::error::Error + Send + Sync>> {
    let ipv6_ok = is_ipv6_enabled();

    // 1. IP ise doğrudan bağlan
    if let Ok(ip) = host.parse::<IpAddr>() {
        if ip.is_ipv6() && !ipv6_ok {
            return Err("IPv6 fiziksel agda etkin degil".into());
        }
        return Ok(connect_to_addr(SocketAddr::new(ip, port)).await?);
    }

    // 2. Sistem DNS çözümlemesini dene (IPv4 öncelikli ve zehirlenmiş IP elemeli)
    if let Ok(addrs) = tokio::net::lookup_host((host, port)).await {
        let mut v4_candidates = Vec::new();
        let mut v6_candidates = Vec::new();
        for addr in addrs {
            let ip = addr.ip();
            if crate::tester::is_bogon_or_poisoned(&ip) {
                continue;
            }
            if ip.is_ipv4() {
                v4_candidates.push(addr);
            } else if ipv6_ok {
                v6_candidates.push(addr);
            }
        }
        for addr in v4_candidates.into_iter().chain(v6_candidates.into_iter()) {
            if let Ok(stream) = connect_to_addr(addr).await {
                return Ok(stream);
            }
        }
    }

    // 3. Sistem DNS başarısız veya zehirlenmesi varsa: Güvenli genel DNS (1.1.1.1 / 8.8.8.8) sorgula
    if let Some(resolved_ip) = resolve_via_public_dns(host).await {
        if let Ok(stream) = connect_to_addr(SocketAddr::new(resolved_ip, port)).await {
            return Ok(stream);
        }
    }

    Err(format!("Hedefe bağlanılamadı ({host}:{port})").into())
}

/// RFC 7766: DNS over TCP ile tekil sunucuya güvenli sorgu gönderir.
/// Android'de soket koruması (protect_raw_fd) ve 2 parçalı mikro-gecikmeli segmentasyon uygular.
pub async fn query_dns_tcp_raw(
    query: &[u8],
    server: SocketAddr,
) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let timeout = tokio::time::Duration::from_millis(2500);
    tokio::time::timeout(timeout, async {
        let mut stream = connect_to_addr(server).await?;
        stream.set_nodelay(true)?;

        let q_len = query.len() as u16;
        let len_bytes = q_len.to_be_bytes();

        // 2 bayt uzunluk öneki + 2ms mikro gecikme + ham payload (DPI imza kırıcı)
        stream.write_all(&len_bytes).await?;
        tokio::time::sleep(tokio::time::Duration::from_millis(2)).await;
        stream.write_all(query).await?;
        stream.flush().await?;

        // 2 bayt yanıt uzunluğu
        let resp_len = stream.read_u16().await? as usize;
        if resp_len < 12 || resp_len > 65535 {
            return Err("Geçersiz DNS yanıt uzunluğu".into());
        }

        let mut resp = vec![0u8; resp_len];
        stream.read_exact(&mut resp).await?;
        Ok(resp)
    })
    .await?
}

/// Gelen ham DNS sorgusunu (UDP 53) TCP üzerinden Cloudflare (1.1.1.1) veya Google (8.8.8.8) sunucularına iletir.
/// Operatörlerin UDP 53 transparent proxy / zehirleme filtrelerini tamamen atlatır.
pub async fn resolve_raw_dns_query_tcp(query: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let servers = [
        SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::new(1, 1, 1, 1)), 53),
        SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::new(8, 8, 8, 8)), 53),
        SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::new(1, 0, 0, 1)), 53),
    ];

    for &server in &servers {
        if let Ok(resp) = query_dns_tcp_raw(query, server).await {
            if resp.len() >= 12 {
                return Ok(resp);
            }
        }
    }

    Err("Tüm güvenli TCP DNS sunucuları başarısız oldu".into())
}

fn build_dns_a_query(host: &str) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let mut query = Vec::with_capacity(64);
    // Header: ID=0x1337, Flags=RD (0x0100), QDCOUNT=1
    query.extend_from_slice(&[0x13, 0x37, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    for label in host.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err("Geçersiz alan adı parçası".into());
        }
        query.push(label.len() as u8);
        query.extend_from_slice(label.as_bytes());
    }
    query.push(0x00);
    query.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // A, IN
    Ok(query)
}

fn parse_dns_a_response(buf: &[u8]) -> Result<IpAddr, Box<dyn std::error::Error + Send + Sync>> {
    let n = buf.len();
    if n < 12 {
        return Err("DNS yanıtı çok kısa".into());
    }

    let ancount = u16::from_be_bytes([buf[6], buf[7]]);
    if ancount == 0 {
        return Err("DNS yanıtında adres yok".into());
    }

    let mut idx = 12;
    while idx < n && buf[idx] != 0 {
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
            break;
        }
        idx += 1 + buf[idx] as usize;
    }
    if idx < n && buf[idx] == 0 {
        idx += 1;
    }
    idx += 4;

    for _ in 0..ancount {
        if idx + 10 > n {
            break;
        }
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
        } else {
            while idx < n && buf[idx] != 0 {
                idx += 1 + buf[idx] as usize;
            }
            if idx < n && buf[idx] == 0 {
                idx += 1;
            }
        }
        if idx + 10 > n {
            break;
        }
        let rtype = u16::from_be_bytes([buf[idx], buf[idx + 1]]);
        let rdlength = u16::from_be_bytes([buf[idx + 8], buf[idx + 9]]) as usize;
        idx += 10;
        if rtype == 1 && rdlength == 4 && idx + 4 <= n {
            let ip = std::net::Ipv4Addr::new(buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]);
            let ip_addr = IpAddr::V4(ip);
            if !ip.is_unspecified() && !ip.is_loopback() && !crate::tester::is_bogon_or_poisoned(&ip_addr) {
                return Ok(ip_addr);
            }
        }
        idx += rdlength;
    }

    Err("Geçerli ve zehirlenmemiş IPv4 adresi bulunamadı".into())
}

/// Hedefe DPI bölmesi uygulanıp uygulanmayacağına karar verir.
pub fn should_apply_dpi_bypass(
    host: &str,
    blacklist: Option<&Arc<std::sync::RwLock<crate::config::Blacklist>>>,
    all_sites: bool,
    passthrough_domains: &Arc<std::sync::RwLock<std::collections::HashSet<String>>>,
) -> bool {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if h.is_empty() {
        return false;
    }
    // Learned at run time, on top of the exemptions stored in the list itself.
    if passthrough_domains.read().is_ok_and(|learned| contains_domain(&learned, &h)) {
        return false;
    }
    match blacklist.and_then(|lock| lock.read().ok()) {
        Some(list) => list.targets(&h, all_sites || list.target_all()),
        None => all_sites && !is_builtin_safe_passthrough(&h),
    }
}

fn parse_dns_question(query: &[u8]) -> Option<(String, u16, usize)> {
    if query.len() < 17 {
        return None;
    }
    let qdcount = u16::from_be_bytes([query[4], query[5]]);
    if qdcount == 0 {
        return None;
    }
    let mut idx = 12usize;
    let mut labels = Vec::new();
    while idx < query.len() {
        let len = query[idx];
        if len == 0 {
            idx += 1;
            break;
        }
        if (len & 0xc0) != 0 {
            return None;
        }
        let l = len as usize;
        idx += 1;
        if idx + l > query.len() {
            return None;
        }
        labels.push(String::from_utf8_lossy(&query[idx..idx + l]).to_ascii_lowercase());
        idx += l;
    }
    if idx + 4 > query.len() || labels.is_empty() {
        return None;
    }
    let qtype = u16::from_be_bytes([query[idx], query[idx + 1]]);
    Some((labels.join("."), qtype, idx + 4))
}

fn build_empty_noerror_dns_response(query: &[u8]) -> Option<Vec<u8>> {
    let (_, _, qend) = parse_dns_question(query)?;
    let mut out = Vec::with_capacity(qend);
    out.extend_from_slice(&[
        query[0], query[1], // Transaction ID
        0x81, 0x80,         // Standard response, RD + RA, RCODE=0 (NOERROR)
        0x00, 0x01,         // QDCOUNT = 1
        0x00, 0x00,         // ANCOUNT = 0
        0x00, 0x00,         // NSCOUNT = 0
        0x00, 0x00,         // ARCOUNT = 0
    ]);
    out.extend_from_slice(&query[12..qend]);
    Some(out)
}

fn extract_ips_from_dns_response(buf: &[u8]) -> Vec<IpAddr> {
    let mut ips = Vec::new();
    let n = buf.len();
    if n < 12 {
        return ips;
    }
    let ancount = u16::from_be_bytes([buf[6], buf[7]]);
    if ancount == 0 {
        return ips;
    }
    let mut idx = 12;
    while idx < n && buf[idx] != 0 {
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
            break;
        }
        idx += 1 + buf[idx] as usize;
    }
    if idx < n && buf[idx] == 0 {
        idx += 1;
    }
    idx += 4;

    for _ in 0..ancount {
        if idx + 10 > n {
            break;
        }
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
        } else {
            while idx < n && buf[idx] != 0 {
                idx += 1 + buf[idx] as usize;
            }
            if idx < n && buf[idx] == 0 {
                idx += 1;
            }
        }
        if idx + 10 > n {
            break;
        }
        let rtype = u16::from_be_bytes([buf[idx], buf[idx + 1]]);
        let rdlength = u16::from_be_bytes([buf[idx + 8], buf[idx + 9]]) as usize;
        idx += 10;
        if rtype == 1 && rdlength == 4 && idx + 4 <= n {
            let ip = std::net::Ipv4Addr::new(buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]);
            let addr = IpAddr::V4(ip);
            if !crate::tester::is_bogon_or_poisoned(&addr) {
                ips.push(addr);
            }
        } else if rtype == 28 && rdlength == 16 && idx + 16 <= n {
            let mut bytes = [0u8; 16];
            bytes.copy_from_slice(&buf[idx..idx + 16]);
            let ip = std::net::Ipv6Addr::from(bytes);
            let addr = IpAddr::V6(ip);
            if !crate::tester::is_bogon_or_poisoned(&addr) {
                ips.push(addr);
            }
        }
        idx += rdlength;
    }
    ips
}

fn has_poisoned_a_record(buf: &[u8]) -> bool {
    let n = buf.len();
    if n < 12 {
        return false;
    }
    let ancount = u16::from_be_bytes([buf[6], buf[7]]);
    if ancount == 0 {
        return false;
    }
    let mut idx = 12;
    while idx < n && buf[idx] != 0 {
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
            break;
        }
        idx += 1 + buf[idx] as usize;
    }
    if idx < n && buf[idx] == 0 {
        idx += 1;
    }
    idx += 4;

    for _ in 0..ancount {
        if idx + 10 > n {
            break;
        }
        if (buf[idx] & 0xc0) == 0xc0 {
            idx += 2;
        } else {
            while idx < n && buf[idx] != 0 {
                idx += 1 + buf[idx] as usize;
            }
            if idx < n && buf[idx] == 0 {
                idx += 1;
            }
        }
        if idx + 10 > n {
            break;
        }
        let rtype = u16::from_be_bytes([buf[idx], buf[idx + 1]]);
        let rdlength = u16::from_be_bytes([buf[idx + 8], buf[idx + 9]]) as usize;
        idx += 10;
        if rtype == 1 && rdlength == 4 && idx + 4 <= n {
            let ip = std::net::Ipv4Addr::new(buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]);
            if crate::tester::is_bogon_or_poisoned(&IpAddr::V4(ip)) {
                return true;
            }
        }
        idx += rdlength;
    }
    false
}

/// Test veya dış çözümleyiciler için DNS wire yanıtını önbelleğe yazar.
pub fn cache_dns_wire_response(qname: &str, qtype: u16, resp: &[u8]) {
    let clean = qname.trim().trim_end_matches('.').to_ascii_lowercase();
    if clean.is_empty() || resp.len() < 12 {
        return;
    }
    if let Ok(mut cache) = dns_wire_cache().lock() {
        if cache.len() >= DNS_CACHE_MAX_ENTRIES {
            let ttl = std::time::Duration::from_secs(DNS_CACHE_TTL_SECS);
            cache.retain(|_, (_, ts)| ts.elapsed() < ttl);
            if cache.len() >= DNS_CACHE_MAX_ENTRIES {
                cache.clear();
            }
        }
        cache.insert((clean, qtype), (resp.to_vec(), Instant::now()));
    }
}

fn lookup_dns_wire_cache(qname: &str, qtype: u16, txid: [u8; 2]) -> Option<Vec<u8>> {
    let clean = qname.trim().trim_end_matches('.').to_ascii_lowercase();
    let ttl = std::time::Duration::from_secs(DNS_CACHE_TTL_SECS);
    if let Ok(mut cache) = dns_wire_cache().lock() {
        if let Some((resp, ts)) = cache.get(&(clean.clone(), qtype)) {
            if ts.elapsed() < ttl && resp.len() >= 12 {
                let mut cloned = resp.clone();
                cloned[0] = txid[0];
                cloned[1] = txid[1];
                return Some(cloned);
            }
            cache.remove(&(clean, qtype));
        }
    }
    None
}

async fn resolve_upstream_dns_wire(query: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let total_timeout = tokio::time::Duration::from_millis(1500);
    let q_doh = query.to_vec();
    let q_tcp = query.to_vec();

    let doh_task = async move {
        if let Some(doh) = DOH_RESOLVER.get() {
            let res = tokio::task::spawn_blocking(move || doh(&q_doh)).await.ok().flatten();
            if let Some(resp) = res {
                if resp.len() >= 12 && !has_poisoned_a_record(&resp) {
                    return Some(resp);
                }
            }
        }
        None
    };

    let tcp_task = async move {
        let s1 = SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::new(1, 1, 1, 1)), 53);
        let s2 = SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::new(8, 8, 8, 8)), 53);
        let f1 = tokio::time::timeout(tokio::time::Duration::from_millis(1200), query_dns_tcp_raw(&q_tcp, s1));
        let f2 = tokio::time::timeout(tokio::time::Duration::from_millis(1200), query_dns_tcp_raw(&q_tcp, s2));
        tokio::pin!(f1);
        tokio::pin!(f2);
        tokio::select! {
            r1 = &mut f1 => {
                if let Ok(Ok(resp)) = r1 {
                    if resp.len() >= 12 && !has_poisoned_a_record(&resp) {
                        return Some(resp);
                    }
                }
                if let Ok(Ok(resp)) = f2.await {
                    if resp.len() >= 12 && !has_poisoned_a_record(&resp) {
                        return Some(resp);
                    }
                }
                None
            }
            r2 = &mut f2 => {
                if let Ok(Ok(resp)) = r2 {
                    if resp.len() >= 12 && !has_poisoned_a_record(&resp) {
                        return Some(resp);
                    }
                }
                if let Ok(Ok(resp)) = f1.await {
                    if resp.len() >= 12 && !has_poisoned_a_record(&resp) {
                        return Some(resp);
                    }
                }
                None
            }
        }
    };

    let winner = tokio::time::timeout(total_timeout, async move {
        tokio::pin!(doh_task);
        tokio::pin!(tcp_task);
        tokio::select! {
            d = &mut doh_task => {
                if let Some(resp) = d {
                    return Some(resp);
                }
                tcp_task.await
            }
            t = &mut tcp_task => {
                if let Some(resp) = t {
                    return Some(resp);
                }
                doh_task.await
            }
        }
    })
    .await
    .ok()
    .flatten();

    winner.ok_or_else(|| "Tum guvenli DNS cozumleyicileri basarisiz oldu".into())
}

/// DNS wire sorgusunu (Type 28/65 filtresi + LRU önbellek + DoH/TCP-53) çözümler.
pub async fn resolve_dns_wire_query(
    query: &[u8],
    ipv6_enabled: bool,
    stats: Option<&ProxyStats>,
) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let Some((qname, qtype, _)) = parse_dns_question(query) else {
        return resolve_raw_dns_query_tcp(query).await;
    };

    // HTTPS (65) / SVCB (64) kayıtları ECH + HTTP/3 QUIC zorlaması ürettiğinden boş NOERROR ile ECH/QUIC kapatılır.
    if qtype == 65 || qtype == 64 {
        if let Some(resp) = build_empty_noerror_dns_response(query) {
            return Ok(resp);
        }
    }

    // Fiziksel ağda küresel IPv6 yoksa AAAA (28) sorgularını anında boş NOERROR ile kapat.
    if !ipv6_enabled && qtype == 28 {
        if let Some(resp) = build_empty_noerror_dns_response(query) {
            return Ok(resp);
        }
    }

    if let Some(cached) = lookup_dns_wire_cache(&qname, qtype, [query[0], query[1]]) {
        if let Some(st) = stats {
            for ip in extract_ips_from_dns_response(&cached) {
                st.record_ip_domain(ip, &qname);
            }
        }
        return Ok(cached);
    }

    match resolve_upstream_dns_wire(query).await {
        Ok(resp) => {
            cache_dns_wire_response(&qname, qtype, &resp);
            if let Some(st) = stats {
                for ip in extract_ips_from_dns_response(&resp) {
                    st.record_ip_domain(ip, &qname);
                }
            }
            Ok(resp)
        }
        Err(e) => {
            if let Some(st) = stats {
                st.record_failure(&qname, "DNS", &e.to_string(), false);
            }
            Err(e)
        }
    }
}

/// Cloudflare (1.1.1.1) veya Google (8.8.8.8) güvenli TCP DNS üzerinden A kaydı çözümleyici
async fn resolve_via_public_dns(host: &str) -> Option<IpAddr> {
    if let Ok(query) = build_dns_a_query(host) {
        if let Ok(resp) = resolve_raw_dns_query_tcp(&query).await {
            if let Ok(ip) = parse_dns_a_response(&resp) {
                return Some(ip);
            }
        }
    }

    // UDP Fallback
    for server in &["1.1.1.1:53", "8.8.8.8:53", "1.0.0.1:53"] {
        if let Ok(ip) = query_dns_udp(host, server).await {
            return Some(ip);
        }
    }
    None
}

async fn query_dns_udp(host: &str, dns_server: &str) -> Result<IpAddr, Box<dyn std::error::Error + Send + Sync>> {
    let mut query = Vec::with_capacity(64);
    query.extend_from_slice(&[0x13, 0x37, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    for label in host.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err("Geçersiz alan adı parçası".into());
        }
        query.push(label.len() as u8);
        query.extend_from_slice(label.as_bytes());
    }
    query.push(0x00);
    query.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);

    let socket = tokio::net::UdpSocket::bind("0.0.0.0:0").await?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        protect_raw_fd(socket.as_raw_fd());
    }
    socket.connect(dns_server).await?;
    socket.send(&query).await?;

    let mut buf = [0u8; 512];
    let n = tokio::time::timeout(tokio::time::Duration::from_millis(1500), socket.recv(&mut buf)).await??;
    if n < 12 {
        return Err("DNS yanıtı çok kısa".into());
    }

    parse_dns_a_response(&buf[..n])
}

/// RFC 1928 SOCKS5 El Sıkışması ve Tünelleme
async fn handle_socks5(
    stream: &mut TcpStream,
    stats: &Arc<ProxyStats>,
    client_ip: IpAddr,
    runtime: ProxyRuntime,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 1. Kimlik doğrulama yöntemi anlaşması
    let ver = stream.read_u8().await?;
    if ver != 0x05 {
        return Err("Geçersiz SOCKS sürümü".into());
    }
    let nmethods = stream.read_u8().await?;
    let mut methods = vec![0u8; nmethods as usize];
    stream.read_exact(&mut methods).await?;

    // Parolasız / NO_AUTH (0x00) yanıtı
    stream.write_all(&[0x05, 0x00]).await?;

    // 2. İstek paketi (VER, CMD, RSV, ATYP, DST.ADDR, DST.PORT)
    let req_ver = stream.read_u8().await?;
    let cmd = stream.read_u8().await?;
    let _rsv = stream.read_u8().await?;
    let atyp = stream.read_u8().await?;

    if req_ver != 0x05 {
        return Err("Geçersiz SOCKS sürümü".into());
    }

    if cmd == 0x03 {
        // UDP ASSOCIATE (RFC 1928) - Android DNS ve UDP trafiği için
        match atyp {
            0x01 => {
                let mut ip = [0u8; 4];
                stream.read_exact(&mut ip).await?;
                let _port = stream.read_u16().await?;
            }
            0x04 => {
                let mut ip = [0u8; 16];
                stream.read_exact(&mut ip).await?;
                let _port = stream.read_u16().await?;
            }
            0x03 => {
                let len = stream.read_u8().await? as usize;
                let mut domain = vec![0u8; len];
                stream.read_exact(&mut domain).await?;
                let _port = stream.read_u16().await?;
            }
            _ => return Err("Geçersiz SOCKS5 adres tipi".into()),
        }

        return handle_socks5_udp(stream, stats, client_ip, runtime.block_quic.clone()).await;
    }

    if cmd != 0x01 {
        // Yalnızca TCP CONNECT (0x01) ve UDP ASSOCIATE (0x03) desteklenir
        stream.write_all(&[0x05, 0x07, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await?;
        return Err("Yalnızca TCP CONNECT ve UDP ASSOCIATE desteklenir".into());
    }

    let target_host = match atyp {
        0x01 => {
            // IPv4 (4 bayt)
            let mut ip = [0u8; 4];
            stream.read_exact(&mut ip).await?;
            std::net::Ipv4Addr::from(ip).to_string()
        }
        0x03 => {
            // Domain adı (uzunluk + string)
            let len = stream.read_u8().await? as usize;
            let mut domain = vec![0u8; len];
            stream.read_exact(&mut domain).await?;
            String::from_utf8_lossy(&domain).to_string()
        }
        0x04 => {
            // IPv6 (16 bayt)
            let mut ip = [0u8; 16];
            stream.read_exact(&mut ip).await?;
            std::net::Ipv6Addr::from(ip).to_string()
        }
        _ => return Err("Geçersiz SOCKS5 adres tipi".into()),
    };

    let target_port = stream.read_u16().await?;

    // Hedef sunucuya güvenli DNS ve yerel sistem üzerinden bağlan
    let outbound = match connect_target(&target_host, target_port).await {
        Ok(s) => s,
        Err(e) => {
            if let Some(dom) = stats.lookup_domain_by_ip_str(&target_host) {
                stats.record_failure(&dom, "CONNECT", &e.to_string(), false);
            } else if target_host.parse::<IpAddr>().is_err() {
                stats.record_failure(&target_host, "CONNECT", &e.to_string(), false);
            }
            stream.write_all(&[0x05, 0x05, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await?;
            return Err("Hedefe bağlanılamadı".into());
        }
    };

    // Bağlantı başarılı yanıtı ver (0x00)
    stream.write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await?;

    let display_host = stats
        .lookup_domain_by_ip_str(&target_host)
        .unwrap_or_else(|| target_host.clone());
    stats.on_client_target(client_ip, &format!("{display_host}:{target_port}"));

    // İki yönlü boru (bidirectional copy)
    tunnel_bidirectional(stream, outbound, stats, client_ip, runtime).await
}

/// RFC 1928 SOCKS5 UDP ASSOCIATE Rölesi (Android TUN DNS ve UDP trafiği için)
async fn handle_socks5_udp(
    stream: &mut TcpStream,
    stats: &Arc<ProxyStats>,
    client_ip: IpAddr,
    block_quic: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 1. İstemcinin (hevtunnel) UDP paketlerini göndereceği yerel dinleme soketi
    let local_udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
    let bound_port = local_udp.local_addr()?.port();

    // 2. Dış internete doğrudan çıkacak soket (Anticore muafiyeti sayesinde gerçek ağa gider)
    let outbound_udp = tokio::net::UdpSocket::bind("0.0.0.0:0").await?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        protect_raw_fd(outbound_udp.as_raw_fd());
    }

    // 3. İstemciye BND.ADDR=127.0.0.1 ve BND.PORT bilgisini başarıyla (0x00) dön
    let mut resp = vec![0x05, 0x00, 0x00, 0x01, 127, 0, 0, 1];
    resp.extend_from_slice(&bound_port.to_be_bytes());
    stream.write_all(&resp).await?;

    stats.on_client_target(client_ip, "udp:associate");

    let local_udp = Arc::new(local_udp);
    let outbound_udp = Arc::new(outbound_udp);
    let client_addr_slot: Arc<Mutex<Option<SocketAddr>>> = Arc::new(Mutex::new(None));

    let l2o_local = local_udp.clone();
    let l2o_outbound = outbound_udp.clone();
    let l2o_slot = client_addr_slot.clone();
    let stats_l2o = stats.clone();

    // Görev A: İstemciden (hevtunnel) gelen UDP paketlerini dış hedefe aktar
    let client_to_remote = async move {
        let mut buf = vec![0u8; 65535];
        loop {
            let (n, src) = match l2o_local.recv_from(&mut buf).await {
                Ok(res) => res,
                Err(_) => break,
            };
            if let Ok(mut lock) = l2o_slot.lock() {
                *lock = Some(src);
            }

            if n < 10 {
                continue;
            }

            // RFC 1928 UDP Paket Başlığı:
            // +----+------+------+----------+----------+----------+
            // |RSV | FRAG | ATYP | DST.ADDR | DST.PORT |   DATA   |
            // +----+------+------+----------+----------+----------+
            // | 2  |  1   |  1   | Variable |    2     | Variable |
            let atyp = buf[3];
            let (target_addr, data_offset) = match atyp {
                0x01 => {
                    if n < 10 { continue; }
                    let ip = std::net::Ipv4Addr::new(buf[4], buf[5], buf[6], buf[7]);
                    let port = u16::from_be_bytes([buf[8], buf[9]]);
                    (SocketAddr::new(IpAddr::V4(ip), port), 10)
                }
                0x04 => {
                    if n < 22 { continue; }
                    let mut ip_bytes = [0u8; 16];
                    ip_bytes.copy_from_slice(&buf[4..20]);
                    let ip = std::net::Ipv6Addr::from(ip_bytes);
                    let port = u16::from_be_bytes([buf[20], buf[21]]);
                    (SocketAddr::new(IpAddr::V6(ip), port), 22)
                }
                0x03 => {
                    let len = buf[4] as usize;
                    if n < 7 + len { continue; }
                    let domain = String::from_utf8_lossy(&buf[5..5 + len]);
                    let port = u16::from_be_bytes([buf[5 + len], buf[6 + len]]);
                    if let Ok(mut addrs) = tokio::net::lookup_host(format!("{domain}:{port}")).await {
                        if let Some(addr) = addrs.next() {
                            (addr, 7 + len)
                        } else {
                            continue;
                        }
                    } else {
                        continue;
                    }
                }
                _ => continue,
            };

            let payload = &buf[data_offset..n];

            // DNS sorguları (Port 53): Type 28/65 filtresi + LRU önbellek + DoH/TCP-53
            if target_addr.port() == 53 {
                let l2o_local = l2o_local.clone();
                let l2o_outbound = l2o_outbound.clone();
                let stats_l2o = stats_l2o.clone();
                let payload_vec = payload.to_vec();
                tokio::spawn(async move {
                    if let Ok(resp_bytes) =
                        resolve_dns_wire_query(&payload_vec, is_ipv6_enabled(), Some(&stats_l2o)).await
                    {
                        let mut out_pkt = Vec::with_capacity(32 + resp_bytes.len());
                        out_pkt.extend_from_slice(&[0x00, 0x00, 0x00]); // RSV (2) + FRAG (1)
                        match target_addr {
                            SocketAddr::V4(v4) => {
                                out_pkt.push(0x01); // ATYP IPv4
                                out_pkt.extend_from_slice(&v4.ip().octets());
                                out_pkt.extend_from_slice(&v4.port().to_be_bytes());
                            }
                            SocketAddr::V6(v6) => {
                                out_pkt.push(0x04); // ATYP IPv6
                                out_pkt.extend_from_slice(&v6.ip().octets());
                                out_pkt.extend_from_slice(&v6.port().to_be_bytes());
                            }
                        }
                        out_pkt.extend_from_slice(&resp_bytes);
                        let _ = l2o_local.send_to(&out_pkt, src).await;
                        stats_l2o.bytes_transferred.fetch_add((payload_vec.len() + resp_bytes.len()) as u64, Ordering::Relaxed);
                        stats_l2o.on_client_bytes(client_ip, (payload_vec.len() + resp_bytes.len()) as u64);
                    } else if target_addr.is_ipv4() {
                        // Güvenli çözümleyiciler başarısız olursa ve hedef IPv4 ise düz UDP dene
                        let _ = l2o_outbound.send_to(&payload_vec, target_addr).await;
                    }
                });
                continue;
            }

            // QUIC (UDP 443) engellemesi: ayar açıksa tarayıcıyı TCP TLS 1.3 tüneline zorlar.
            if target_addr.port() == 443 && block_quic.load(Ordering::Relaxed) {
                continue;
            }

            if target_addr.is_ipv4() && l2o_outbound.send_to(payload, target_addr).await.is_ok() {
                stats_l2o.bytes_transferred.fetch_add(payload.len() as u64, Ordering::Relaxed);
                stats_l2o.on_client_bytes(client_ip, payload.len() as u64);
            }
        }
    };

    // Görev B: Dış hedeften gelen yanıtları RFC 1928 başlığıyla istemciye geri aktar
    let o2l_local = local_udp.clone();
    let o2l_outbound = outbound_udp.clone();
    let o2l_slot = client_addr_slot.clone();
    let stats_o2l = stats.clone();

    let remote_to_client = async move {
        let mut in_buf = vec![0u8; 65535];
        let mut out_pkt = Vec::with_capacity(65535);

        loop {
            let (n, remote_src) = match o2l_outbound.recv_from(&mut in_buf).await {
                Ok(res) => res,
                Err(_) => break,
            };

            let client_dest = {
                let lock = o2l_slot.lock().ok();
                lock.and_then(|l| *l)
            };

            if let Some(dest) = client_dest {
                out_pkt.clear();
                out_pkt.extend_from_slice(&[0x00, 0x00, 0x00]); // RSV (2) + FRAG (1)
                match remote_src {
                    SocketAddr::V4(v4) => {
                        out_pkt.push(0x01); // ATYP IPv4
                        out_pkt.extend_from_slice(&v4.ip().octets());
                        out_pkt.extend_from_slice(&v4.port().to_be_bytes());
                    }
                    SocketAddr::V6(v6) => {
                        out_pkt.push(0x04); // ATYP IPv6
                        out_pkt.extend_from_slice(&v6.ip().octets());
                        out_pkt.extend_from_slice(&v6.port().to_be_bytes());
                    }
                }
                out_pkt.extend_from_slice(&in_buf[..n]);

                if o2l_local.send_to(&out_pkt, dest).await.is_ok() {
                    stats_o2l.bytes_transferred.fetch_add(n as u64, Ordering::Relaxed);
                    stats_o2l.on_client_bytes(client_ip, n as u64);
                }
            }
        }
    };

    // Görev C: TCP kontrol kanalı bağlantısı koptuğunda (EOF veya hata) UDP tünelini sonlandır
    let wait_disconnect = async {
        let mut b = [0u8; 64];
        loop {
            match stream.read(&mut b).await {
                Ok(0) | Err(_) => break,
                Ok(_) => continue,
            }
        }
    };

    tokio::select! {
        _ = client_to_remote => {},
        _ = remote_to_client => {},
        _ = wait_disconnect => {},
    }

    Ok(())
}

/// HTTP CONNECT Tünelleme, PAC Sunumu, Doğrulama/Durum Sayfası ve Düz HTTP Proxy
async fn handle_http(
    stream: &mut TcpStream,
    stats: &Arc<ProxyStats>,
    lan_ip: &str,
    proxy_port: u16,
    client_ip: IpAddr,
    runtime: ProxyRuntime,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut buf = vec![0u8; 8192];
    let n = stream.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }

    let req_str = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_str.lines().next().unwrap_or_default();
    let parts: Vec<&str> = first_line.split_whitespace().collect();

    // 1. PAC (Proxy Auto-Config) sorgusu kontrolü
    if first_line.starts_with("GET /anticore.pac") || first_line.starts_with("GET /pac") {
        let pac_content = format!(
            "function FindProxyForURL(url, host) {{\n  return \"PROXY {lan_ip}:{proxy_port}; DIRECT\";\n}}\n"
        );
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/x-ns-proxy-autoconfig\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            pac_content.len(),
            pac_content
        );
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    // 2. Canlı Doğrulama / Test Sayfası (Mobil cihaz veya tarayıcıdan http://ip:port veya /status açıldığında)
    if parts.len() >= 2
        && (parts[1] == "/" || parts[1] == "/status" || parts[1] == "/anticore-status")
        && (parts[0] == "GET" || parts[0] == "HEAD")
    {
        let html = format!(
            r#"<!DOCTYPE html>
<html lang="tr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Anticore LAN Proxy</title>
  <style>
    body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #090b0e; color: #e1e7ec; display: flex; align-items: center; justify-content: center; min-height: 100vh; margin: 0; padding: 20px; box-sizing: border-box; }}
    .card {{ background: #12171e; border: 1px solid #202b38; border-radius: 16px; padding: 32px; max-width: 480px; width: 100%; box-shadow: 0 20px 40px rgba(0,0,0,0.5); text-align: center; }}
    .badge {{ display: inline-flex; align-items: center; gap: 8px; background: rgba(16, 185, 129, 0.15); color: #10b981; border: 1px solid rgba(16, 185, 129, 0.3); border-radius: 9999px; padding: 6px 16px; font-size: 13px; font-weight: 600; margin-bottom: 20px; }}
    .dot {{ width: 8px; height: 8px; border-radius: 50%; background: #10b981; box-shadow: 0 0 10px #10b981; }}
    h1 {{ font-size: 20px; margin: 0 0 10px; color: #ffffff; }}
    p {{ font-size: 14px; color: #94a3b8; line-height: 1.6; margin: 0 0 24px; }}
    .info-box {{ background: #0b0f14; border: 1px solid #1a232f; border-radius: 10px; padding: 14px; text-align: left; font-family: monospace; font-size: 13px; color: #cbd5e1; margin-bottom: 20px; }}
    .info-row {{ display: flex; justify-content: space-between; margin-bottom: 6px; }}
    .info-row:last-child {{ margin-bottom: 0; }}
    .info-label {{ color: #64748b; }}
    .footer {{ font-size: 11px; color: #475569; }}
  </style>
</head>
<body>
  <div class="card">
    <div class="badge"><span class="dot"></span> PROXY AKTİF &amp; BAĞLI</div>
    <h1>Anticore Ağ Paylaşımı</h1>
    <p>Bu cihaz Anticore DPI korumalı yerel ağ proxy sunucusuna başarıyla bağlandı. İnternet trafiğiniz yerel motor üzerinden filtrelenerek korunmaktadır.</p>
    <div class="info-box">
      <div class="info-row"><span class="info-label">İstemci IP:</span> <span>{client_ip}</span></div>
      <div class="info-row"><span class="info-label">Proxy Sunucu:</span> <span>{lan_ip}:{proxy_port}</span></div>
      <div class="info-row"><span class="info-label">Protokol:</span> <span>HTTP / HTTPS / SOCKS5</span></div>
      <div class="info-row"><span class="info-label">Durum:</span> <span style="color:#10b981;">Devrede (200 OK)</span></div>
    </div>
    <div class="footer">Anticore Network Security Engine &copy; Monolith Works</div>
  </div>
</body>
</html>"#
        );
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html.len(),
            html
        );
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    // 3. HTTP CONNECT yöntemi (HTTPS tünelleri için standart)
    if first_line.starts_with("CONNECT ") {
        if parts.len() < 2 {
            return Err("Bozuk CONNECT satırı".into());
        }
        let target = parts[1];
        let (host, port) = if let Some((h, p)) = target.split_once(':') {
            (h, p.parse::<u16>().unwrap_or(443))
        } else {
            (target, 443)
        };

        // Hedefe yerel makineden güvenli DNS yedekli bağlan
        let outbound = match connect_target(host, port).await {
            Ok(s) => s,
            Err(e) => {
                let label = stats.lookup_domain_by_ip_str(host).unwrap_or_else(|| host.to_string());
                stats.record_failure(&label, "CONNECT", &e.to_string(), false);
                stream.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n").await?;
                return Err("Hedefe bağlanılamadı".into());
            }
        };

        // 200 Connection Established yanıtı ver
        stream.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").await?;

        let display_host = stats.lookup_domain_by_ip_str(host).unwrap_or_else(|| host.to_string());
        stats.on_client_target(client_ip, &format!("{display_host}:{port}"));

        tunnel_bidirectional(stream, outbound, stats, client_ip, runtime).await
    } else if parts.len() >= 2 {
        // 4. Düz HTTP Proxy (GET http://example.com/path veya GET /path ile Host: example.com)
        // iOS ve Android captive portal / internet erişim kontrolü (generate_204, hotspot-detect) düz HTTP kullanır.
        let method = parts[0];
        let uri = parts[1];
        let version = parts.get(2).copied().unwrap_or("HTTP/1.1");

        let (target_host, target_port, path_part) = if let Some(after) = uri.strip_prefix("http://") {
            let (hp, p) = match after.split_once('/') {
                Some((h, path)) => (h, format!("/{path}")),
                None => (after, "/".to_string()),
            };
            let (h, p_num) = if let Some((host_str, port_str)) = hp.split_once(':') {
                (host_str.to_string(), port_str.parse::<u16>().unwrap_or(80))
            } else {
                (hp.to_string(), 80)
            };
            (h, p_num, p)
        } else {
            // Bağıl URI: Host başlığını bul
            let mut host_header: Option<String> = None;
            for line in req_str.lines().skip(1) {
                if line.is_empty() || line == "\r" {
                    break;
                }
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("host") {
                        host_header = Some(v.trim().to_string());
                        break;
                    }
                }
            }

            let Some(hh) = host_header else {
                stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\nHost header required").await?;
                return Err("Düz HTTP isteğinde Host başlığı bulunamadı".into());
            };

            let (h, p_num) = if let Some((host_str, port_str)) = hh.split_once(':') {
                (host_str.to_string(), port_str.parse::<u16>().unwrap_or(80))
            } else {
                (hh, 80)
            };
            (h, p_num, uri.to_string())
        };

        // Hedefe yerel makineden güvenli DNS yedekli bağlan
        let mut outbound = match connect_target(&target_host, target_port).await {
            Ok(s) => s,
            Err(e) => {
                let label = stats
                    .lookup_domain_by_ip_str(&target_host)
                    .unwrap_or_else(|| target_host.clone());
                stats.record_failure(&label, "CONNECT", &e.to_string(), false);
                stream.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n").await?;
                return Err("Hedefe bağlanılamadı".into());
            }
        };

        let display_host = stats
            .lookup_domain_by_ip_str(&target_host)
            .unwrap_or_else(|| target_host.clone());
        stats.on_client_target(client_ip, &format!("{display_host}:{target_port}"));

        // İstek satırını origin-form (bağıl /path) formatına çevir ve kalan başlıklarla birlikte gönder
        let mut first_line_end = 0;
        if let Some(pos) = req_str.find("\r\n") {
            first_line_end = pos + 2;
        } else if let Some(pos) = req_str.find('\n') {
            first_line_end = pos + 1;
        }

        if first_line_end > 0 && first_line_end <= n {
            let rewritten_first_line = format!("{method} {path_part} {version}\r\n");
            outbound.write_all(rewritten_first_line.as_bytes()).await?;
            outbound.write_all(&buf[first_line_end..n]).await?;
        } else {
            outbound.write_all(&buf[..n]).await?;
        }

        tunnel_bidirectional(stream, outbound, stats, client_ip, runtime).await
    } else {
        stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await?;
        Ok(())
    }
}

/// TLS ClientHello için cerrahi çoklu bölme kesim noktalarını hesaplar.
/// Türkiye mobil ve sabit hatlarında (Türk Telekom, Superonline, Turkcell, Vodafone, TurkNet)
/// tekil `Fixed(2)` kesimi SNI metnini ikinci segmentte bütün bıraktığı için,
/// kayıt başlığı (`2`), SNI uzantı başlığı (`sni_offset - 9`) ve SNI ortası (`sni_offset + sni_len / 2`)
/// kesimlerini her zaman birleştirir.
fn compute_tls_split_cuts(
    payload: &[u8],
    info: &crate::tls::ClientHelloInfo,
    steps: &[crate::strategy::Step],
) -> Vec<usize> {
    let mut cuts = Vec::with_capacity(6);

    for step in steps {
        match step {
            crate::strategy::Step::MultiSplit { positions } => {
                for &pos in positions {
                    if pos > 0 && pos < payload.len() {
                        cuts.push(pos);
                    }
                }
            }
            crate::strategy::Step::FragmentTls { mode } => {
                if let Some(off) = crate::tls::find_split_offset(payload, mode) {
                    if off > 0 && off < payload.len() {
                        cuts.push(off);
                    }
                }
            }
            _ => {}
        }
    }

    if payload.len() > 2 {
        cuts.push(2);
    }
    if info.sni_offset > 9 && info.sni_offset - 9 < payload.len() {
        cuts.push(info.sni_offset - 9);
    }
    let mid = info.sni_offset + (info.sni_len / 2);
    if mid > 2 && mid < payload.len() {
        cuts.push(mid);
    }

    cuts.retain(|&p| p > 0 && p < payload.len());
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

/// Why the client-to-server direction stopped.
enum UploadEnd {
    ClientLost,
    /// The download direction sees the same failure and reports it.
    ServerLost,
}

impl From<std::io::Error> for UploadEnd {
    fn from(_: std::io::Error) -> Self {
        Self::ServerLost
    }
}

/// İstemci ile hedef sunucu arasında iki yönlü şeffaf veri transferi ve DPI bypass koruması.
async fn tunnel_bidirectional(
    client: &mut TcpStream,
    mut outbound: TcpStream,
    stats: &Arc<ProxyStats>,
    client_ip: IpAddr,
    runtime: ProxyRuntime,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = outbound.set_nodelay(true);
    let (mut c_read, mut c_write) = client.split();
    let (mut o_read, mut o_write) = outbound.split();

    let split_tls_domain: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let stats_c = stats.clone();
    let runtime_c = runtime.clone();
    let split_dom_c = split_tls_domain.clone();
    let c_to_o = async move {
        let mut buf = vec![0u8; 16384];
        let mut first_packet = true;

        loop {
            let mut n = c_read.read(&mut buf).await.map_err(|_| UploadEnd::ClientLost)?;
            if n == 0 {
                break;
            }

            if first_packet {
                first_packet = false;
                // Parçalı gelen büyük Post-Quantum/Kyber TLS ClientHello kaydını tek karede birleştir
                if n >= 5 && buf[0] == 0x16 && buf[1] == 0x03 && buf[2] <= 0x04 {
                    let rec_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
                    let record_total = 5 + rec_len;
                    if record_total > n && record_total <= 8192 {
                        let deadline =
                            tokio::time::Instant::now() + CLIENT_HELLO_WINDOW;
                        while n < record_total {
                            let remain =
                                deadline.saturating_duration_since(tokio::time::Instant::now());
                            if remain.is_zero() {
                                break;
                            }
                            match tokio::time::timeout(
                                remain,
                                c_read.read(&mut buf[n..record_total]),
                            )
                            .await
                            {
                                Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
                                Ok(Ok(more)) => n += more,
                            }
                        }
                    }
                }

                let payload = &buf[..n];
                let all_sites_on = runtime_c.all_sites.load(Ordering::Relaxed);

                // 1) TLS ClientHello parçalama (muafiyet ve hedef listesi denetimiyle)
                if let Some(info) = crate::tls::parse_client_hello(payload) {
                    let sni_domain = info
                        .sni(payload)
                        .and_then(|b| std::str::from_utf8(b).ok())
                        .map(|s| s.trim().trim_end_matches('.').to_ascii_lowercase());

                    let apply_bypass = if let Some(ref dom) = sni_domain {
                        should_apply_dpi_bypass(
                            dom,
                            runtime_c.blacklist.as_ref(),
                            all_sites_on,
                            &runtime_c.passthrough_domains,
                        )
                    } else {
                        false
                    };

                    if apply_bypass {
                        if let Some(dom) = sni_domain {
                            if let Ok(mut lock) = split_dom_c.lock() {
                                *lock = Some(dom);
                            }
                        }
                        let cuts = compute_tls_split_cuts(payload, &info, &runtime_c.steps);

                        let mut prev = 0;
                        for &cut in &cuts {
                            if cut > prev && cut <= payload.len() {
                                o_write.write_all(&payload[prev..cut]).await?;
                                let _ = o_write.flush().await;
                                tokio::time::sleep(tokio::time::Duration::from_millis(3)).await;
                                prev = cut;
                            }
                        }
                        if prev < payload.len() {
                            o_write.write_all(&payload[prev..]).await?;
                            let _ = o_write.flush().await;
                        }
                    } else {
                        o_write.write_all(payload).await?;
                        let _ = o_write.flush().await;
                    }
                } else if let Some(http_info) = crate::tls::parse_http_host(payload) {
                    // 2) HTTP Host başlığını parçalama
                    let host_str = std::str::from_utf8(
                        &payload[http_info.host_offset..http_info.host_offset + http_info.host_len],
                    )
                    .unwrap_or("")
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();

                    let apply_bypass = should_apply_dpi_bypass(
                        &host_str,
                        runtime_c.blacklist.as_ref(),
                        all_sites_on,
                        &runtime_c.passthrough_domains,
                    );

                    if apply_bypass {
                        let split_pt =
                            (http_info.host_offset + http_info.host_len / 2).min(n - 1).max(1);
                        o_write.write_all(&payload[..split_pt]).await?;
                        let _ = o_write.flush().await;
                        tokio::time::sleep(tokio::time::Duration::from_millis(3)).await;
                        o_write.write_all(&payload[split_pt..]).await?;
                        let _ = o_write.flush().await;
                    } else {
                        o_write.write_all(payload).await?;
                    }
                } else {
                    o_write.write_all(payload).await?;
                }
            } else {
                o_write.write_all(&buf[..n]).await?;
            }

            stats_c.bytes_transferred.fetch_add(n as u64, Ordering::Relaxed);
            stats_c.on_client_bytes(client_ip, n as u64);
        }
        o_write.shutdown().await?;
        Ok::<(), UploadEnd>(())
    };

    let stats_o = stats.clone();
    let runtime_o = runtime.clone();
    let split_dom_o = split_tls_domain.clone();
    let o_to_c = async move {
        let mut buf = vec![0u8; 16384];
        let mut total = 0u64;
        let mut got_server_hello = false;
        let mut saw_fatal_tls_alert = false;
        let mut broken = false;

        loop {
            let n = match o_read.read(&mut buf).await {
                Ok(0) => break,
                Err(_) => {
                    broken = true;
                    break;
                }
                Ok(n) => n,
            };
            if !got_server_hello {
                if buf[0] == 0x16 {
                    got_server_hello = true;
                } else if total == 0 && n >= 6 && buf[0] == 0x15 && buf[5] == 0x02 {
                    saw_fatal_tls_alert = true;
                }
            }
            if c_write.write_all(&buf[..n]).await.is_err() {
                broken = true;
                break;
            }
            total += n as u64;
            stats_o.bytes_transferred.fetch_add(n as u64, Ordering::Relaxed);
            stats_o.on_client_bytes(client_ip, n as u64);
        }

        if !got_server_hello && (total == 0 || saw_fatal_tls_alert) {
            if let Some(domain) = split_dom_o.lock().ok().and_then(|g| g.clone()) {
                if let Ok(mut set) = runtime_o.passthrough_domains.write() {
                    set.insert(domain.clone());
                }
                stats_o.record_failure(
                    &domain,
                    "TLS_HANDSHAKE",
                    "Bolunmus TLS el sikismasi reddedildi; otomatik duz gecise alindi",
                    true,
                );
            }
        }

        if broken || c_write.shutdown().await.is_err() {
            return Err(());
        }
        Ok(())
    };

    // A clean end of one direction is a half-close and the other one continues.
    // A broken connection ends both, or its sockets would stay open for good.
    let upload = async {
        match c_to_o.await {
            Err(UploadEnd::ClientLost) => Err(()),
            Ok(()) | Err(UploadEnd::ServerLost) => Ok(()),
        }
    };
    let _ = tokio::try_join!(upload, o_to_c);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pac_fetch() {
        let config = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "192.168.1.50".into(),
            steps: Vec::new(),
            ..Default::default()
        };
        let mut proxy = LanProxy::new(config);
        proxy.start().await.expect("Proxy başlatılmalı");
        let port = proxy.bound_port().expect("Port atanmalı");

        let mut client = TcpStream::connect(("127.0.0.1", port)).await.expect("Bağlanabilmeli");
        client.write_all(b"GET /anticore.pac HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await.unwrap();

        let mut resp = vec![0u8; 1024];
        let n = client.read(&mut resp).await.unwrap();
        let resp_str = String::from_utf8_lossy(&resp[..n]);

        assert!(resp_str.contains("HTTP/1.1 200 OK"));
        assert!(resp_str.contains("application/x-ns-proxy-autoconfig"));
        assert!(resp_str.contains("PROXY 192.168.1.50:"));

        proxy.stop();
    }

    #[tokio::test]
    async fn test_status_page_fetch() {
        let config = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "192.168.1.50".into(),
            steps: Vec::new(),
            ..Default::default()
        };
        let mut proxy = LanProxy::new(config);
        proxy.start().await.expect("Proxy başlatılmalı");
        let port = proxy.bound_port().expect("Port atanmalı");

        let mut client = TcpStream::connect(("127.0.0.1", port)).await.expect("Bağlanabilmeli");
        client.write_all(b"GET /status HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await.unwrap();

        let mut resp = vec![0u8; 2048];
        let n = client.read(&mut resp).await.unwrap();
        let resp_str = String::from_utf8_lossy(&resp[..n]);

        assert!(resp_str.contains("HTTP/1.1 200 OK"));
        assert!(resp_str.contains("Anticore Ağ Paylaşımı"));
        assert!(resp_str.contains("PROXY AKTİF"));

        proxy.stop();
    }

    #[tokio::test]
    async fn test_socks5_handshake() {
        let config = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        };
        let mut proxy = LanProxy::new(config);
        proxy.start().await.expect("Proxy başlatılmalı");
        let port = proxy.bound_port().expect("Port atanmalı");

        let mut client = TcpStream::connect(("127.0.0.1", port)).await.expect("Bağlanabilmeli");
        // SOCKS5 greeting: VER=0x05, NMETHODS=1, METHOD=0x00 (NO AUTH)
        client.write_all(&[0x05, 0x01, 0x00]).await.unwrap();

        let mut reply = [0u8; 2];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(reply, [0x05, 0x00]); // VER=5, METHOD=0 (ACCEPTED)

        proxy.stop();
    }

    #[tokio::test]
    async fn test_client_stats_tracking() {
        let stats = Arc::new(ProxyStats::default());
        let client_ip = "192.168.1.100".parse::<IpAddr>().unwrap();

        stats.on_client_connect(client_ip);
        stats.on_client_target(client_ip, "discord.com:443");
        stats.on_client_bytes(client_ip, 4096);

        let snap = stats.snapshot();
        assert_eq!(snap.clients.len(), 1);
        assert_eq!(snap.clients[0].ip, "192.168.1.100");
        assert_eq!(snap.clients[0].active_streams, 1);
        assert_eq!(snap.clients[0].total_requests, 1);
        assert_eq!(snap.clients[0].bytes_transferred, 4096);
        assert_eq!(snap.clients[0].last_target.as_deref(), Some("discord.com:443"));

        stats.on_client_disconnect(client_ip);
        let snap2 = stats.snapshot();
        assert_eq!(snap2.clients[0].active_streams, 0);
    }

    #[tokio::test]
    async fn test_plain_http_proxy_get() {
        // 1. Mock upstream HTTP sunucusu
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();

        tokio::spawn(async move {
            if let Ok((mut s, _)) = upstream.accept().await {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf).await;
                let body = "HELLO_ANTICORE";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = s.write_all(resp.as_bytes()).await;
            }
        });

        // 2. Proxy başlat
        let config = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        };
        let mut proxy = LanProxy::new(config);
        proxy.start().await.expect("Proxy başlatılmalı");
        let proxy_port = proxy.bound_port().expect("Port atanmalı");

        // 3. İstemci üzerinden proxy'ye istek at
        let mut client = TcpStream::connect(("127.0.0.1", proxy_port)).await.expect("Bağlanabilmeli");
        let req = format!(
            "GET http://127.0.0.1:{upstream_port}/test.txt HTTP/1.1\r\nHost: 127.0.0.1:{upstream_port}\r\n\r\n"
        );
        client.write_all(req.as_bytes()).await.unwrap();

        let mut resp = vec![0u8; 1024];
        let n = client.read(&mut resp).await.unwrap();
        let resp_str = String::from_utf8_lossy(&resp[..n]);

        assert!(resp_str.contains("HTTP/1.1 200 OK"));
        assert!(resp_str.contains("HELLO_ANTICORE"));

        proxy.stop();
    }

    #[test]
    fn test_proxy_stats_snapshot() {
        let stats = ProxyStats::default();
        stats.active_connections.store(3, Ordering::Relaxed);
        stats.total_connections.store(42, Ordering::Relaxed);
        stats.bytes_transferred.store(1048576, Ordering::Relaxed);

        let snap = stats.snapshot();
        assert_eq!(snap.active_connections, 3);
        assert_eq!(snap.total_connections, 42);
        assert_eq!(snap.bytes_transferred, 1048576);
        assert!(snap.clients.is_empty());
    }

    #[tokio::test]
    async fn test_socks5_udp_associate() {
        let config = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        };
        let mut proxy = LanProxy::new(config);
        proxy.start().await.expect("Proxy başlatılmalı");
        let port = proxy.bound_port().expect("Port atanmalı");

        let mut client = TcpStream::connect(("127.0.0.1", port)).await.expect("Bağlanabilmeli");
        // 1. SOCKS5 greeting
        client.write_all(&[0x05, 0x01, 0x00]).await.unwrap();
        let mut reply = [0u8; 2];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(reply, [0x05, 0x00]);

        // 2. SOCKS5 UDP ASSOCIATE request: CMD=0x03, ATYP=0x01, 0.0.0.0:0
        client.write_all(&[0x05, 0x03, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await.unwrap();
        let mut resp = [0u8; 10];
        client.read_exact(&mut resp).await.unwrap();
        assert_eq!(resp[0], 0x05); // VER=5
        assert_eq!(resp[1], 0x00); // SUCCESS
        assert_eq!(resp[3], 0x01); // ATYP IPv4
        let bnd_port = u16::from_be_bytes([resp[8], resp[9]]);
        assert!(bnd_port > 0);

        proxy.stop();
    }

    #[test]
    fn test_build_and_parse_dns_query() {
        let q = build_dns_a_query("example.com").expect("Sorgu oluşturulmalı");
        assert!(q.len() >= 12);
        assert_eq!(&q[0..2], &[0x13, 0x37]); // ID

        // Sentetik gecerli DNS yaniti (A kaydi)
        let mut resp = Vec::new();
        resp.extend_from_slice(&[0x13, 0x37, 0x81, 0x80, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
        // Question
        resp.extend_from_slice(&[0x07, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 0x00]);
        resp.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);
        // Answer (pointer 0xc00c, type A, class IN, ttl 300, rdlen 4)
        resp.extend_from_slice(&[0xc0, 0x0c, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01, 0x2c, 0x00, 0x04]);
        resp.extend_from_slice(&[192, 0, 2, 1]);

        let parsed = parse_dns_a_response(&resp).expect("A kaydi cozulmeli");
        assert_eq!(parsed, IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1)));

        // Zehirli yanıt testi (0.0.0.0 reddedilmeli)
        let mut poisoned_resp = resp.clone();
        let len = poisoned_resp.len();
        poisoned_resp[len - 4..].copy_from_slice(&[0, 0, 0, 0]);
        assert!(parse_dns_a_response(&poisoned_resp).is_err());
    }

    /// Returns (our end, the end handed to the tunnel).
    async fn tcp_pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let near = TcpStream::connect(listener.local_addr().unwrap()).await.unwrap();
        (near, listener.accept().await.unwrap().0)
    }

    /// Runs a tunnel between the returned application and server sockets.
    async fn spawn_tunnel() -> (TcpStream, TcpStream, tokio::task::JoinHandle<()>) {
        let (app, mut client) = tcp_pair().await;
        let (server, outbound) = tcp_pair().await;
        let runtime = ProxyRuntime {
            steps: Arc::new(Vec::new()),
            blacklist: None,
            all_sites: Arc::new(AtomicBool::new(true)),
            block_quic: Arc::new(AtomicBool::new(true)),
            passthrough_domains: Default::default(),
        };
        let tunnel = tokio::spawn(async move {
            let ip = IpAddr::from([127, 0, 0, 1]);
            let _ = tunnel_bidirectional(&mut client, outbound, &Arc::default(), ip, runtime).await;
        });
        (app, server, tunnel)
    }

    fn reset(stream: TcpStream) {
        socket2::SockRef::from(&stream).set_linger(Some(std::time::Duration::ZERO)).unwrap();
    }

    const PATIENCE: std::time::Duration = std::time::Duration::from_secs(5);

    #[tokio::test]
    async fn unanswered_connect_gives_up() {
        let never = std::future::pending::<std::io::Result<()>>();
        let error = within(std::time::Duration::from_millis(20), never).await.unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(within(PATIENCE, async { Ok(()) }).await.is_ok());
    }

    #[tokio::test]
    async fn outgoing_connections_use_keepalive() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let stream = connect_to_addr(listener.local_addr().unwrap()).await.unwrap();
        assert!(socket2::SockRef::from(&stream).keepalive().unwrap());
    }

    #[tokio::test]
    async fn tunnel_ends_when_the_application_connection_breaks() {
        let (app, server, tunnel) = spawn_tunnel().await;
        reset(app);
        tokio::time::timeout(PATIENCE, tunnel).await.expect("tunnel kept a dead client").unwrap();
        drop(server);
    }

    #[tokio::test]
    async fn tunnel_ends_when_the_server_connection_breaks() {
        let (app, server, tunnel) = spawn_tunnel().await;
        reset(server);
        tokio::time::timeout(PATIENCE, tunnel).await.expect("tunnel kept a dead server").unwrap();
        drop(app);
    }

    #[tokio::test]
    async fn tunnel_keeps_a_normal_half_close_open() {
        let (mut app, mut server, tunnel) = spawn_tunnel().await;
        app.write_all(b"request").await.unwrap();
        app.shutdown().await.unwrap();
        let mut request = Vec::new();
        server.read_to_end(&mut request).await.unwrap();
        assert_eq!(request, b"request");

        // The answer comes well after the application stopped sending.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        server.write_all(b"late answer").await.unwrap();
        drop(server);
        let mut answer = Vec::new();
        app.read_to_end(&mut answer).await.unwrap();
        assert_eq!(answer, b"late answer");
        tokio::time::timeout(PATIENCE, tunnel).await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn is_alive_follows_the_accept_loop() {
        let mut proxy = LanProxy::new(ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            ..Default::default()
        });
        assert!(!proxy.is_alive());
        proxy.start().await.unwrap();
        assert!(proxy.is_alive());

        // The listener dies on its own while the proxy object still exists.
        proxy.accept_task.as_ref().unwrap().abort();
        for _ in 0..100 {
            if !proxy.is_alive() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert!(!proxy.is_alive(), "dead accept loop reported as alive");

        proxy.start().await.unwrap();
        assert!(proxy.is_alive());
        proxy.stop_and_wait().await;
        assert!(!proxy.is_alive());
    }

    #[tokio::test]
    async fn test_proxy_restart_same_port_and_fallback() {
        let mut proxy1 = LanProxy::new(ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        });
        proxy1.start().await.expect("Ilk proxy baslatilmali");
        let port = proxy1.bound_port().expect("Port atanmali");

        // Durdur ve soketin tamamen kapandigini garanti et
        proxy1.stop_and_wait().await;

        // Ayni porta aninda yeniden baglanabilmeli (Address already in use hatasi olmamali)
        let mut proxy2 = LanProxy::new(ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], port)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        });
        proxy2
            .start()
            .await
            .expect("stop_and_wait sonrasi ayni port hemen yeniden baglanabilmeli");
        assert_eq!(proxy2.bound_port(), Some(port));

        // proxy2 hala calisiyorken ayni portla baslatilan proxy3 start_with_fallback ile yedek porta gecmeli
        let mut proxy3 = LanProxy::new(ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], port)),
            lan_ip: "127.0.0.1".into(),
            steps: Vec::new(),
            ..Default::default()
        });
        let fallback_port = proxy3
            .start_with_fallback()
            .await
            .expect("Port dolu oldugunda yedek porta gecmeli");
        assert_ne!(fallback_port, port);
        assert!(fallback_port > 0);

        proxy2.stop_and_wait().await;
        proxy3.stop_and_wait().await;
    }

    #[test]
    fn test_proxy_tls_split_cuts_for_fixed2_profile_emits_surgical_multi_split() {
        let mut ch = Vec::new();
        ch.extend_from_slice(&[0x03, 0x03]);
        ch.extend_from_slice(&[0xAB; 32]);
        ch.push(0x00);
        ch.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]);
        ch.push(0x01);
        ch.push(0x00);

        let sni = b"discord.com";
        let mut sni_ext = Vec::new();
        sni_ext.extend_from_slice(&((sni.len() + 3) as u16).to_be_bytes());
        sni_ext.push(0x00);
        sni_ext.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        sni_ext.extend_from_slice(sni);

        let mut exts = Vec::new();
        exts.extend_from_slice(&0x0000u16.to_be_bytes());
        exts.extend_from_slice(&(sni_ext.len() as u16).to_be_bytes());
        exts.extend_from_slice(&sni_ext);

        ch.extend_from_slice(&(exts.len() as u16).to_be_bytes());
        ch.extend_from_slice(&exts);

        let mut hs = vec![0x01];
        let l = ch.len();
        hs.push(((l >> 16) & 0xFF) as u8);
        hs.push(((l >> 8) & 0xFF) as u8);
        hs.push((l & 0xFF) as u8);
        hs.extend_from_slice(&ch);

        let mut payload = vec![0x16, 0x03, 0x01];
        payload.extend_from_slice(&(hs.len() as u16).to_be_bytes());
        payload.extend_from_slice(&hs);

        let info = crate::tls::parse_client_hello(&payload).expect("ClientHello parse edilmeli");
        let steps = vec![
            crate::strategy::Step::FakePacketBefore { ttl: 4 },
            crate::strategy::Step::FragmentTls {
                mode: crate::tls::SplitMode::Fixed(2),
            },
            crate::strategy::Step::FakeWrongSeq,
        ];

        let cuts = compute_tls_split_cuts(&payload, &info, &steps);
        assert_eq!(
            cuts,
            vec![2, info.sni_offset - 9, info.sni_offset + info.sni_len / 2],
            "Fixed(2) ISP profillerinde de cerrahi 3 kesim (4 segment) uygulanmali"
        );
    }

    fn build_dns_query_with_type(txid: [u8; 2], host: &str, qtype: u16) -> Vec<u8> {
        let mut query = Vec::with_capacity(64);
        query.extend_from_slice(&[txid[0], txid[1], 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        for label in host.split('.') {
            query.push(label.len() as u8);
            query.extend_from_slice(label.as_bytes());
        }
        query.push(0x00);
        query.extend_from_slice(&qtype.to_be_bytes());
        query.extend_from_slice(&[0x00, 0x01]);
        query
    }

    fn build_padded_client_hello(sni: &[u8], padding_len: usize) -> Vec<u8> {
        let mut ch = Vec::new();
        ch.extend_from_slice(&[0x03, 0x03]);
        ch.extend_from_slice(&[0xAB; 32]);
        ch.push(0x20);
        ch.extend_from_slice(&[0xCD; 32]);
        ch.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]);
        ch.push(0x01);
        ch.push(0x00);

        let mut exts = Vec::new();
        // Pad first so SNI sits past the first 1000-byte TCP chunk.
        exts.extend_from_slice(&0x0015u16.to_be_bytes());
        exts.extend_from_slice(&(padding_len as u16).to_be_bytes());
        exts.extend(std::iter::repeat_n(0u8, padding_len));

        let mut sni_ext = Vec::new();
        sni_ext.extend_from_slice(&((sni.len() + 3) as u16).to_be_bytes());
        sni_ext.push(0x00);
        sni_ext.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        sni_ext.extend_from_slice(sni);
        exts.extend_from_slice(&0x0000u16.to_be_bytes());
        exts.extend_from_slice(&(sni_ext.len() as u16).to_be_bytes());
        exts.extend_from_slice(&sni_ext);

        ch.extend_from_slice(&(exts.len() as u16).to_be_bytes());
        ch.extend_from_slice(&exts);

        let mut hs = vec![0x01];
        let l = ch.len();
        hs.push(((l >> 16) & 0xFF) as u8);
        hs.push(((l >> 8) & 0xFF) as u8);
        hs.push((l & 0xFF) as u8);
        hs.extend_from_slice(&ch);

        let mut rec = vec![0x16, 0x03, 0x01];
        rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
        rec.extend_from_slice(&hs);
        rec
    }

    #[tokio::test]
    async fn faz131_dns_https_type65_and_disabled_ipv6_aaaa_return_empty_noerror() {
        let https_q = build_dns_query_with_type([0xAA, 0xBB], "cloudflare.com", 65);
        for ipv6_on in [true, false] {
            let resp = resolve_dns_wire_query(&https_q, ipv6_on, None)
                .await
                .expect("HTTPS Type 65 sorgusu aninda bos NOERROR donmeli");
            assert_eq!(&resp[0..2], &[0xAA, 0xBB]);
            assert_eq!(resp[3] & 0x0F, 0, "RCODE NOERROR olmali");
            assert_eq!(u16::from_be_bytes([resp[4], resp[5]]), 1, "QDCOUNT=1");
            assert_eq!(u16::from_be_bytes([resp[6], resp[7]]), 0, "ANCOUNT=0");
        }

        let aaaa_q = build_dns_query_with_type([0xCC, 0xDD], "example.com", 28);
        let resp_v6_off = resolve_dns_wire_query(&aaaa_q, false, None)
            .await
            .expect("IPv6 kapaliyken AAAA sorgusu aninda bos NOERROR donmeli");
        assert_eq!(&resp_v6_off[0..2], &[0xCC, 0xDD]);
        assert_eq!(resp_v6_off[3] & 0x0F, 0);
        assert_eq!(u16::from_be_bytes([resp_v6_off[6], resp_v6_off[7]]), 0);
    }

    #[tokio::test]
    async fn faz131_dns_wire_cache_rewrites_transaction_id() {
        let mut cached_resp = build_dns_query_with_type([0xAB, 0xCD], "cache-test.example", 1);
        cached_resp[2] = 0x81;
        cached_resp[3] = 0x80;
        cached_resp[7] = 0x01;
        cached_resp.extend_from_slice(&[0xc0, 0x0c, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x04]);
        cached_resp.extend_from_slice(&[93, 184, 216, 34]);
        cache_dns_wire_response("cache-test.example", 1, &cached_resp);

        let q2 = build_dns_query_with_type([0x12, 0x34], "cache-test.example", 1);
        let resp = resolve_dns_wire_query(&q2, false, None)
            .await
            .expect("Onbellekten yanit donmeli");
        assert_eq!(&resp[0..2], &[0x12, 0x34]);
        assert_eq!(&resp[resp.len() - 4..], &[93, 184, 216, 34]);
    }

    #[test]
    fn faz131_safelist_and_blacklist_gating_respects_all_sites_and_exemptions() {
        assert!(is_builtin_safe_passthrough("giris.turkiye.gov.tr"));
        assert!(is_builtin_safe_passthrough("sube.garantibbva.com.tr"));
        assert!(!is_builtin_safe_passthrough("discord.com"));

        let bl = Arc::new(std::sync::RwLock::new(crate::config::Blacklist::from_lines("discord.com\n")));
        let exemptions = Arc::new(std::sync::RwLock::new(std::collections::HashSet::from([
            "custom-bank.com".to_string(),
        ])));

        assert!(should_apply_dpi_bypass("discord.com", Some(&bl), false, &exemptions));
        assert!(!should_apply_dpi_bypass("example.org", Some(&bl), false, &exemptions));
        assert!(should_apply_dpi_bypass("example.org", Some(&bl), true, &exemptions));
        assert!(!should_apply_dpi_bypass("giris.turkiye.gov.tr", Some(&bl), true, &exemptions));
        assert!(!should_apply_dpi_bypass("sub.custom-bank.com", Some(&bl), true, &exemptions));
    }

    #[tokio::test]
    async fn faz131_coalesces_segmented_post_quantum_client_hello_and_auto_exempts_on_rst() {
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();
        let received_lens = Arc::new(Mutex::new(Vec::<usize>::new()));
        let received_lens_srv = received_lens.clone();

        tokio::spawn(async move {
            for idx in 0..2 {
                if let Ok((mut s, _)) = upstream.accept().await {
                    let mut buf = vec![0u8; 4096];
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    received_lens_srv.lock().unwrap().push(n);
                    if idx == 0 {
                        // First attempt simulates a strict server rejecting split handshake immediately.
                        drop(s);
                    } else {
                        let _ = s.write_all(&[0x16, 0x03, 0x03, 0x00, 0x04, 0x02, 0x00, 0x00, 0x00]).await;
                    }
                }
            }
        });

        let exemptions = Arc::new(std::sync::RwLock::new(std::collections::HashSet::new()));
        let mut proxy = LanProxy::new(ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            lan_ip: "127.0.0.1".into(),
            steps: vec![crate::strategy::Step::FragmentTls {
                mode: crate::tls::SplitMode::Fixed(2),
            }],
            all_sites: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            passthrough_domains: exemptions.clone(),
            ..Default::default()
        });
        proxy.start().await.expect("Proxy baslamali");
        let proxy_port = proxy.bound_port().unwrap();
        let stats = proxy.stats();

        let hello = build_padded_client_hello(b"strict-bank.example", 1500);
        assert!(hello.len() >= 1550);

        // 1. Send ClientHello in two segments so SNI is past the first 1000-byte chunk.
        let mut c1 = TcpStream::connect(("127.0.0.1", proxy_port)).await.unwrap();
        c1.write_all(&[0x05, 0x01, 0x00]).await.unwrap();
        let mut r = [0u8; 2];
        c1.read_exact(&mut r).await.unwrap();
        let mut req = vec![0x05, 0x01, 0x00, 0x01, 127, 0, 0, 1];
        req.extend_from_slice(&upstream_port.to_be_bytes());
        c1.write_all(&req).await.unwrap();
        let mut rep = [0u8; 10];
        c1.read_exact(&mut rep).await.unwrap();

        c1.write_all(&hello[..1000]).await.unwrap();
        c1.flush().await.unwrap();
        // Let the proxy read the first segment on its own.
        for _ in 0..50 {
            tokio::task::yield_now().await;
        }
        c1.write_all(&hello[1000..]).await.unwrap();
        c1.flush().await.unwrap();
        let mut dummy = [0u8; 16];
        let _ = c1.read(&mut dummy).await;

        tokio::time::sleep(tokio::time::Duration::from_millis(40)).await;
        assert!(
            exemptions.read().unwrap().contains("strict-bank.example"),
            "El sikismada yanitsiz kopan site otomatik muaf listesine alinmali"
        );
        let failures = stats.failed_connections();
        assert!(
            failures.iter().any(|f| f.domain == "strict-bank.example" && f.stage == "TLS_HANDSHAKE" && f.auto_exempted),
            "Basarisiz el sikisma FailureRingBuffer icinde kaydedilmeli"
        );

        // 2. Retry on the exempted domain should deliver the whole handshake unsplit.
        let mut c2 = TcpStream::connect(("127.0.0.1", proxy_port)).await.unwrap();
        c2.write_all(&[0x05, 0x01, 0x00]).await.unwrap();
        c2.read_exact(&mut r).await.unwrap();
        c2.write_all(&req).await.unwrap();
        c2.read_exact(&mut rep).await.unwrap();
        c2.write_all(&hello).await.unwrap();
        let mut srv_resp = [0u8; 9];
        c2.read_exact(&mut srv_resp).await.unwrap();
        assert_eq!(srv_resp[0], 0x16);

        proxy.stop_and_wait().await;
    }

    #[test]
    fn faz131_failure_ring_buffer_deduplicates_and_caps_at_50() {
        let stats = ProxyStats::default();
        stats.record_failure("broken.example", "CONNECT", "timeout", false);
        stats.record_failure("broken.example", "CONNECT", "timeout", false);
        let list = stats.failed_connections();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].hit_count, 2);

        for i in 0..60 {
            stats.record_failure(&format!("site-{i}.example"), "TLS_HANDSHAKE", "reset", true);
        }
        let capped = stats.failed_connections();
        assert_eq!(capped.len(), 50);
        assert_eq!(capped[0].domain, "site-59.example");
    }
}
