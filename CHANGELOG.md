# Changelog

All notable changes to Anticore are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.4.1] - 2026-12-08

### Added
- **In-Memory DNS Cache & Raced DoH Resolver (`proxy.rs`, `lib.rs`):** Added a 120-second TTL wire-level DNS cache with transaction ID rewriting and a 1500 ms raced RFC 8484 DoH (`1.1.1.1` / `8.8.8.8`) + TCP/53 fallback resolver.
- **Official/Banking Safelist & Automatic TLS Passthrough (`proxy.rs`, `commands.rs`):** Added built-in exemptions for `.gov.tr`/`.edu.tr`/Turkish banking and payment domains, coalescing for fragmented Post-Quantum ClientHello records, and automatic runtime passthrough exemption when a split TLS handshake is rejected with zero ServerHello bytes.
- **Tunnel Failure Ring Buffer & Diagnostics Card (`proxy.rs`, `commands.rs`, `TestCenter.tsx`):** Recorded up to 50 recent DNS, TCP connect, and TLS handshake failures per domain (`hit_count`, `stage`, `reason`) and exposed a one-tap "Exempt" panel in Test Center.

### Fixed
- **Android TUN & HevTunnel MTU Mismatch (`AnticoreVpnService.kt`):** Moved `mtu: 1500` into the `tunnel:` block of `hevtunnel.yaml` and removed the ignored `socks5.mtu: 8500` setting so large TLS certificate chains are not dropped at `tun_fd`.
- **Android Physical IPv6 Gating & `AAAA`/`HTTPS(65)` Filtering (`AnticoreVpnService.kt`, `android_bridge.rs`, `proxy.rs`):** Configured IPv6 tunnel routes only when a physical non-VPN network carries global unicast IPv6 and a default route, and answered `HTTPS`/`SVCB` (Type 65/64) and disabled-IPv6 `AAAA` (Type 28) queries with empty `NOERROR`.
- **Android Live `Blacklist` & `EngineConfig` Wiring (`service.rs`, `commands.rs`):** Connected `Blacklist`, `all_sites`, `quic_engelle`, and `passthrough.txt` into the Android SOCKS5 proxy runtime with live toggle updates while running.

## [0.4.0] - 2026-10-23

### Added
- **Apply to All Sites (`all_sites`, default on):** DPI bypass targets the first packet of every HTTPS/HTTP connection instead of only the domain list, so blocked sites missing from the list (adult sites and mirrors in particular) open without manual entries. Throughput is unaffected because only the ClientHello or HTTP request line is captured. Switch it off in Settings for list-only mode.
- **Update signature verification:** Directly downloaded installers are checked against the embedded updater public key (minisign) before launch.

### Changed
- **DNS health check:** Probes the system resolver while the engine runs and includes an adult-site lookup; the Dashboard warning no longer hides while running.
- **Update download:** Only GitHub `releases/download` URLs are accepted; the 180 s total timeout is replaced by connect and idle-read timeouts; failed installer launches are reported instead of silently exiting; the portable updater script gives up after 60 retries.
- **Release workflow:** Manual runs require an explicit tag; the tag must match `tauri.conf.json`, `package.json` and both Cargo versions; the portable `Anticore.exe` is signed; `latest.json` is not published without a Windows signature and every URL in it is checked after upload.

### Removed
- **Network & Device Sharing view (`LanShare.tsx`, `lan_share.rs`):** Removed the desktop LAN proxy / Hotspot screen, its Tauri commands, navigation entries and translations. The core `LanProxy` stays: the Android local SOCKS5 tunnel depends on it.

## [0.3.9] - 2026-10-17

