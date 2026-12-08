<div align="center">

<p align="center">
  <img src="assets/banner-en.png?v=0.4.1-r2" alt="Anticore - Zero-Loss DPI Circumvention Suite" width="100%" />
</p>

# ANTICORE

### Verlustfreie, lokale Open-Source-Suite zur DPI-Umgehung für Windows, macOS und Android

<p align="center">
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/v/release/MonarchDevLab/Anticore?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00F5A0" alt="Version" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/downloads/MonarchDevLab/Anticore/total?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00EDFF" alt="Downloads" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MonarchDevLab/Anticore/ci.yml?branch=main&style=for-the-badge&color=07090E&labelColor=0D131D&logo=githubactions&logoColor=00F5A0" alt="CI Status" /></a>
  <img src="https://img.shields.io/badge/Plattform-Windows%20%7C%20macOS%20%7C%20Android-07090E?style=for-the-badge&labelColor=0D131D&logo=windows&logoColor=00EDFF" alt="Plattform" />
  <img src="https://img.shields.io/badge/Stack-Rust%202021%20%C2%B7%20Tauri%202.0%20%C2%B7%20React%2018.3-07090E?style=for-the-badge&labelColor=0D131D&logo=rust&logoColor=FF642B" alt="Stack" />
  <img src="https://img.shields.io/badge/Treiber-WinDivert%20%C2%B7%20utun%20%C2%B7%20VpnService-07090E?style=for-the-badge&labelColor=0D131D&logo=shield&logoColor=00EDFF" alt="Treiber" />
  <img src="https://img.shields.io/badge/Tests-132%2F132%20Bestanden-07090E?style=for-the-badge&labelColor=0D131D&logo=checkmarx&logoColor=00F5A0" alt="Tests" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/Lizenz-MIT%20%C2%B7%20Minisign-07090E?style=for-the-badge&labelColor=0D131D&logo=opensourceinitiative&logoColor=FFFFFF" alt="Lizenz" /></a>
</p>

<p align="center">
  <strong>Chirurgisches 3-Schnitt-TLS-Splitting, schnelles RFC 8484 DoH und lokale Paketmanipulation</strong><br />
  <em>Entwickelt von Monolith Works · Bereitgestellt über MonarchDevLab</em>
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

## Inhaltsverzeichnis

