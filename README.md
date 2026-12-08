<div align="center">

<p align="center">
  <img src="assets/banner.png?v=0.4.1-r2" alt="Anticore - Windows, macOS ve Android DPI Atlatma Motoru" width="100%" />
</p>

# ANTICORE

### Windows, macOS ve Android için Sıfır Hız Kayıplı DPI Atlatma ve Paket Manipülasyon Paketi

<p align="center">
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/v/release/MonarchDevLab/Anticore?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00F5A0" alt="Sürüm" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/downloads/MonarchDevLab/Anticore/total?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00EDFF" alt="Toplam İndirme" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MonarchDevLab/Anticore/ci.yml?branch=main&style=for-the-badge&color=07090E&labelColor=0D131D&logo=githubactions&logoColor=00F5A0" alt="CI Durumu" /></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Android-07090E?style=for-the-badge&labelColor=0D131D&logo=windows&logoColor=00EDFF" alt="Platform" />
  <img src="https://img.shields.io/badge/Y%C4%B1%C4%9F%C4%B1n-Rust%202021%20%C2%B7%20Tauri%202.0%20%C2%B7%20React%2018.3-07090E?style=for-the-badge&labelColor=0D131D&logo=rust&logoColor=FF642B" alt="Teknoloji Yığını" />
  <img src="https://img.shields.io/badge/S%C3%BCr%C3%BCc%C3%BCler-WinDivert%20%C2%B7%20utun%20%C2%B7%20VpnService-07090E?style=for-the-badge&labelColor=0D131D&logo=shield&logoColor=00EDFF" alt="Çekirdek Sürücüler" />
  <img src="https://img.shields.io/badge/Do%C4%9Frulama-132%2F132%20Ge%C3%A7ti-07090E?style=for-the-badge&labelColor=0D131D&logo=checkmarx&logoColor=00F5A0" alt="Doğrulama" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/Lisans-MIT%20%C2%B7%20Minisign-07090E?style=for-the-badge&labelColor=0D131D&logo=opensourceinitiative&logoColor=FFFFFF" alt="Lisans" /></a>
</p>

<p align="center">
  <strong>Cerrahi 3 Kesimli TLS Bölme, Yarışlı RFC 8484 DoH ve Yerel Öncelikli Ağ Özgürlüğü Motoru</strong><br />
  <em>Geliştirici: Monolith Works · Dağıtım: MonarchDevLab</em>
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

## İçindekiler