### Added
- **Surgical Multi-Split Engine (`strategy.rs`, `proxy.rs` & `tester.rs`):** Upgraded TLS ClientHello fragmentation across Windows WinDivert, macOS UTUN, Android VpnService/SOCKS5, and Blockcheck to simultaneously split at the TLS record header (`2`), SNI extension header (`sni_offset - 9`), and SNI midpoint (`sni_offset + sni_len / 2`), neutralizing stateful DPI reassembly across all Turkish ISPs.
- **Native Android Hardware & Network Topology Telemetry (`commands.rs`):** Integrated zero-overhead Bionic libc `__system_property_get` FFI and `/proc` inspection (`SoC`, `RAM`, `Gateway`, `Wi-Fi/Cellular`) for mobile fleet diagnostics.
- **Mandatory OTA Broadcast Enforcement (`UpdateModal.tsx` & `App.tsx`):** Enforced non-dismissible update modal and direct broadcast metadata fallback when the Fleet Dashboard dispatches a mandatory update, ensuring 100% delivery even under GitHub API rate limits.
- **Multi-Platform OTA Asset Resolution (`beacon.ts` & `commands.rs`):** Synchronized telemetry beacon and Rust update checker to resolve `.apk` for Android, architecture-matched `.pkg` (`arm64`/`x64`) for macOS, and `.exe`/`.zip` exclusively for Windows.
- **Automated Minisign, `latest.json` & Universal APK Packaging (`package.ps1`):** Integrated automatic `.sig` signature, multi-platform `latest.json` manifest generation, NTFS lock-free binary replacement, and Universal Android APK synchronization.

### Fixed
- **Android SOCKS5 Port `10808` Conflict (`os error 98`):** Added `LanProxy::stop_and_wait` socket teardown and automatic `10808..=10828` fallback port binding synchronized via JNI to `AnticoreVpnService` (`hevtunnel.yaml`) and `probe_target`.
- **Android One UI Adaptive Icon & 3D Header Emblem:** Calibrated Android Adaptive Icon foreground within the 54% center safe zone on a `#070B12` obsidian background and updated the top-left header/Quick Panel emblem to the 3D tactical shield.
- **Update Banner Version Tag (`vavailable` Bug):** Fixed `onUpdateDetected` callback in `UpdateModal.tsx` and `App.tsx` to pass the resolved SemVer string (`0.3.9`) instead of a boolean flag.
- **Non-Blocking Direct Update Installer:** Wrapped `install_update_direct` in `tokio::task::spawn_blocking` to prevent Tokio async runtime starvation during multi-megabyte binary downloads.
- **NSIS Pre-Install Driver Lock Prevention (`installer-hooks.nsi`):** Added `anticore-desktop.exe` process termination and `WinDivert` / `WinDivert14` kernel service shutdown hooks prior to NSIS file extraction.

## [0.3.8] - 2026-10-08

### Added
- **Dynamic Multi-Platform & Android Device Model Telemetry:** Added accurate OS/CPU detection and Android `ro.product.model` / `ro.serialno` resolution for fleet visibility.

### Fixed
- **Discord Voice Probe Endpoint:** Replaced deprecated `rotterdam.discord.gg` endpoint with `gateway.discord.gg` to eliminate false-positive DNS poisoning alerts.

## [0.3.7] - 2026-09-26

### Added
- **Zero-Latency Startup (0ms) & Modular Chunk Splitting:** Decoupled asynchronous DNS health checks from startup and split vendor/IPC bundles for instant UI readiness.

## [0.3.6] - 2026-09-15

### Added
- **Integrated Support & Feedback Center (`SupportView.tsx`):** Added a dedicated support view situated between Setup and Settings in the sidebar, allowing users to submit bug reports, connectivity blockers, and feature suggestions with optional anonymized diagnostic telemetry.
- **5-Language Global Localization:** Integrated full dictionary translations for Russian (`ru`), German (`de`), and French (`fr`) alongside existing Turkish (`tr`) and English (`en`), with quick language switchers in the titlebar and settings.
- **LAN Proxy Secure DNS Fallback:** Enhanced LAN proxy routing with Cloudflare (`1.1.1.1`) and Google (`8.8.8.8`) UDP 53 public resolver fallback, eliminating ISP DNS poisoning on connected mobile devices and gaming consoles.

### Fixed
- **Update Loop & Version Fallback Desynchronization:** Hardened SemVer comparison and eliminated false-positive update notifications and modal re-prompts caused by stale local version fallbacks.
- **Navigation Visual Hierarchy & Operational Focus:** Streamlined interface layout by removing developer-only log views, upgrading connection shortcuts into a responsive 2-column grid.

