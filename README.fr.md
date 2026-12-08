<div align="center">

<p align="center">
  <img src="assets/banner-en.png?v=0.4.1-r2" alt="Anticore - Zero-Loss DPI Circumvention Suite" width="100%" />
</p>

# ANTICORE

### Suite open-source locale de contournement DPI sans perte de débit pour Windows, macOS et Android

<p align="center">
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/v/release/MonarchDevLab/Anticore?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00F5A0" alt="Version" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/downloads/MonarchDevLab/Anticore/total?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00EDFF" alt="Téléchargements" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MonarchDevLab/Anticore/ci.yml?branch=main&style=for-the-badge&color=07090E&labelColor=0D131D&logo=githubactions&logoColor=00F5A0" alt="Statut CI" /></a>
  <img src="https://img.shields.io/badge/Plateforme-Windows%20%7C%20macOS%20%7C%20Android-07090E?style=for-the-badge&labelColor=0D131D&logo=windows&logoColor=00EDFF" alt="Plateforme" />
  <img src="https://img.shields.io/badge/Stack-Rust%202021%20%C2%B7%20Tauri%202.0%20%C2%B7%20React%2018.3-07090E?style=for-the-badge&labelColor=0D131D&logo=rust&logoColor=FF642B" alt="Stack" />
  <img src="https://img.shields.io/badge/Pilotes-WinDivert%20%C2%B7%20utun%20%C2%B7%20VpnService-07090E?style=for-the-badge&labelColor=0D131D&logo=shield&logoColor=00EDFF" alt="Pilotes" />
  <img src="https://img.shields.io/badge/Tests-132%2F132%20R%C3%A9ussis-07090E?style=for-the-badge&labelColor=0D131D&logo=checkmarx&logoColor=00F5A0" alt="Tests" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licence-MIT%20%C2%B7%20Minisign-07090E?style=for-the-badge&labelColor=0D131D&logo=opensourceinitiative&logoColor=FFFFFF" alt="Licence" /></a>
</p>

<p align="center">
  <strong>Découpage chirurgical TLS en 3 coupes, DoH RFC 8484 rapide et moteur local sans relais distant</strong><br />
  <em>Conçu par Monolith Works · Distribué via MonarchDevLab</em>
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

## Table des matières

