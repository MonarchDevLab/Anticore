<div align="center">

<p align="center">
  <img src="assets/banner-en.png?v=0.4.1-r2" alt="Anticore - Zero-Loss DPI Circumvention Suite" width="100%" />
</p>

# ANTICORE

### Zero-Loss, Local-First Open-Source DPI Circumvention Suite for Windows, macOS, and Android

<p align="center">
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/v/release/MonarchDevLab/Anticore?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00F5A0" alt="Release" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/downloads/MonarchDevLab/Anticore/total?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00EDFF" alt="Downloads" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MonarchDevLab/Anticore/ci.yml?branch=main&style=for-the-badge&color=07090E&labelColor=0D131D&logo=githubactions&logoColor=00F5A0" alt="CI Status" /></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Android-07090E?style=for-the-badge&labelColor=0D131D&logo=windows&logoColor=00EDFF" alt="Platform" />
  <img src="https://img.shields.io/badge/Stack-Rust%202021%20%C2%B7%20Tauri%202.0%20%C2%B7%20React%2018.3-07090E?style=for-the-badge&labelColor=0D131D&logo=rust&logoColor=FF642B" alt="Stack" />
  <img src="https://img.shields.io/badge/Drivers-WinDivert%20%C2%B7%20utun%20%C2%B7%20VpnService-07090E?style=for-the-badge&labelColor=0D131D&logo=shield&logoColor=00EDFF" alt="Drivers" />
  <img src="https://img.shields.io/badge/Verification-132%2F132%20Passed-07090E?style=for-the-badge&labelColor=0D131D&logo=checkmarx&logoColor=00F5A0" alt="Verification" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT%20%C2%B7%20Minisign-07090E?style=for-the-badge&labelColor=0D131D&logo=opensourceinitiative&logoColor=FFFFFF" alt="License" /></a>
</p>

<p align="center">
  <strong>Surgical 3-Cut TLS Multi-Split, Raced RFC 8484 DoH, and Local-First Packet Manipulation Engine</strong><br />
  <em>Engineered by Monolith Works · Distributed via MonarchDevLab</em>
</p>

<p align="center">
  <a href="README.md"><strong>[ TR ] TÜRKÇE</strong></a> &nbsp;|&nbsp;
  <a href="README.en.md"><strong>[ EN ] ENGLISH</strong></a> &nbsp;|&nbsp;
  <a href="README.ru.md"><strong>[ RU ] РУССКИЙ</strong></a> &nbsp;|&nbsp;
  <a href="README.de.md"><strong>[ DE ] DEUTSCH</strong></a> &nbsp;|&nbsp;
  <a href="README.fr.md"><strong>[ FR ] FRANÇAIS</strong></a>
</p>

</div>

---

## Table of Contents