## [0.3.5] - 2026-09-14

### Added
- **69+ Media & Video Player CDN Targets:** Added extensive video streaming, HLS manifest, and player script CDNs to the core target list, completely resolving player black screen issues across restricted streaming platforms.
- **Smart Blacklist Auto-Healing (`load_blacklist` & `sync_default_blacklist`):** Preserves existing user-added domains while automatically appending missing core CDN targets to `%APPDATA%\com.anticore.desktop\blacklist.txt`. Added one-click sync button and "Media CDN" filter option in Sites view.
- **LAN Proxy Overhaul (`lan_share.rs` & `proxy.rs`):** Enabled plain HTTP proxying and captive portal compatibility (`captive.apple.com`, `connectivitycheck.gstatic.com`), added a live `http://<ip>:10808/` & `/status` diagnostic page, automated Windows Defender firewall rule configuration, and real-time connected device MAC/vendor tracking.
- **macOS Unprivileged GUI & Root CLI Separation:** Decoupled the unprivileged Tauri GUI from the root engine to prevent macOS WindowServer/WebKit process termination (`_RegisterApplication() FAILED`). The engine runs in the background as a standalone CLI process via `sudo -n`.

### Fixed
- **QUIC (UDP 443) Hanging & False RST Tears:** Enforced `quic_engelle: true` and `pasif_savunma: true` by default, forcing browsers directly into TCP TLS 1.3 DPI splitting without UDP 443 timeout hanging.
- **macOS AppleScript Elevation & Sudoers Wildcards:** Fixed TCC `-1743` error and inner quotation syntax errors in AppleScript elevation, and expanded sudoers rule to cover both `/Applications/Anticore.app/Contents/MacOS/*` and `Contents/Resources/*`.
- **Dashboard Header Hierarchy:** Streamlined console header by removing redundant eyebrow labels and local processing badges.

## [0.3.4] - 2026-09-13

### Added
- **macOS Persistent Root Privileges (sudoers NOPASSWD):** Integrated `/etc/sudoers.d/anticore` rule and `main.rs` silent re-exec hook. Admin password prompt is required only once in lifetime; subsequent launches re-exec silently as root with zero OS elevation dialogs.
- **Build-Timestamp-Aware Revision Update Detection:** Embedded compilation timestamp (`ANTICORE_BUILD_TIME`) into the binary. Updates are now triggered based on remote asset build time even when the version number remains unchanged.
- **macOS Native Direct PKG Updater (`install_update_direct`):** Downloaded `.pkg` update packages are installed silently via `installer -pkg -target /` and automatically relaunched.
- **macOS LaunchAgent Autostart Engine:** Integrated native LaunchAgent (`~/Library/LaunchAgents/com.monolithworks.anticore.plist`) for background startup on login.
- **macOS HIG & Platform Parity:** Solved Apple design discrepancies with native top-left Traffic Lights, rounded hardware chassis, WebKit typography antialiasing, and macOS network stack repair parity.

### Fixed
- **Updater Double 'v' Prefix (`vv0.3.4`):** Sanitized version tags across native notifications, in-app update banner, and modal dialog to consistently display standard `v0.3.4`.
- **macOS Installer Foreground Elevation & Instance Relaunch:** Enhanced AppleScript elevation with `tell application "System Events" to activate` preventing hidden password prompts, and enforced `-n` flag on `open` to guarantee reliable process relaunch.
- **Repository Banner Asset (`banner.svg`):** Synchronized bottom feature specs version tag from legacy `v0.3.1` to `v0.3.4`.

## [0.3.3] - 2026-09-12

### Added
- **Tauri Native Notification Engine (`tauri-plugin-notification`):** Integrated Tauri v2 official notification plugin, connecting directly to Windows 10/11 WinRT Toast and macOS `UNUserNotificationCenter` via native Rust/C APIs. Completely eliminated fragile `powershell.exe` subprocess spawning and script execution.
- **Sticky In-App Update Banner (`UpdateBanner.tsx`):** Added a persistent, non-intrusive update notification banner directly below the titlebar. Displays when an update is detected, providing one-click access to release details and installation options without interrupting ongoing workflows.
- **Live Notification Test Simulation:** Added a dedicated "Test Notification System" action in Settings, allowing users and developers to test both native OS toast delivery and the in-app update banner with a single click.