- [1. Aperçu](#1-aperçu)
- [2. Téléchargements et installation (v0.4.1)](#2-téléchargements-et-installation-v041)
- [3. Architecture et pipeline de paquets](#3-architecture-et-pipeline-de-paquets)
- [4. Capacités clés et nouveautés v0.4.1](#4-capacités-clés-et-nouveautés-v041)
- [5. Profils FAI intégrés](#5-profils-fai-intégrés)
- [6. Sécurité et suite de tests](#6-sécurité-et-suite-de-tests)
- [7. Compiler depuis les sources](#7-compiler-depuis-les-sources)
- [8. Questions fréquentes (FAQ)](#8-questions-fréquentes-faq)
- [9. Propriété et licence](#9-propriété-et-licence)

---

## 1. Aperçu

**Anticore (`v0.4.1`)** est une suite open-source et locale de contournement de l'inspection approfondie des paquets (DPI) et du filtrage DNS pour Windows, macOS et Android. Sans acheminer le trafic via des serveurs VPN tiers, Anticore fragmente uniquement le premier paquet applicatif TCP directement sur votre appareil (`decide_packet` en ~`0,74 us`), préservant 100 % du débit et la latence d'origine. Le moteur est développé en **Rust 2021** avec une interface **Tauri 2.0**, **React 18.3**, **TypeScript 5.5** et **Tailwind CSS 4**.

---

## 2. Téléchargements et installation (v0.4.1)

Tous les binaires officiels sont publiés sur la page [v0.4.1 Release](https://github.com/MonarchDevLab/Anticore/releases/tag/v0.4.1).

### Windows x64

| Paquet | Format | Taille | Usage et fonctionnalités | Téléchargement | Signature |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **Installateur NSIS** | `.exe` | `4.73 MB` | Raccourcis et mises à jour OTA signées par Minisign | [Anticore_0.4.1_x64-setup.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe.sig) |
| **Autonome Portable** | `.exe` | `17.29 MB` | Exécutable unique sans installation avec pilote intégré | [Anticore.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe.sig) |
| **MSI Entreprise** | `.msi` | `6.78 MB` | Déploiement silencieux via GPO, Microsoft Intune ou SCCM | [Anticore_0.4.1_x64_en-US.msi](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi.sig) |
| **Archive Portable** | `.zip` | `6.94 MB` | Extraire et lancer sans aucune écriture dans le registre | [Anticore_0.4.1_x64-portable.zip](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-portable.zip) | Toutes les versions |

### Android Universal APK (`minSdk 24` / Android 7.0+)

| Paquet | Format | Taille | Architectures et moteur | Téléchargement |
| :--- | :--- | :---: | :--- | :--- |
| **Universal APK** | `.apk` | `47.73 MB` | `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64` · `VpnService` sans root + `hev-socks5-tunnel` (`MTU=1500`) + DoH RFC 8484 | [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) |

### macOS 11.0+ (Apple Silicon et Intel)

| Architecture | Installateur PKG | Image DMG | Archive CLI | Cible |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon (`arm64`)** | [Anticore_0.4.1_arm64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg) (`7.69 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg.sig)) | [Anticore_0.4.1_aarch64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_aarch64.dmg) (`8.66 MB`) | [CLI arm64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-arm64-0.4.1.tar.gz) (`0.26 MB`) | M1 / M2 / M3 / M4 |
| **Intel (`x64`)** | [Anticore_0.4.1_x64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg) (`7.99 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg.sig)) | [Anticore_0.4.1_x64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.dmg) (`8.91 MB`) | [CLI x64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-x64-0.4.1.tar.gz) (`0.27 MB`) | Mac x86_64 |

```bash
# Installation rapide macOS en une commande
curl -fsSL https://raw.githubusercontent.com/MonarchDevLab/Anticore/main/scripts/macos-quick-install.sh | bash
```

> [!IMPORTANT]
> **macOS Gatekeeper :** macOS ajoute l'attribut de quarantaine aux `.dmg` open-source non notariés. L'installateur `.pkg` supprime automatiquement la quarantaine ; pour une image `.dmg`, utilisez `Réglages Système -> Confidentialité et sécurité -> Ouvrir quand même` ou `sudo xattr -cr /Applications/Anticore.app`.

<details>
<summary><strong>Sommes de contrôle SHA-256 v0.4.1</strong></summary>

| Fichier | Taille | SHA-256 |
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

## 3. Architecture et pipeline de paquets

```mermaid
flowchart TD
    Win["Windows: WinDivert (L3/L4/L7)"] --> Classifier["Classificateur 1er paquet (decide_packet ~0.74 us)"]
    Mac["macOS: utun + pfctl Root CLI"] --> Classifier
    And["Android: VpnService + hev-socks5-tunnel (MTU 1500) + LanProxy"] --> Classifier

    Classifier --> Exempt{"Exemption / Portée"}
    Exempt -- ".gov.tr / .edu.tr / Banques / passthrough.txt / >1400 B" --> Direct["Passage direct"]
    Exempt -- "all_sites Actif ou Blacklist" --> Transform{"Protocole"}

    Transform -- "TLS ClientHello (TCP 443)" --> TlsSplit["Découpe 3 coupes (2 / sni-9 / sni_mid) + 8 KB PQ"]
    Transform -- "QUIC (UDP 443)" --> QuicDrop["Rejet QUIC -> Repli TCP TLS immédiat"]
    Transform -- "Android DNS (UDP/TCP 53)" --> DohRace["DoH RFC 8484 parallèle (1.1.1.1 / 8.8.8.8) + Cache 120 s + NOERROR"]

    TlsSplit --> Dest["Serveur cible"]
    QuicDrop --> Dest
    DohRace --> Dest
    TlsSplit -- "0 octet ServerHello" --> AutoBypass["Passthrough auto + FailureRingBuffer (50)"]
    AutoBypass --> Dest
```

---

## 4. Capacités clés et nouveautés v0.4.1

| Sous-système | Spécification technique |
| :--- | :--- |
| **Découpe chirurgicale en 3 coupes** | Fragmente `ClientHello` simultanément à `2`, `sni_offset - 9` et au milieu du SNI (`15` primitives `StepDto`). |
| **Mode Tous les sites (`all_sites`)** | Activé par défaut depuis la `v0.4.0` sur chaque flux HTTP/HTTPS ; commutable en mode liste dans les paramètres. |
| **Noyau réseau Android v0.4.1** | Aligne `MTU=1500` entre `hevtunnel.yaml` et `VpnService.Builder`, vérifie IPv6 physique (`hasGlobalPhysicalIpv6`) et renvoie `NOERROR` vide pour `HTTPS(65)`/`AAAA(28)`. |
| **DoH RFC 8484 et cache DNS** | Résolution DoH parallèle (`1500 ms`) sur `1.1.1.1` / `8.8.8.8` avec repli `TCP/53` et cache DNS `120 s` à réécriture de `TXID`. |
| **Regroupement PQ et exemptions** | Regroupe les `ClientHello` Post-Quantum jusqu'à `8 KB` (`25 ms`), protège `.gov.tr`, `.edu.tr` et les banques, et alimente le `FailureRingBuffer` (`50` entrées) dans le Centre de test. |
| **Interface et personnalisation** | `Tauri 2.0` + `React 18.3` (`1080x720`, panneau rapide `340x460`), `10` thèmes (+ Système) et `5` langues (`tr/en/ru/de/fr`). |

---

## 5. Profils FAI intégrés

Définis dans `engine/crates/anticore-core/src/profile.rs` : `turk_telekom` (`TTL=4`, `Fixed(2)`), `superonline` (`TTL=4`, `Fixed(2)`), `turknet` (`TTL=4`, `SniMid`), `vodafone` (`TTL=5`, `Fixed(2)`), `turkcell` (`TTL=3`, `Fixed(2)`), `kablonet` (`TTL=4`, `Fixed(2)`), `gaming` (`TTL=4`, `Fixed(2)`), `universal` (`TTL=4`, `Fixed(2)`).

---

## 6. Sécurité et suite de tests

- **Clé publique Minisign Ed25519 :** `dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1QTRFREEwMDFGNDFFNTMKUldSVEh2UUJvTzJrRmE3UGFDdG81YWtnYUdYSkhFdWQxVGJ0V2VVdHFKNDJvaGZRWS90TWx3ejMK`
- **Vérification :** `minisign -Vm Anticore_0.4.1_x64-setup.exe -p anticore.key.pub` (voir [SECURITY.md](SECURITY.md))
- **Tests automatisés (`v0.4.1`) :** `71 passed` (`engine`, `1 ignored`) + `13 passed` (`desktop/src-tauri --lib`, `1 ignored`) + `48 passed` (`vitest`, `11` fichiers) = **`132 / 132`** validés (validation terrain sur appareil Android réel en attente).

---

## 7. Compiler depuis les sources

Prérequis : **Rust `stable`** (Edition 2021), **Node.js `22+`**, MSVC Build Tools (Windows) ou Xcode Command Line Tools (macOS).

```bash
git clone https://github.com/MonarchDevLab/Anticore.git
cd Anticore
cd engine && cargo test --workspace && cargo build --release --workspace
cd ../desktop && npm ci && npm test && npm run build && npm run tauri build
```

---

## 8. Questions fréquentes (FAQ)

<details>
<summary><strong>1. Anticore présente-t-il un risque de bannissement dans les jeux en ligne (Valorant, CS2, LoL) ?</strong></summary>

Non. Anticore ne modifie ni les fichiers, ni la mémoire, ni les flux des serveurs de jeu ; seul le premier paquet de négociation HTTP/HTTPS est traité.

</details>

<details>
<summary><strong>2. Comment utiliser Anticore sur mobile (Android) ?</strong></summary>

Installez directement [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) sur Android 7.0+ sans accès root. L'ancien écran bureau de partage réseau / point d'accès a été retiré en `v0.4.0` ; le `LanProxy` interne sert uniquement au tunnel local Android.

</details>

---

## 9. Propriété et licence

- **Ingénierie et propriété :** **Monolith Works** (`info@monolithworks.com.tr`) · **Canal de distribution :** **MonarchDevLab**
- **Licence :** [Licence MIT](LICENSE) · Mentions tierces : [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) · Journal : [CHANGELOG.md](CHANGELOG.md)
- Documentation complète : [README.md (Türkçe)](README.md) · [README.en.md (English)](README.en.md)