- [1. Genel Bakış](#1-genel-bakış)
- [2. Dağıtım Paketleri ve Kurulum (v0.4.1)](#2-dağıtım-paketleri-ve-kurulum-v041)
- [3. Mimari ve Paket Akış Hattı](#3-mimari-ve-paket-akış-hattı)
- [4. Temel Yetenekler ve v0.4.1 Yenilikleri](#4-temel-yetenekler-ve-v041-yenilikleri)
- [5. Yerleşik ISP Profilleri](#5-yerleşik-isp-profilleri)
- [6. Karşılaştırma Matrisi](#6-karşılaştırma-matrisi)
- [7. Güvenlik, Doğrulama ve Test Paketi](#7-güvenlik-doğrulama-ve-test-paketi)
- [8. Kaynak Koddan Derleme](#8-kaynak-koddan-derleme)
- [9. Sıkça Sorulan Sorular (SSS)](#9-sıkça-sorulan-sorular-sss)
- [10. Marka Varlıkları, Mülkiyet ve Lisans](#10-marka-varlıkları-mülkiyet-ve-lisans)

---

## 1. Genel Bakış

**Anticore (`v0.4.1`)**, internet servis sağlayıcılarının (İSS) uyguladığı Derin Paket İnceleme (DPI) ve DNS zehirleme filtrelerini trafik verinizi hiçbir uzak VPN veya vekil sunucuya yönlendirmeden aşan açık kaynaklı bir masaüstü ve mobil ağ motorudur. Çekirdek motor **Rust 2021** ile derlenir; masaüstü ve Android uygulaması **Tauri 2.0**, **React 18.3**, **TypeScript 5.5** ve **Tailwind CSS 4** üzerinde çalışır.

1. **Sıfır Hız ve Ping Kaybı:** Her TCP bağlantısının yalnızca ilk uygulama katmanı paketi (TLS `ClientHello` veya HTTP `GET` başlığı) incelenir. `decide_packet` karar yolu yaklaşık `0,74 µs` içinde tamamlanır; `1400` bayt üzerindeki dosya transferi ve medya akışı paketleri doğrudan çekirdekten geçer.
2. **Cerrahi 3 Kesimli TLS Bölme ve Post-Quantum Uyumluluğu:** İleri yönlü profillerde TLS `ClientHello` kaydı `2`, `sni_offset - 9` ve SNI ortası noktalarından eş zamanlı olarak 4 segmente bölünür. Android tünel proxy katmanı `8 KB` (`25 ms`) boyutuna kadar parçalanmış Post-Quantum el sıkışmalarını birleştirip yeniden böler.
3. **Tüm Siteler Modu ve Akıllı Muafiyet (`v0.4.0` / `v0.4.1`):** Varsayılan açık `all_sites` ayarı manuel liste gerektirmeden tüm HTTP/HTTPS bağlantılarının ilk paketine uygulanır (isteğe bağlı olarak yalnızca liste moduna alınabilir). `.gov.tr`, `.edu.tr`, yerli bankalar ve ödeme altyapıları yerleşik olarak muaf tutulur; bölünmüş el sıkışması yanıt almadan düşen hedefler çalışma zamanında otomatik passthrough listesine alınır.
4. **Yerel Öncelikli Çapraz Platform Mimarisi:** Windows'ta `WinDivert`, macOS'ta izole root CLI motoru (`utun` + `pfctl`) ve Android'de rootsuz `VpnService` + `hev-socks5-tunnel` (`MTU=1500`) + yerel `LanProxy` SOCKS5/DoH köprüsü ile tek Rust çekirdeğini paylaşır.

> **Yerel İşleme ve Sıfır Sızıntı Güvencesi:** Anticore trafik içeriğinizi uzak sunuculara tünellemez. İkili dağıtım paketleri GitHub Actions üzerinde deterministik biçimde derlenir; doğrudan uygulama içi güncellemeler gömülü **Minisign Ed25519** açık anahtarıyla doğrulanır.

---

## 2. Dağıtım Paketleri ve Kurulum (v0.4.1)

Tüm resmi kurulum paketleri [v0.4.1 Release](https://github.com/MonarchDevLab/Anticore/releases/tag/v0.4.1) sayfasında yayınlanmaktadır.

### Windows x64 Paketleri

| Paket | Tür | Boyut | Mimari ve Özellik | İndirme | İmza |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **NSIS Kurulum** | `.exe` | `4.73 MB` | Başlat menüsü, masaüstü kısayolu, OTA güncelleyici | [Anticore_0.4.1_x64-setup.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe.sig) |
| **Bağımsız Taşınabilir** | `.exe` | `17.29 MB` | Kurulumsuz tek çalıştırılabilir GUI ikilisi (gömülü sürücü) | [Anticore.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe.sig) |
| **Kurumsal MSI** | `.msi` | `6.78 MB` | Active Directory GPO, Intune ve SCCM sessiz dağıtımı | [Anticore_0.4.1_x64_en-US.msi](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi.sig) |
| **Taşınabilir Arşiv** | `.zip` | `6.94 MB` | Çıkar ve çalıştır zip paketi (kayıt defterine dokunmaz) | [Anticore_0.4.1_x64-portable.zip](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-portable.zip) | Tüm Sürümler |

### Android Evrensel Paket (`minSdk 24` / Android 7.0+)

| Paket | Tür | Boyut | Desteklenen Mimariler ve Çekirdek | İndirme |
| :--- | :--- | :---: | :--- | :--- |
| **Universal APK** | `.apk` | `47.73 MB` | `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64` · Rootsuz `VpnService` + `hev-socks5-tunnel` (`MTU=1500`) + RFC 8484 DoH | [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) |

### macOS 11.0+ Dağıtım Paketleri (Apple Silicon ve Intel)

| Mimari | PKG Kurulum | DMG Disk Kalıbı | CLI Arşivi | Not |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon (`arm64`)** | [Anticore_0.4.1_arm64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg) (`7.69 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg.sig)) | [Anticore_0.4.1_aarch64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_aarch64.dmg) (`8.66 MB`) | [CLI arm64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-arm64-0.4.1.tar.gz) (`0.26 MB`) | M1 / M2 / M3 / M4 |
| **Intel (`x64`)** | [Anticore_0.4.1_x64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg) (`7.99 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg.sig)) | [Anticore_0.4.1_x64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.dmg) (`8.91 MB`) | [CLI x64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-x64-0.4.1.tar.gz) (`0.27 MB`) | x86_64 Mac |

**macOS Tek Satır Otomatik Kurulum:**

```bash
curl -fsSL https://raw.githubusercontent.com/MonarchDevLab/Anticore/main/scripts/macos-quick-install.sh | bash
```

**macOS Doğrudan `.pkg` Kurulumu:**

```bash
# Apple Silicon Mac (M1 / M2 / M3 / M4)
curl -LO https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg && sudo installer -pkg Anticore_0.4.1_arm64.pkg -target /

# Intel Tabanlı Mac
curl -LO https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg && sudo installer -pkg Anticore_0.4.1_x64.pkg -target /
```

> [!IMPORTANT]
> **macOS Gatekeeper "Hasar Görmüş" Uyarısı:** Apple Developer imzası içermeyen açık kaynak `.dmg` kalıplarında macOS `com.apple.quarantine` özniteliği ekler. Önerilen yol olan **`.pkg`** kurulumu karantinayı temizler; DMG kullanıyorsanız `Sistem Ayarları -> Gizlilik ve Güvenlik -> Yine de Aç` yolunu kullanın veya `sudo xattr -cr /Applications/Anticore.app` komutunu çalıştırın.

> [!NOTE]
> **macOS Ağ Yetkisi:** `utun` arayüzü ve `pfctl` yönlendirme kuralları `root` yetkisi gerektirir. Tauri arayüzü yetkisiz süreçte çalışır; uygulama içi "Kalıcı Yönetici İzni Ver" seçeneği ile `/etc/sudoers.d/anticore` tanımlanabilir veya CLI motoru `sudo /Applications/Anticore.app/Contents/MacOS/anticore-cli run` ile başlatılabilir.

<details>
<summary><strong>v0.4.1 SHA-256 Sağlama Toplamları ve Doğrulama Komutları</strong></summary>

| Dosya | Boyut | SHA-256 Özeti |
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
# Windows PowerShell SHA-256 kontrolü
Get-FileHash .\Anticore_0.4.1_x64-setup.exe -Algorithm SHA256
```

```bash
# macOS / Linux SHA-256 kontrolü
shasum -a 256 Anticore_0.4.1_arm64.pkg
```

</details>

---

## 3. Mimari ve Paket Akış Hattı

```mermaid
flowchart TD
    Win["Windows: WinDivert (L3/L4/L7)"] --> Classifier["İlk Paket Sınıflandırıcı (decide_packet ~0.74 us)"]
    Mac["macOS: utun + pfctl Root CLI"] --> Classifier
    And["Android: VpnService + hev-socks5-tunnel (MTU 1500) + Yerel LanProxy"] --> Classifier

    Classifier --> Exempt{"Muafiyet / Kapsam Kontrolü"}
    Exempt -- ".gov.tr / .edu.tr / Banka / passthrough.txt / >1400 B" --> Direct["Doğrudan Geçiş (Sıfır Müdahale)"]
    Exempt -- "all_sites Açık veya Blacklist Eşleşmesi" --> Transform{"Protokol ve Strateji"}

    Transform -- "TLS ClientHello (TCP 443)" --> TlsSplit["Cerrahi 3 Kesimli Bölme (2 / sni-9 / sni_mid) + 8 KB PQ Birleştirme"]
    Transform -- "Fake TTL / Wrong Seq / Wrong Checksum" --> Decoy["Sahte Öncü Paket Enjeksiyonu"]
    Transform -- "HTTP (TCP 80)" --> HttpMod["Host Parçalama / Harf Karışımı / Boşluk Kaldırma"]
    Transform -- "QUIC (UDP 443)" --> QuicDrop["QUIC Düşürme -> Anlık TCP TLS Geri Dönüşü"]
    Transform -- "Android DNS (UDP/TCP 53)" --> DohRace["Yarışlı RFC 8484 DoH (1.1.1.1 / 8.8.8.8) + 120 sn Önbellek + HTTPS/AAAA NOERROR"]

    TlsSplit --> Dest["Hedef Sunucu"]
    Decoy --> Dest
    HttpMod --> Dest
    QuicDrop --> Dest
    DohRace --> Dest

    TlsSplit -- "0 Bayt ServerHello / El Sıkışma Düşüşü" --> AutoBypass["Otomatik Passthrough + FailureRingBuffer (50 Kayıt)"]
    AutoBypass --> Dest
```

### Depo Dizin Yapısı

```text
Anticore/
├── engine/
│   └── crates/
│       ├── anticore-core/            # Çekirdek strateji, TLS/SNI ayrıştırıcı, tester, profile, proxy (DoH + ring buffer)
│       ├── anticore-transport-win/   # Windows WinDivert PacketTransport sürücü bağlayıcısı
│       ├── anticore-transport-macos/ # macOS utun, pfctl ve raw socket transport katmanı
│       └── anticore-cli/             # Windows SCM servisi ve macOS arka plan CLI çalıştırıcısı
├── desktop/
│   ├── src/                          # React 18.3, Tailwind CSS 4, 10 tema, 5 dil i18n, TestCenter ve Profiller
│   └── src-tauri/
│       ├── src/                      # Tauri 2.0 komutları, service/tray yöneticisi ve Android JNI köprüsü
│       └── gen/android/              # Kotlin VpnService, hev-socks5-tunnel (MTU=1500) ve IPv6 denetimi
├── scripts/                          # package.ps1, macos-package.sh, macos-quick-install.sh, generate-banners.mjs
├── assets/                           # 3D amblem, TR/EN bannerlar, social-preview.png, dil rozetleri
└── docs/                             # ARCHITECTURE, STRATEGIES, HANDOFF, TASKS, WORKLOG
```

---

## 4. Temel Yetenekler ve v0.4.1 Yenilikleri

| Alt Sistem | Teknik Özellik ve Mimari Karşılığı |
| :--- | :--- |
| **Cerrahi 3 Kesimli Bölme ve 15 İlkel** | `fragment_tls`, `fragment_http`, `fake_ttl`, `auto_ttl`, `multi_split`, `fake_from_hex`, `fake_wrong_seq`, `fake_wrong_checksum`, `host_case`, `host_space`, `oob`, `window_size`, `http_method_case`, `http_absolute_uri` ve `http_lf` ilkel adımları. |
| **Tüm Sitelere Uygula (`all_sites`)** | `v0.4.0` itibarıyla varsayılan açıktır; listede olmayan engelli alan adları ve aynalar dahil her HTTP/HTTPS akışının ilk paketini hedefler. Ayarlar üzerinden yalnızca `Blacklist` moduna geçirilebilir. |
| **Android v0.4.1 Çekirdek Onarımı** | `hevtunnel.yaml` ve `VpnService.Builder` üzerinde `MTU=1500` hizalaması, fiziksel ağda küresel unicast IPv6 + varsayılan rota kontrolü (`hasGlobalPhysicalIpv6`), kapalı IPv6 `AAAA(28)` ve `HTTPS(65)`/`SVCB(64)` için 0 ms boş `NOERROR`. |
| **Yarışlı RFC 8484 DoH ve Önbellek** | `proxy.rs` içinde `1500 ms` yarışlı RFC 8484 DoH (`1.1.1.1` / `8.8.8.8`), `TCP/53` yedeği ve `TXID` yeniden yazımlı `120 sn` TTL wire-level DNS önbelleği. |
| **Post-Quantum Birleştirme ve Muafiyet** | `8 KB` (`25 ms`) parçalı Post-Quantum `ClientHello` birleştirme, yerleşik `.gov.tr` / `.edu.tr` / banka muafiyeti ve `ServerHello` gelmeden düşen bölünmüş el sıkışmalarda otomatik passthrough. |
| **Teşhis Halkası (`FailureRingBuffer`)** | `50` kayıtlı tekilleştirici hata halkası (`stage`, `reason`, `hit_count`) ve Test Merkezi üzerinde tek tıkla "Muaf Tut" (`passthrough.txt`) kontrol paneli. |
| **Masaüstü Kabuğu ve Quick Panel** | Çerçevesiz `1080x720` ana pencere, `340x460` sistem tepsisi Quick Panel, Windows SCM servis modu, macOS yetkisiz GUI + root CLI ayrımı. |
| **Tema ve Çoklu Dil Desteği** | **10 özel tema** (`Obsidian Core`, `Cyberpunk 2077`, `Quiet Luxury`, `Crimson Hazard`, `Cobalt Matrix`, `Amber CRT`, `Amethyst Nebula`, `Abyss Aqua`, `Solar Flare`, `Titanium Laboratory`) + Sistem otomatik modu; **5 dil** (`tr`, `en`, `ru`, `de`, `fr`). |

---

## 5. Yerleşik ISP Profilleri

Çekirdek profiller `engine/crates/anticore-core/src/profile.rs` içinde tanımlıdır. İleri yönlü `Fixed(2)` ve `SniMid` adımlarının tamamı TLS `ClientHello` için cerrahi 3 kesimli (`2`, `sni_offset - 9`, `sni_offset + sni_len / 2`) bölmeyi uygular.

| Profil ID | Görünen Ad | Strateji Adımları | Hedeflenen İSS / Kullanım Senaryosu |
| :--- | :--- | :--- | :--- |
| `turk_telekom` | **Türk Telekom** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Huawei/ZTE DPI ve standart SNI/DNS filtreleri |
| `superonline` | **Superonline** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Sandvine DPI, düşük TTL düşürme ve katı SNI incelemesi |
| `turknet` | **TurkNet** | `FakePacketBefore(ttl=4)` + `FragmentTls(SniMid)` + `FakeWrongSeq` | Hafif omurga denetimi ve SNI orta nokta bölmesi |
| `vodafone` | **Vodafone** | `FakePacketBefore(ttl=5)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Vodafone sabit ve mobil TTL penceresine uyumlu ayar |
| `turkcell` | **Turkcell** | `FakePacketBefore(ttl=3)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Mobil ve sabit hatlar için sıkı `TTL=3` sahte paket ayarı |
| `kablonet` | **Kablonet (Türksat)** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Türksat ve TTNet omurga kurallarıyla uyumlu profil |
| `gaming` | **Oyun ve Düşük Gecikme** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` | Discord ses, Roblox, Steam ve rekabetçi oyunlarda minimum müdahale |
| `universal` | **Evrensel** | `FakePacketBefore(ttl=4)` + `FragmentTls(Fixed(2))` + `FakeWrongSeq` | Tüm büyük İSS omurgaları için varsayılan önerilen başlangıç profili |

---

## 6. Karşılaştırma Matrisi

| Teknik Kriter | Geleneksel VPN | GoodbyeDPI | SplitWire | Anticore v0.4.1 |
| :--- | :--- | :--- | :--- | :--- |
| **İndirme Hızı ve Hat** | %50-80 bant genişliği kaybı | %100 tam hat | %100 tam hat | **%100 tam hat (`~0,74 µs` ilk paket)** |
| **Oyun Pingi** | +100-250 ms ek gecikme | 0 ms ek gecikme | 0 ms ek gecikme | **0 ms ek gecikme (yalnızca ilk paket)** |
| **Platform Desteği** | Çoklu platform | Yalnızca Windows | Yalnızca Windows | **Windows, macOS (`utun`), Android (rootsuz)** |
| **Uzak Sunucu Gereksinimi** | Uzak VPN sunucusu | Yok (yerel) | Yok (yerel) | **Yok (%100 yerel cihazda işleme)** |
| **Cerrahi Çoklu Bölme ve PQ** | Yok (tünel şifreleme) | Temel bölme | Temel bölme | **3 kesimli TLS + 8 KB Post-Quantum birleştirme** |
| **DoH ve Otomatik Muafiyet** | Sağlayıcıya bağlı | Harici DNS aracı | Sınırlı | **Yarışlı RFC 8484 DoH + otomatik passthrough** |
| **Arayüz ve Tepsi Kokpiti** | Standart istemci | Yalnızca konsol | Temel WinForms | **Tauri 2.0 + React 18.3 + `340x460` Quick Panel** |
| **Tema ve Dil** | Açık / Koyu | Yok | Yok | **10 tema (+ Sistem) · 5 dil (`tr/en/ru/de/fr`)** |
| **Doğrulanmış Güncelleme** | İstemciye bağlı | Manuel arşiv | Manuel takip | **GitHub OTA + Minisign Ed25519 imzası** |

---

## 7. Güvenlik, Doğrulama ve Test Paketi

### Güvenlik ve Gizlilik Sınırları

| Katman | Uygulanan Güvence | İlgili Kaynak |
| :--- | :--- | :--- |
| **Sıfır Uzak Tünel** | Trafik üçüncü taraf VPN veya proxy sunucularına aktarılmaz | [SECURITY.md](SECURITY.md) |
| **İmzalı Doğrudan OTA** | `install_update_direct` yalnızca `github.com/.../releases/download/` URL'lerini kabul eder ve çalıştırmadan önce Minisign imzasını doğrular | [`commands.rs`](desktop/src-tauri/src/commands.rs) |
| **Resmi ve Banka Muafiyeti** | `.gov.tr`, `.edu.tr`, bankacılık ve ödeme kök alan adları varsayılan olarak bölünmez; hatalı hedefler otomatik passthrough'a geçer | [`proxy.rs`](engine/crates/anticore-core/src/proxy.rs) |
| **Bellek Güvenliği** | Çekirdek paket ayrıştırma ve akış yönlendirme `Rust 2021` ile derlenir | [`engine/`](engine/) |

**Minisign Ed25519 Açık Anahtarı:**

```text
dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1QTRFREEwMDFGNDFFNTMKUldSVEh2UUJvTzJrRmE3UGFDdG81YWtnYUdYSkhFdWQxVGJ0V2VVdHFKNDJvaGZRWS90TWx3ejMK
```

```powershell
minisign -Vm Anticore_0.4.1_x64-setup.exe -p anticore.key.pub
```

### Otomatik Test Doğrulaması (`v0.4.1`)

| Katman | Kapsam | Sonuç | Not |
| :--- | :--- | :---: | :--- |
| **Rust Çekirdek Motor (`engine`)** | Strateji, TLS/SNI bölme, `proxy`, `tester`, taşıma mock ve filtre testleri | **`71 passed`** | `1 ignored` (canlı İSS ağ testi) |
| **Masaüstü Rust Arka Uç (`desktop/src-tauri --lib`)** | Tauri komutları, profil/güncelleme doğrulama ve birim testleri | **`13 passed`** | `1 ignored` |
| **Frontend Test Paketi (`vitest`)** | `11` test dosyası (Dashboard, Setup, SupportView, TestCenter, Wizard, i18n, sürüm) | **`48 passed`** | `tsc && vite build` temiz |
| **Toplam Otomatik Doğrulama** | Tüm katmanlar birleşik (`CI` + `Release` iş akışları yeşil) | **`132 / 132`** | `2 ignored` canlı ağ testi; gerçek Android cihaz saha doğrulaması beklenmektedir |

---

## 8. Kaynak Koddan Derleme

### Ön Koşullar

- **Rust Toolchain:** `stable` (`rustup toolchain install stable`, 2021 Edition)
- **Node.js:** `22+` (CI hattında Node 22 ile doğrulanır)
- **C/C++ Derleyici:** Windows için MSVC Build Tools; macOS için Xcode Command Line Tools (`clang`)
- **Android (İsteğe Bağlı):** Android SDK + NDK ve `tauri android` hedefleri (`aarch64`, `armv7`, `i686`, `x86_64`)

```bash
# 1. Depoyu klonlayın
git clone https://github.com/MonarchDevLab/Anticore.git
cd Anticore

# 2. Çekirdek motor testleri ve release derlemesi
cd engine
cargo test --workspace
cargo build --release --workspace

# 3. Masaüstü ön yüz testleri ve Tauri paketleme
cd ../desktop
npm ci
npm test
npm run build
npm run tauri build
```

```bash
# macOS (Apple Silicon + Intel) .pkg / .dmg paketleme
chmod +x scripts/macos-package.sh
./scripts/macos-package.sh all

# Android Universal APK derleme
cd desktop
npx tauri android build --apk
```

---

## 9. Sıkça Sorulan Sorular (SSS)

<details>
<summary><strong>1. Anticore çevrimiçi oyunlarda (Valorant, CS2, LoL) ban riski oluşturur mu?</strong></summary>

Hayır. Anticore oyun dosyalarına, oyun süreçlerinin belleğine veya oyun sunucu paketlerine müdahale etmez. Yalnızca HTTP/HTTPS TCP bağlantılarının ilk paketini parçalayarak hedef sunucuya doğrudan ulaştırır.

</details>

<details>
<summary><strong>2. Antivirüs yazılımları WinDivert nedeniyle neden uyarı verebilir?</strong></summary>

Anticore Windows'ta açık kaynaklı `WinDivert` paket yakalama sürücüsünü kullanır. Çekirdek düzeyinde ağ paketi yönlendiren tüm araçlar (Wireshark, GoodbyeDPI vb.) gibi bazı güvenlik yazılımları sezgisel uyarı üretebilir. Tüm kaynak kodu herkese açıktır ve sürüm ikilileri Minisign ile imzalanmıştır.

</details>

<details>
<summary><strong>3. Windows ve macOS üzerinde neden yönetici yetkisi gerekiyor?</strong></summary>

Windows'ta `.sys` çekirdek ağ sürücüsü yüklemek, macOS'ta ise `utun` tünel arayüzü ve `pfctl` kurallarını yönetmek işletim sistemi güvenliği gereği yönetici/root yetkisi ister. Android istemcisi ise standart `VpnService` izni ile root gerektirmeden çalışır.

</details>

<details>
<summary><strong>4. Mobil cihazlarda (Android / iOS) nasıl kullanılır?</strong></summary>

Android cihazlar için [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) uygulamasını doğrudan kurup root olmadan çalıştırabilirsiniz. Masaüstü uygulamasındaki eski ağ paylaşımı / Hotspot arayüzü `v0.4.0` sürümünde kaldırılmıştır; yerel SOCKS5 köprüsü yalnızca Android tüneli içinde dahili olarak kullanılır.

</details>

<details>
<summary><strong>5. Discord "Starting..." döngüsünde kalıyor veya bir site açılmıyorsa ne yapmalıyım?</strong></summary>

Discord için **Ağ Onarımı** sekmesinden güvenli DNS uygulama ve ağ yığınını yenileme araçlarını çalıştırın. `v0.4.1` ile birlikte **Test Merkezi** ekranındaki son hata alan siteler kartından el sıkışma hatası veren bir alan adını tek tıkla muafiyet (`passthrough`) listesine ekleyebilirsiniz.

</details>

---

## 10. Marka Varlıkları, Mülkiyet ve Lisans

| Varlık | Özellik | Dosya |
| :--- | :--- | :--- |
| **3D Taktik Kalkan Amblemi** | `1024x1024` şeffaf PNG kuantum çekirdek amblemi | [`assets/anticore-3d-logo-transparent.png`](assets/anticore-3d-logo-transparent.png) |
| **GitHub Başlık Afişi (TR / EN)** | `1920x840` yüksek çözünürlüklü PNG ve SVG vektör başlıklar | [`assets/banner.png`](assets/banner.png) · [`assets/banner-en.png`](assets/banner-en.png) · [`assets/banner.svg`](assets/banner.svg) |
| **Sosyal Önizleme Kartı** | `1280x640` OpenGraph önizleme görseli | [`assets/social-preview.png`](assets/social-preview.png) |
| **Çevrimdışı Durum İkonu** | Motor pasifken tepside kullanılan ikincil ikon | [`desktop/src-tauri/icons/icon-inactive.png`](desktop/src-tauri/icons/icon-inactive.png) |

- **Mühendislik ve Mülkiyet:** **Monolith Works** (`info@monolithworks.com.tr`)
- **Açık Kaynak Dağıtım Kanalı:** **MonarchDevLab** (`https://github.com/MonarchDevLab/Anticore`)
- **Lisans:** Anticore kaynak kodu [MIT Lisansı](LICENSE) ile lisanslanmıştır. Değişiklik geçmişi için [CHANGELOG.md](CHANGELOG.md), üçüncü taraf bileşen bildirimleri (`WinDivert` LGPLv3/GPLv2, `WebView2`, Rust/npm crate lisansları) için [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) dosyalarına bakın.