### Fixed
- **Windows AUMID Silent Toast Drop:** Resolved an issue where Windows Notification Service dropped PowerShell toast notifications due to unregistered or unverified AppUserModelIDs in the Windows Registry.

## [0.3.2] - 2026-09-12

### Added
- **In-Binary Driver Embedding (True Single-File Portable):** Statically compiled `WinDivert.dll`, `WinDivert64.sys`, and `WebView2Loader.dll` directly into `Anticore.exe` using Rust's `include_bytes!` macro. The application now runs as a completely self-contained single executable requiring zero external DLLs or SYS files.
- **Auto-Extracting Driver Provisioning (Self-Heal):** On launch, if driver binaries are absent from the host directory, the executable silently provisions them from embedded memory to disk within milliseconds, satisfying Windows Authenticode/WHQL kernel integrity requirements.
- **Zero-Rate-Limit CDN Fallback Updater:** Integrated transparent secondary failover to GitHub CDN `latest.json` endpoint whenever GitHub REST API rate limits (HTTP 403) or network interruptions occur, guaranteeing 100% update availability.

### Fixed
- **Universal SemVer 2.0 Compliance:** Migrated versioning scheme back to strict 3-part SemVer (`0.3.2`), resolving an issue where legacy versions (`v0.3.0` / `v0.3.1`) failed to detect 4-part release tags. All historical clients now discover and prompt for updates automatically.
- **Titlebar Language Standardization:** Replaced hardcoded status pill string in `Titlebar.tsx` with dynamic i18n keys; standby mode properly displays `ETKİN DEĞİL · BEKLEMEDE` in Turkish and `INACTIVE · STANDBY` in English.
- **Bilingual Window Controls & Tooltips:** Standardized F1 guide, theme toggler, minimize, maximize/restore, and close tooltips to be fully bilingual.
- **Driver Error Discrimination:** Separated Windows OS error codes (`ERROR_ACCESS_DENIED`, `ERROR_FILE_NOT_FOUND`, `ERROR_DRIVER_BLOCKED`) during `WinDivertOpen` to eliminate false admin elevation prompts under valid elevated sessions.

## [0.3.1.1] - 2026-09-11

### Added
- **Complete System Purge (Zero-Trace):** Added a dedicated "Purge System Completely" uninstallation feature in Settings. Safely stops the engine, terminates CLI/daemon processes, cleanly removes Windows services (`sc delete`), unloads the WinDivert driver (`net stop WinDivert`), resets DNS/DoH configurations, deletes Task Scheduler and Registry startup entries, clears desktop/Start menu shortcuts, wipes local AppData runtime caches, and executes a zero-trace uninstaller without leaving residual files.
- **Brand Palette & Morphological Refinement:** Refined application identity with `#020617` void background, `#ff642b` live ember primary, and `#00edff` cyan secondary across all 10 morphological themes.
- **Cross-Platform Setup Wizard Parity:** Standardized wizard language for persistent system service installation and single-run portable execution across Windows and macOS.

### Fixed
- **Multi-Part Versioning & Update Notifications:** Enhanced updater version comparison logic to seamlessly parse and notify for multi-part patch revisions (e.g. `0.3.1.1`) across Windows WinRT Toast and macOS Notification Center.
- **Sanitized Distribution & Documentation:** Complete compliance review removing legacy blocking terminology across all documentation, metadata, and distribution artifacts.

## [0.3.1] - 2026-09-11