- [1. Überblick](#1-überblick)
- [2. Downloads und Installation (v0.4.1)](#2-downloads-und-installation-v041)
- [3. Architektur und Paketpipeline](#3-architektur-und-paketpipeline)
- [4. Kernfunktionen und Neuheiten in v0.4.1](#4-kernfunktionen-und-neuheiten-in-v041)
- [5. Integrierte ISP-Profile](#5-integrierte-isp-profile)
- [6. Sicherheit und Testabdeckung](#6-sicherheit-und-testabdeckung)
- [7. Aus dem Quellcode kompilieren](#7-aus-dem-quellcode-kompilieren)
- [8. Häufige Fragen (FAQ)](#8-häufige-fragen-faq)
- [9. Eigentum und Lizenz](#9-eigentum-und-lizenz)

---

## 1. Überblick

**Anticore (`v0.4.1`)** ist eine quelloffene, rein lokal arbeitende Suite zur Umgehung von Deep Packet Inspection (DPI) und DNS-Filterung für Windows, macOS und Android. Ohne Umleitung über externe VPN-Server teilt Anticore ausschließlich das erste TCP-Anwendungspaket direkt auf Ihrem Gerät (`decide_packet` ~`0,74 us`), sodass volle Leitungsgeschwindigkeit und minimaler Ping erhalten bleiben. Der Kern basiert auf **Rust 2021**, kombiniert mit **Tauri 2.0**, **React 18.3**, **TypeScript 5.5** und **Tailwind CSS 4**.

---

## 2. Downloads und Installation (v0.4.1)

Alle offiziellen Pakete stehen auf der [v0.4.1 Release](https://github.com/MonarchDevLab/Anticore/releases/tag/v0.4.1)-Seite bereit.

### Windows x64

| Paket | Typ | Größe | Beschreibung | Download | Signatur |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **NSIS Setup** | `.exe` | `4.73 MB` | Standard-Installer mit Verknüpfungen und OTA-Updater | [Anticore_0.4.1_x64-setup.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe.sig) |
| **Standalone Portable** | `.exe` | `17.29 MB` | Einzeldatei ohne Installation mit integriertem Treiber | [Anticore.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe.sig) |
| **Enterprise MSI** | `.msi` | `6.78 MB` | Automatische Verteilung über GPO, Intune oder SCCM | [Anticore_0.4.1_x64_en-US.msi](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi.sig) |
| **Portables Archiv** | `.zip` | `6.94 MB` | Entpacken und starten ohne Registry-Einträge | [Anticore_0.4.1_x64-portable.zip](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-portable.zip) | Alle Releases |

### Android Universal APK (`minSdk 24` / Android 7.0+)

| Paket | Typ | Größe | Architekturen und Engine | Download |
| :--- | :--- | :---: | :--- | :--- |
| **Universal APK** | `.apk` | `47.73 MB` | `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64` · Rootloser `VpnService` + `hev-socks5-tunnel` (`MTU=1500`) + RFC 8484 DoH | [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) |

### macOS 11.0+ (Apple Silicon und Intel)

| Architektur | PKG-Installer | DMG-Abbild | CLI-Archiv | Hinweis |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon (`arm64`)** | [Anticore_0.4.1_arm64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg) (`7.69 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg.sig)) | [Anticore_0.4.1_aarch64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_aarch64.dmg) (`8.66 MB`) | [CLI arm64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-arm64-0.4.1.tar.gz) (`0.26 MB`) | M1 / M2 / M3 / M4 |
| **Intel (`x64`)** | [Anticore_0.4.1_x64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg) (`7.99 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg.sig)) | [Anticore_0.4.1_x64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.dmg) (`8.91 MB`) | [CLI x64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-x64-0.4.1.tar.gz) (`0.27 MB`) | x86_64 Mac |

```bash
# macOS Ein-Zeilen-Installation
curl -fsSL https://raw.githubusercontent.com/MonarchDevLab/Anticore/main/scripts/macos-quick-install.sh | bash
```

> [!IMPORTANT]
> **macOS Gatekeeper:** Bei unsignierten `.dmg`-Paketen setzt macOS das Quarantäne-Attribut. Das `.pkg`-Paket entfernt die Quarantäne automatisch; bei `.dmg`-Nutzung wählen Sie `Systemeinstellungen -> Datenschutz & Sicherheit -> Dennoch öffnen` oder `sudo xattr -cr /Applications/Anticore.app`.

<details>
<summary><strong>v0.4.1 SHA-256 Prüfsummen</strong></summary>

| Datei | Größe | SHA-256 |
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

</details>

---

## 3. Architektur und Paketpipeline

```mermaid
flowchart TD
    Win["Windows: WinDivert (L3/L4/L7)"] --> Classifier["Erstpaket-Klassifizierer (decide_packet ~0.74 us)"]
    Mac["macOS: utun + pfctl Root CLI"] --> Classifier
    And["Android: VpnService + hev-socks5-tunnel (MTU 1500) + LanProxy"] --> Classifier

    Classifier --> Exempt{"Ausnahme / Modus"}
    Exempt -- ".gov.tr / .edu.tr / Banken / passthrough.txt / >1400 B" --> Direct["Direkter Durchgang"]
    Exempt -- "all_sites Aktiv oder Blacklist" --> Transform{"Protokoll"}

    Transform -- "TLS ClientHello (TCP 443)" --> TlsSplit["3-Schnitt-Splitting (2 / sni-9 / sni_mid) + 8 KB PQ"]
    Transform -- "QUIC (UDP 443)" --> QuicDrop["QUIC-Drop -> Sofortiger TCP-TLS-Fallback"]
    Transform -- "Android DNS (UDP/TCP 53)" --> DohRace["Raced RFC 8484 DoH (1.1.1.1 / 8.8.8.8) + 120 s Cache + NOERROR"]

    TlsSplit --> Dest["Zielserver"]
    QuicDrop --> Dest
    DohRace --> Dest
    TlsSplit -- "0-Byte ServerHello" --> AutoBypass["Auto-Passthrough + FailureRingBuffer (50)"]
    AutoBypass --> Dest
```

---

## 4. Kernfunktionen und Neuheiten in v0.4.1

| Bereich | Technische Spezifikation |
| :--- | :--- |
| **Chirurgisches 3-Schnitt-Splitting** | Teilt `ClientHello` gleichzeitig an `2`, `sni_offset - 9` und SNI-Mitte (`15` `StepDto`-Primitive). |
| **Alle-Seiten-Modus (`all_sites`)** | Seit `v0.4.0` standardmäßig aktiv für jede HTTP/HTTPS-Verbindung; in den Einstellungen auf Listenmodus umschaltbar. |
| **Android v0.4.1 Netzwerkkern** | Einheitliche `MTU=1500` in `hevtunnel.yaml` und `VpnService.Builder`, physische IPv6-Prüfung (`hasGlobalPhysicalIpv6`), leeres `NOERROR` für `HTTPS(65)`/`AAAA(28)`. |
| **Raced DoH und DNS-Cache** | `1500 ms` paralleler RFC 8484 DoH-Resolver (`1.1.1.1` / `8.8.8.8`) mit `TCP/53`-Fallback und `120 s` Wire-Cache. |
| **PQ-Zusammenführung und Ausnahmen** | Führt fragmentierte Post-Quantum-`ClientHello`-Pakete bis `8 KB` (`25 ms`) zusammen; schützt `.gov.tr`, `.edu.tr` und Banken; automatischer Passthrough plus `50`-Einträge-`FailureRingBuffer` im Testcenter. |
| **Oberfläche und Lokalisierung** | `Tauri 2.0` + `React 18.3` (`1080x720` Hauptfenster, `340x460` Quick Panel), `10` Themes (+ System) und `5` Sprachen (`tr/en/ru/de/fr`). |

---

## 5. Integrierte ISP-Profile

Definiert in `engine/crates/anticore-core/src/profile.rs`: `turk_telekom` (`TTL=4`, `Fixed(2)`), `superonline` (`TTL=4`, `Fixed(2)`), `turknet` (`TTL=4`, `SniMid`), `vodafone` (`TTL=5`, `Fixed(2)`), `turkcell` (`TTL=3`, `Fixed(2)`), `kablonet` (`TTL=4`, `Fixed(2)`), `gaming` (`TTL=4`, `Fixed(2)`), `universal` (`TTL=4`, `Fixed(2)`).

---

## 6. Sicherheit und Testabdeckung

- **Minisign Ed25519 Öffentlicher Schlüssel:** `dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1QTRFREEwMDFGNDFFNTMKUldSVEh2UUJvTzJrRmE3UGFDdG81YWtnYUdYSkhFdWQxVGJ0V2VVdHFKNDJvaGZRWS90TWx3ejMK`
- **Verifizierung:** `minisign -Vm Anticore_0.4.1_x64-setup.exe -p anticore.key.pub` (siehe [SECURITY.md](SECURITY.md))
- **Automatisierte Tests (`v0.4.1`):** `71 passed` (`engine`, `1 ignored`) + `13 passed` (`desktop/src-tauri --lib`, `1 ignored`) + `48 passed` (`vitest`, `11` Dateien) = **`132 / 132`** bestanden (Live-Feldtest auf einem physischen Android-Gerät steht noch aus).

---

## 7. Aus dem Quellcode kompilieren

Voraussetzungen: **Rust `stable`** (2021 Edition), **Node.js `22+`**, MSVC Build Tools (Windows) bzw. Xcode CLI Tools (macOS).

```bash
git clone https://github.com/MonarchDevLab/Anticore.git
cd Anticore
cd engine && cargo test --workspace && cargo build --release --workspace
cd ../desktop && npm ci && npm test && npm run build && npm run tauri build
```

---

## 8. Häufige Fragen (FAQ)

<details>
<summary><strong>1. Besteht bei Online-Spielen (Valorant, CS2, LoL) ein Ban-Risiko?</strong></summary>

Nein. Anticore greift weder in Spielprozesse noch in Spielserver-Streams ein, sondern verarbeitet ausschließlich das erste HTTP/HTTPS-Handshake-Paket.

</details>

<details>
<summary><strong>2. Wie nutze ich Anticore mobil auf Android?</strong></summary>

Installieren Sie [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) direkt auf Android 7.0+ (ohne Root). Die frühere Desktop-Hotspot/Netzwerkfreigabe-Ansicht wurde in `v0.4.0` entfernt; der interne `LanProxy` dient nur noch der Android-Tunnelschleife.

</details>

---

## 9. Eigentum und Lizenz

- **Entwicklung und Rechte:** **Monolith Works** (`info@monolithworks.com.tr`) · **Distribution:** **MonarchDevLab**
- **Lizenz:** [MIT-Lizenz](LICENSE) · Drittanbieterhinweise: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) · Änderungsprotokoll: [CHANGELOG.md](CHANGELOG.md)
- Vollständige Dokumentation: [README.md (Türkçe)](README.md) · [README.en.md (English)](README.en.md)