- [1. Overview](#1-overview)
- [2. Downloads and Installation (v0.4.1)](#2-downloads-and-installation-v041)
- [3. Architecture and Packet Pipeline](#3-architecture-and-packet-pipeline)
- [4. Core Capabilities and v0.4.1 Highlights](#4-core-capabilities-and-v041-highlights)
- [5. Built-in ISP Profiles](#5-built-in-isp-profiles)
- [6. Comparison Matrix](#6-comparison-matrix)
- [7. Security, Verification, and Test Suite](#7-security-verification-and-test-suite)
- [8. Building from Source](#8-building-from-source)
- [9. Frequently Asked Questions (FAQ)](#9-frequently-asked-questions-faq)
- [10. Brand Assets, Ownership, and License](#10-brand-assets-ownership-and-license)

---

## 1. Overview

**Anticore (`v0.4.1`)** is an open-source, local-first Deep Packet Inspection (DPI) circumvention and packet manipulation suite for Windows, macOS, and Android. Instead of routing traffic through remote VPN servers or third-party relays, Anticore modifies only the initial TCP handshake packet directly on your device so line bandwidth and latency remain untouched. Its core engine is written in **Rust 2021** and paired with a **Tauri 2.0**, **React 18.3**, **TypeScript 5.5**, and **Tailwind CSS 4** workstation shell.

1. **Zero Speed and Ping Penalty:** Only the first application payload packet per TCP stream (TLS `ClientHello` or HTTP `GET` header) is inspected. The `decide_packet` decision path completes in approximately `0.74 us`, while file transfers and media streams above `1400` bytes bypass packet processing completely.
2. **Surgical 3-Cut TLS Multi-Split and Post-Quantum Coalescing:** Forward profiles split `ClientHello` simultaneously at `2`, `sni_offset - 9`, and the SNI midpoint into four TCP segments. On Android, the tunnel proxy coalesces fragmented Post-Quantum `ClientHello` records up to `8 KB` (`25 ms`) before applying the split.
3. **All-Sites Mode and Smart Exemptions (`v0.4.0` / `v0.4.1`):** Enabled by default, `all_sites` targets the first packet of every HTTP/HTTPS connection without manual domain entries (switchable to list-only mode in Settings). Built-in exemptions cover `.gov.tr`, `.edu.tr`, banking, and payment domains, and failed split TLS handshakes fall back to runtime passthrough automatically.
4. **Cross-Platform Native Transports:** One Rust core drives `WinDivert` (`L3/L4/L7`) on Windows, a decoupled root CLI (`utun` + `pfctl`) on macOS, and rootless Android `VpnService` + `hev-socks5-tunnel` (`MTU=1500`) + local loopback `LanProxy` SOCKS5/DoH relay.

> **Local-First Guarantee:** Anticore never tunnels user traffic through external VPN nodes. Release binaries are built in public GitHub Actions workflows and direct updater installers are verified against the embedded **Minisign Ed25519** public key before execution.

---

## 2. Downloads and Installation (v0.4.1)

All official binary packages are published on the [v0.4.1 Release](https://github.com/MonarchDevLab/Anticore/releases/tag/v0.4.1) page.

### Windows x64 Packages

| Package | Type | Size | Scope and Features | Download | Signature |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **NSIS Setup** | `.exe` | `4.73 MB` | Start menu and desktop shortcuts, signed OTA auto-updater | [Anticore_0.4.1_x64-setup.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe.sig) |
| **Standalone Portable** | `.exe` | `17.29 MB` | Single-file zero-install GUI executable with embedded driver | [Anticore.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe.sig) |
| **Enterprise MSI** | `.msi` | `6.78 MB` | Silent enterprise deployment via Active Directory GPO, Intune, or SCCM | [Anticore_0.4.1_x64_en-US.msi](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi.sig) |
| **Portable Archive** | `.zip` | `6.94 MB` | Extract-and-run archive without registry modifications | [Anticore_0.4.1_x64-portable.zip](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-portable.zip) | All Releases |

### Android Universal APK (`minSdk 24` / Android 7.0+)

| Package | Type | Size | ABIs and Engine | Download |
| :--- | :--- | :---: | :--- | :--- |
| **Universal APK** | `.apk` | `47.73 MB` | `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64` · Rootless `VpnService` + `hev-socks5-tunnel` (`MTU=1500`) + RFC 8484 DoH | [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) |

### macOS 11.0+ Packages (Apple Silicon and Intel)

| Architecture | PKG Installer | DMG Image | CLI Tarball | Target Macs |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon (`arm64`)** | [Anticore_0.4.1_arm64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg) (`7.69 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg.sig)) | [Anticore_0.4.1_aarch64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_aarch64.dmg) (`8.66 MB`) | [CLI arm64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-arm64-0.4.1.tar.gz) (`0.26 MB`) | M1 / M2 / M3 / M4 |
| **Intel (`x64`)** | [Anticore_0.4.1_x64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg) (`7.99 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg.sig)) | [Anticore_0.4.1_x64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.dmg) (`8.91 MB`) | [CLI x64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-x64-0.4.1.tar.gz) (`0.27 MB`) | x86_64 Macs |

**macOS One-Line Quick Install:**

```bash
curl -fsSL https://raw.githubusercontent.com/MonarchDevLab/Anticore/main/scripts/macos-quick-install.sh | bash
```

**macOS Direct `.pkg` Terminal Install:**

```bash
# Apple Silicon Mac (M1 / M2 / M3 / M4)
curl -LO https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg && sudo installer -pkg Anticore_0.4.1_arm64.pkg -target /

# Intel-Based Mac
curl -LO https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg && sudo installer -pkg Anticore_0.4.1_x64.pkg -target /
```

> [!IMPORTANT]
> **macOS Gatekeeper "Damaged" Warning:** Unsigned open-source `.dmg` bundles receive `com.apple.quarantine` on macOS. Using the `.pkg` installer above clears quarantine automatically; for `.dmg` installs, open `System Settings -> Privacy & Security -> Open Anyway` or run `sudo xattr -cr /Applications/Anticore.app`.

> [!NOTE]
> **macOS Root Elevation:** Packet capture and `utun` / `pfctl` routing require `root` privileges. The Tauri desktop UI runs unprivileged while delegating packet filtering to the root engine via passwordless `/etc/sudoers.d/anticore` (configured from the in-app prompt) or `sudo /Applications/Anticore.app/Contents/MacOS/anticore-cli run`.

<details>
<summary><strong>v0.4.1 SHA-256 Checksums and Verification Commands</strong></summary>

| Artifact | Size | SHA-256 Digest |
| :--- | :---: | :--- |
| `Anticore_0.4.1_x64-setup.exe` | `4.73 MB` | `A6C13E48BA09882A3F37CDD99153658A4C993BEBFB98C14992A5A8A3E622BB1F` |
| `Anticore.exe` | `17.29 MB` | `918221CD29D0C23B5169968C8608D113DBFB725ABE6001599DA073F8FF0D7FD2` |
| `Anticore_0.4.1_x64_en-US.msi` | `6.78 MB` | `B85762AE85EBEF9ECDC21222F514082CC22B04B19D75C1762363E96B57FFDBFC` |
| `Anticore_0.4.1_x64-portable.zip` | `6.94 MB` | `E5BA59BF71AEA969696AEC4F6299E85CE5F1D3E1F2E783C933A044466B730D18` |
| `Anticore-v0.4.1.apk` | `47.73 MB` | `A72A0AC533C262187E255BFE185D3E9F502D110500676E8A710BD8DC9C812D3D` |
| `Anticore_0.4.1_arm64.pkg` | `7.69 MB` | `8D0D182C747DD79FA747A98CAFF582D0DF9F1C12B95FCDCAC5E7A3C6DC998BF5` |
| `Anticore_0.4.1_aarch64.dmg` | `8.66 MB` | `2F0BDE6009D463FE38996F030FD195FBDE5166CFF8A56330C45D9CF5D8DF8094` |
| `Anticore_0.4.1_x64.pkg` | `7.99 MB` | `C9051B9F9A009B269A264135BD080B67901BC08EC702AB67C48667E7FA246A4B` |
| `Anticore_0.4.1_x64.dmg` | `8.91 MB` | `D44110315B4019061A36BD646E44266D5920BF3462B78CCCF84E1F40E6C2F949` |
| `anticore-cli-macos-arm64-0.4.1.tar.gz` | `0.26 MB` | `14E56D62C87DBB34682123AD179EB18A0794A0EBF0E5168502685443108DE57B` |
| `anticore-cli-macos-x64-0.4.1.tar.gz` | `0.27 MB` | `C6E534E6C15003304DD31F96BFC4C3C3682766AB2F0AD7E2F6F56D66B76F4CA4` |
| `latest.json` | `3,117 B` | `26F22E4B7919F166D464A31EA021D53F5324800C2503FF4584D0EB639D381CE7` |

```powershell
# Verify downloaded installer on Windows PowerShell
Get-FileHash .\Anticore_0.4.1_x64-setup.exe -Algorithm SHA256
```

```bash
# Verify downloaded package on macOS / Linux
shasum -a 256 Anticore_0.4.1_arm64.pkg
```

</details>

---

## 3. Architecture and Packet Pipeline

```mermaid
flowchart TD
    Win["Windows: WinDivert (L3/L4/L7)"] --> Classifier["First-Packet Classifier (decide_packet ~0.74 us)"]
    Mac["macOS: utun + pfctl Root CLI"] --> Classifier
    And["Android: VpnService + hev-socks5-tunnel (MTU 1500) + Local LanProxy"] --> Classifier

    Classifier --> Exempt{"Exemption & Scope Check"}
    Exempt -- ".gov.tr / .edu.tr / Banking / passthrough.txt / >1400 B" --> Direct["Direct Pass (Zero Modification)"]
    Exempt -- "all_sites On or Blacklist Match" --> Transform{"Protocol and Strategy"}

    Transform -- "TLS ClientHello (TCP 443)" --> TlsSplit["Surgical 3-Cut Split (2 / sni-9 / sni_mid) + 8 KB PQ Coalescing"]
    Transform -- "Fake TTL / Wrong Seq / Wrong Checksum" --> Decoy["Decoy Packet Injection"]
    Transform -- "HTTP (TCP 80)" --> HttpMod["Host Fragment / Case Mix / Space Removal"]
    Transform -- "QUIC (UDP 443)" --> QuicDrop["Drop QUIC -> Immediate TCP TLS Fallback"]
    Transform -- "Android DNS (UDP/TCP 53)" --> DohRace["Raced RFC 8484 DoH (1.1.1.1 / 8.8.8.8) + 120 s Cache + HTTPS/AAAA NOERROR"]

    TlsSplit --> Dest["Destination Server"]
    Decoy --> Dest
    HttpMod --> Dest
    QuicDrop --> Dest
    DohRace --> Dest

    TlsSplit -- "0-Byte ServerHello / Handshake Drop" --> AutoBypass["Auto Passthrough + FailureRingBuffer (50 Entries)"]
    AutoBypass --> Dest
```

### Repository Directory Map

```text
Anticore/
├── engine/
│   └── crates/
│       ├── anticore-core/            # Strategy engine, TLS/SNI parser, tester, profiles, proxy (DoH + ring buffer)
│       ├── anticore-transport-win/   # Windows WinDivert PacketTransport adapter
│       ├── anticore-transport-macos/ # macOS utun, pfctl, and raw socket transport crate
│       └── anticore-cli/             # Windows SCM daemon and macOS privileged CLI runner
├── desktop/
│   ├── src/                          # React 18.3, Tailwind CSS 4, 10 themes, 5 languages, TestCenter, Profiles
│   └── src-tauri/
│       ├── src/                      # Tauri 2.0 commands, service/tray controllers, Android JNI bridge
│       └── gen/android/              # Kotlin VpnService, hev-socks5-tunnel (MTU=1500), physical IPv6 gating
├── scripts/                          # package.ps1, macos-package.sh, macos-quick-install.sh, generate-banners.mjs
├── assets/                           # 3D shield emblem, TR/EN banners, social-preview.png, language badges
└── docs/                             # ARCHITECTURE, STRATEGIES, HANDOFF, TASKS, WORKLOG
```

---

## 4. Core Capabilities and v0.4.1 Highlights

| Subsystem | Engineering Specification |
| :--- | :--- |
| **Surgical 3-Cut Split and 15 Primitives** | Supports `fragment_tls`, `fragment_http`, `fake_ttl`, `auto_ttl`, `multi_split`, `fake_from_hex`, `fake_wrong_seq`, `fake_wrong_checksum`, `host_case`, `host_space`, `oob`, `window_size`, `http_method_case`, `http_absolute_uri`, and `http_lf`. |
| **Apply to All Sites (`all_sites`)** | Default on since `v0.4.0`: targets the first packet of every HTTP/HTTPS connection so unlisted domains open immediately; toggleable to list-only mode in Settings. |
| **Android v0.4.1 Core Overhaul** | Aligns `hevtunnel.yaml` and `VpnService.Builder` on `MTU=1500`, gates IPv6 tunnel routes via `hasGlobalPhysicalIpv6()`, and answers `HTTPS(65)`/`SVCB(64)` and disabled-IPv6 `AAAA(28)` queries with 0 ms empty `NOERROR`. |
| **Raced RFC 8484 DoH and Cache** | Adds a `1500 ms` raced RFC 8484 DoH resolver (`1.1.1.1` / `8.8.8.8`) with `TCP/53` fallback and a `120 s` wire-level DNS cache with `TXID` rewriting in `proxy.rs`. |
| **PQ Coalescing and Smart Safelist** | Coalesces fragmented Post-Quantum `ClientHello` records (`8 KB` / `25 ms`), exempts `.gov.tr`, `.edu.tr`, banking, and payment domains out of the box, and auto-exempts domains whose split handshake drops with zero ServerHello bytes. |
| **Diagnostics Ring (`FailureRingBuffer`)** | Captures up to `50` deduplicated connection failures per domain (`stage`, `reason`, `hit_count`) and exposes a one-tap Exempt control inside Test Center. |
| **Desktop Chassis and Quick Panel** | Frameless `1080x720` workstation window, `340x460` tray Quick Panel, Windows SCM daemon mode, and decoupled macOS unprivileged UI + privileged CLI execution. |
| **Themes and Localization** | **10 themes** (`Obsidian Core`, `Cyberpunk 2077`, `Quiet Luxury`, `Crimson Hazard`, `Cobalt Matrix`, `Amber CRT`, `Amethyst Nebula`, `Abyss Aqua`, `Solar Flare`, `Titanium Laboratory`) + system auto; **5 languages** (`tr`, `en`, `ru`, `de`, `fr`). |

---

## 5. Built-in ISP Profiles

All profiles below are defined in `engine/crates/anticore-core/src/profile.rs`. Every forward `Fixed(2)` and `SniMid` step executes the surgical 3-cut (`2`, `sni_offset - 9`, `sni_offset + sni_len / 2`) TLS ClientHello split.

| Profile ID | Display Name | Strategy Steps | Intended ISP / Scenario |
| :--- | :--- | :--- | :--- |
| `turk_telekom` | **Türk Telekom** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Huawei/ZTE DPI and standard SNI/DNS filtering |
| `superonline` | **Superonline** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Sandvine DPI and strict low-TTL / SNI inspection |
| `turknet` | **TurkNet** | `FakePacketBefore(ttl=4)` + `FragmentTls(SniMid)` + `FakeWrongSeq` | Light backbone inspection with SNI midpoint splitting |
| `vodafone` | **Vodafone** | `FakePacketBefore(ttl=5)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Calibrated `TTL=5` decoy depth for Vodafone paths |
| `turkcell` | **Turkcell** | `FakePacketBefore(ttl=3)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Tight `TTL=3` decoy handling for mobile and fixed links |
| `kablonet` | **Kablonet (Türksat)** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Tuned for Türksat and TTNet shared backbone filtering |
| `gaming` | **Gaming & Low Latency** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` | Minimal overhead bypass for Discord voice, Roblox, Steam, and competitive play |
| `universal` | **Universal** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Recommended default across all major Turkish ISP backbones |

---

## 6. Comparison Matrix

| Criterion | Traditional VPN | GoodbyeDPI | SplitWire | Anticore v0.4.1 |
| :--- | :--- | :--- | :--- | :--- |
| **Line Speed and Bandwidth** | 50-80% throughput drop | 100% line speed | 100% line speed | **100% line speed (`~0.74 us` first packet)** |
| **Gaming Ping** | +100-250 ms overhead | 0 ms overhead | 0 ms overhead | **0 ms overhead (initial packet only)** |
| **Supported Platforms** | Cross-platform | Windows only | Windows only | **Windows, macOS (`utun`), Android (rootless)** |
| **Remote Server Dependency** | Remote VPN relay | None (local) | None (local) | **None (100% on-device processing)** |
| **Surgical Multi-Split and PQ** | None (tunnel encryption) | Basic splitting | Basic splitting | **3-cut TLS split + 8 KB Post-Quantum coalescing** |
| **DoH and Auto Passthrough** | Provider-dependent | External DNS tool | Limited | **Raced RFC 8484 DoH + runtime auto passthrough** |
| **GUI and Tray Cockpit** | Standard client | Console only | Basic WinForms | **Tauri 2.0 + React 18.3 + `340x460` Quick Panel** |
| **Themes and Languages** | Light / Dark | None | None | **10 themes (+ System) · 5 languages (`tr/en/ru/de/fr`)** |
| **Verified OTA Updates** | Vendor-specific | Manual archive | Manual tracking | **GitHub OTA + Minisign Ed25519 signature check** |

---

## 7. Security, Verification, and Test Suite

### Security Boundaries

| Layer | Enforcement | Reference |
| :--- | :--- | :--- |
| **Zero Remote Tunneling** | Traffic flows directly between your device and destination server | [SECURITY.md](SECURITY.md) |
| **Signed Direct OTA** | `install_update_direct` allows only `github.com/.../releases/download/` URLs and validates Minisign Ed25519 signatures before execution | [`commands.rs`](desktop/src-tauri/src/commands.rs) |
| **Built-in Safelist** | Exempts `.gov.tr`, `.edu.tr`, banking, and payment domains plus automatic passthrough on handshake drops | [`proxy.rs`](engine/crates/anticore-core/src/proxy.rs) |
| **Memory-Safe Core** | Packet parsing and stream routing compiled in `Rust 2021` | [`engine/`](engine/) |

**Minisign Ed25519 Public Key:**

```text
dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1QTRFREEwMDFGNDFFNTMKUldSVEh2UUJvTzJrRmE3UGFDdG81YWtnYUdYSkhFdWQxVGJ0V2VVdHFKNDJvaGZRWS90TWx3ejMK
```

```powershell
minisign -Vm Anticore_0.4.1_x64-setup.exe -p anticore.key.pub
```

### Verified Test Suite (`v0.4.1`)

| Layer | Scope | Result | Notes |
| :--- | :--- | :---: | :--- |
| **Rust Core (`engine`)** | Strategy steps, TLS/SNI split, `proxy`, `tester`, transport mocks, capture filters | **`71 passed`** | `1 ignored` (live ISP test) |
| **Desktop Rust Backend (`desktop/src-tauri --lib`)** | Tauri commands, profile serialization, update verification | **`13 passed`** | `1 ignored` |
| **Frontend Suite (`vitest`)** | `11` test files (Dashboard, Setup, SupportView, TestCenter, Wizard, i18n, version) | **`48 passed`** | `tsc && vite build` clean |
| **Total Automated Verification** | Combined workspace checks (CI + Release pipelines green) | **`132 / 132`** | `2 ignored` live network tests; live on-device Android carrier/Wi-Fi field test pending |

---

## 8. Building from Source

### Prerequisites

- **Rust Toolchain:** `stable` (`rustup toolchain install stable`, 2021 Edition)
- **Node.js:** `22+` (verified on Node 22 in CI)
- **C/C++ Toolchain:** MSVC Build Tools (Windows) or Xcode Command Line Tools (macOS)
- **Android (Optional):** Android SDK + NDK with `tauri android` targets (`aarch64`, `armv7`, `i686`, `x86_64`)

```bash
# 1. Clone repository
git clone https://github.com/MonarchDevLab/Anticore.git
cd Anticore

# 2. Run core engine tests and release build
cd engine
cargo test --workspace
cargo build --release --workspace

# 3. Run frontend tests and build desktop bundles
cd ../desktop
npm ci
npm test
npm run build
npm run tauri build
```

```bash
# macOS (Apple Silicon + Intel) .pkg / .dmg packaging
chmod +x scripts/macos-package.sh
./scripts/macos-package.sh all

# Android Universal APK build
cd desktop
npx tauri android build --apk
```

---

## 9. Frequently Asked Questions (FAQ)

<details>
<summary><strong>1. Can Anticore trigger anti-cheat bans in online games (Valorant, CS2, LoL)?</strong></summary>

No. Anticore never injects into game executables, memory, or game server UDP/TCP streams. It manipulates only the initial HTTP/HTTPS handshake packets.

</details>

<details>
<summary><strong>2. Why do some antivirus products flag WinDivert?</strong></summary>

On Windows, Anticore loads the open-source `WinDivert` kernel packet capture driver. As with Wireshark or GoodbyeDPI, heuristic scanners occasionally flag raw kernel packet drivers. The full source code is auditable and official release binaries carry Minisign signatures.

</details>

<details>
<summary><strong>3. Why are Administrator or root privileges required on desktop?</strong></summary>

Loading a kernel packet filter driver on Windows (`WinDivert64.sys`) and managing `utun` / `pfctl` interfaces on macOS are restricted to privileged processes by the OS security model. The Android client uses standard rootless `VpnService`.

</details>

<details>
<summary><strong>4. How do I use Anticore on mobile devices?</strong></summary>

Install [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) directly on Android 7.0+ (no root required). The legacy desktop network-share / hotspot panel was removed in `v0.4.0`; the internal SOCKS5 `LanProxy` remains strictly as Android's local loopback tunnel bridge.

</details>

<details>
<summary><strong>5. What should I do if Discord hangs on "Starting..." or a specific site fails to connect?</strong></summary>

Use the **Network Repair** view to apply secure DNS and flush the resolver cache. Under `v0.4.1`, the **Test Center** failure card lists recent failed handshakes so you can add an affected domain to the `passthrough` exemption list with one click.

</details>

---

## 10. Brand Assets, Ownership, and License

| Asset | Specification | File |
| :--- | :--- | :--- |
| **3D Tactical Shield Emblem** | `1024x1024` transparent PNG quantum reactor shield | [`assets/anticore-3d-logo-transparent.png`](assets/anticore-3d-logo-transparent.png) |
| **GitHub Showcase Banners (TR / EN)** | `1920x840` high-resolution PNG and SVG vector headers | [`assets/banner.png`](assets/banner.png) · [`assets/banner-en.png`](assets/banner-en.png) · [`assets/banner.svg`](assets/banner.svg) |
| **OpenGraph Social Preview** | `1280x640` repository preview card | [`assets/social-preview.png`](assets/social-preview.png) |
| **Inactive Status Icon** | Secondary tray indicator icon for idle engine state | [`desktop/src-tauri/icons/icon-inactive.png`](desktop/src-tauri/icons/icon-inactive.png) |

- **Engineering and Ownership:** **Monolith Works** (`info@monolithworks.com.tr`)
- **Distribution Channel:** **MonarchDevLab** (`https://github.com/MonarchDevLab/Anticore`)
- **License:** Anticore source code is released under the [MIT License](LICENSE). See [CHANGELOG.md](CHANGELOG.md) for release history and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for bundled components (`WinDivert` LGPLv3/GPLv2, `WebView2`, Rust/npm dependencies).