### Added
- **10 Morphological Hardware Themes:** 10 distinct, tactile hardware themes (Obsidian Core, Cyberpunk Volt, Luxury Gold, Crimson Protocol, Cobalt Matrix, Amber CRT, Amethyst Void, Abyss Aqua, Solar Flare, Titanium Clean) featuring unique corner radii, border depths, shadow treatments, and dynamic atmospheric glows. Default brand colors tuned to `#020617` void, `#ff642b` live ember, and `#00edff` cyan accent.
- **Advanced Window & System Tray Management:** Integrated fine-grained controls in Settings for system tray icon visibility toggle, Always-on-Top window pinning, and Minimize-to-Tray on window close.
- **5-Item Tactical System Tray Menu:** Standardized system tray context menu across platforms with Open, Start, Stop, Check for Updates, and Quit; added 1-click update check button to the Tray Quick Panel.
- **Zero-Conflict Smart Updater:** Built-in installer teardown hooks and graceful pre-update shutdown routines preventing file-lock collisions during in-place upgrades.
- **Cross-Platform Native Notifications:** Audible desktop toast alerts via Windows WinRT and macOS Notification Center when new releases are detected.
- **macOS Native Engine (UTUN + PFCTL):** Sürücüsüz Userspace TUN (`utun`) ve paket filtre (`pfctl`) anchor yönlendirme motoru (`anticore-transport-macos`), çekirdek uzantısı (KEXT) gerektirmeden tam hat hızında çalışır.
- **Separated Apple Silicon & Intel macOS Packages:** Apple Silicon (`aarch64-apple-darwin` — M1/M2/M3/M4/M5) ve Intel (`x86_64-apple-darwin` — Core i5/i7/i9/Xeon) için bağımsız derlenmiş disk kalıpları (`Anticore_0.3.1_aarch64.dmg` & `Anticore_0.3.1_x64.dmg`), `.app.tar.gz` paketleri ve bağımsız CLI daemon arşivleri.
- **macOS Menu Bar Quick Panel (Tray Flyout):** Üst menü çubuğuna kenetlenen, tek tıkla profil değişimi ve canlı telemetri sunan 340x460px taktik komuta paneli ve yeni sürüm uyarı şeridi.
- **macOS Background LaunchDaemon:** Sistem başlangıcında sıfır arayüzle çalışan bağımsız servis yapılandırması (`com.monolithworks.anticore.plist`) ve otomatik kurulum betiği (`scripts/macos-install-daemon.sh`).
- **macOS Update Notifications & Architecture Matching:** Yeni sürüm tespitinde yerel macOS Bildirim Merkezi (Notification Center) sesli uyarısı ve kullanıcının Mac çipine (ARM64 / Intel) göre otomatik DMG indirme eşleştirmesi.
- **Cross-Platform CI/CD Pipeline:** Windows x64, macOS Apple Silicon ve macOS Intel için 3'lü GitHub Actions derleme, test ve dağıtım matrisi.
- **In-App Auto Updater:** Direct GitHub Releases integration silently checking for new versions on startup, with 1-click update, download progress, and browser fallback.
- **3D Isometric Activity Visualizer:** Real-time network throughput and PPS (packets per second) visualized via custom Canvas-based isometric 3D bar chart (`ActivityChart3D`) featuring dynamic face shading, depth projection, and live reactor pulse.
- **Live Status Orb:** Interactive reactor state in the control console with rotating dual satellites, 140 3D z-sorted particles, gyroscopic orbital rings, and pulsing aura when running, and calm static crimson glow when stopped.
- **LAN Device Sharing (Proxy & Hotspot Transit):** Local SOCKS5, HTTP PAC proxy (`0.0.0.0:10808`), and transparent WinDivert NAT transit capture (`(outbound or forward) and tcp`) allowing mobile devices on the same network to bypass DPI.
- **Windows Network Stack & Winsock Remediation:** Native execution of `netsh winsock reset`, `netsh int ip reset`, and DNS cache flushing with adapter release/renewal (`ipconfig /flushdns`, `/release`, `/renew`) in Network Repair to fix corrupted adapter states.
- **Target Sites Responsive Grid & Category Pills:** Re-architected Target Sites screen into a 2-column responsive grid with domain badges, globe identifiers, quick-delete hover controls, and refined filter pill buttons.
- **In-App Changelog View:** Interactive patch notes and release history screen with category badges and search capabilities (`ChangelogView`).
- **Automatic Administrator Elevation:** Embedded `requireAdministrator` application manifest to prevent runtime UAC elevation loops.
- **Android Architecture Specification Blueprint:** Complete architectural blueprint (`docs/ANDROID_ARCHITECTURE.md`) defining `android.net.VpnService` integration, virtual TUN interface lifecycle, and Rust JNI FFI bindings for upcoming mobile builds.

### Fixed
- **Post-Quantum Kyber & Segmented TLS ClientHello Parsing:** Hardened `parse_client_hello` to seamlessly resolve SNIs across TCP MSS boundaries (e.g. 1500+ byte Post-Quantum Kyber / ML-KEM 768 and ECH payloads split across packets), eliminating false passthroughs on heavy cryptographic handshakes.
- **Synthetic TLS Handshake Probe Calibration:** Upgraded synthetic ClientHello generator in Tester/Blockcheck with full modern browser TLS extensions (Supported Groups x25519/secp256r1, EC Point Formats, Signature Algorithms, Supported Versions TLS 1.2/1.3) and expanded open port classification for TLS Alert & HTTP responses to prevent false negatives.
- **Tray Quick Panel Real Telemetry:** Removed all unmeasured placeholders; connected live PPS, processed packet count, and uptime clock from the running engine.
- **Dynamic Blacklist Synchronization:** Adding or removing sites from the target list now instantly updates active engine memory via `Arc<RwLock<Blacklist>>` without restarting the engine.
- **Community Blacklist 404 Resolution & Error Reporting:** Switched to a reliable live Zapret hostlist mirror with an offline embedded fallback database, and added dedicated error banner and localized failure reporting for synchronization issues.
- **Legacy Service & Process Locks:** Automated cleanup tool forcibly terminating locked GoodbyeDPI, Splitwire, WinWS processes and stopping WinDivert drivers.
- **Discord DNS Poisoning Auto-Fix:** One-click automated DNS restoration (Cloudflare 1.1.1.1 + native Windows DoH + DNS cache flush) resolving ISP DNS redirection and poisoning.
- **Titlebar & Status HUD Polish:** Distinct standby/active state styling with dedicated red status indicators for inactive engines, animated pulse badges for available updates, and unified engine control labels.

### Performance & Security
- **Superonline & Turkish ISP Calibrated Rules:** Calibrated TTL=4 fake packets and 2-byte TLS ClientHello fragmentation (`FakePacketBefore { ttl: 4 }` + `FragmentTls { Fixed(2) }` + `FakeWrongSeq`) against Sandvine and Procera DPI hardware.
- **Socket Teardown:** Immediate closure of existing keep-alive TCP connections on engine stop.
- **Build Cache Optimization:** Reclaimed 34.3 GB of disk space by purging transient Rust compilation caches without affecting binary integrity.

---

## [0.3.0] - 2026-09-09

### Added
- **Public Open-Source Release:** Initial public repository launch on GitHub.
- **8 Hardware Themes:** Obsidian Emerald, Amber CRT, Cobalt Matrix, Cyberpunk 2077, Quiet Luxury, Amethyst Nebula, Titanium Laboratory, and Crimson Hazard.
- **Tray Quick Panel:** Sol-click system tray flyout panel (340x460px) with single-click profile selector, tactical controls, and auto-dismiss.
- **Encrypted DNS (DoH) Integration:** Windows registry DoH configuration for secure DNS resolution.

### Changed
- Refactored UI architecture to clean theme tokens and eliminated static hex styles.
- Hardened WinDivert filter strings with loopback and impostor exclusions.

---

## [0.2.0] - 2026-09-01

### Added
- **Native Desktop GUI:** Tauri v2 desktop application built with React 18, Vite, and Tailwind CSS.
- **ISP Profiles:** Built-in evasion strategy presets for Türk Telekom, Turkcell Superonline, Vodafone, and Kablonet.
- **Test Center (Blockcheck):** Real TCP/TLS handshake probing engine for ISP block analysis.
- **Network Repair View:** DNS server configuration and adapter inspection.

---

## [0.1.0] - 2026-08-15

### Added
- **Core Engine Prototype:** Rust-based L3/L4/L7 packet manipulation engine (`anticore-core`).
- **WinDivert 2.x FFI:** Native Windows packet interception and injection.
- **TCP/TLS Evasion Steps:** Fixed offset splitting, SNI-Mid fragmentation, and fake TTL injection.
