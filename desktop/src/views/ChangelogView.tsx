import { useState, useMemo } from "react";
import {
  Sparkles,
  Wrench,
  ShieldCheck,
  Zap,
  ExternalLink,
  Search,
  Tag,
  Calendar,
  Layers,
} from "lucide-react";
import { useI18n } from "../lib/i18n";
import { api } from "../lib/tauri";

interface ChangeItem {
  type: "feature" | "fix" | "security" | "perf";
  textTr: string;
  textEn: string;
}

interface ReleaseEntry {
  version: string;
  titleTr: string;
  titleEn: string;
  date: string;
  isLatest?: boolean;
  highlightTr?: string;
  highlightEn?: string;
  changes: ChangeItem[];
}

const RELEASES: ReleaseEntry[] = [
  {
    version: "v0.4.1",
    titleTr: "Android VPN Ağ Çekirdeği Onarımı, DoH DNS ve Otomatik TLS Muafiyeti",
    titleEn: "Android VPN Core Fix, DoH DNS & Automatic TLS Passthrough",
    date: "8 Aralık 2026",
    isLatest: true,
    highlightTr: "Android APK'da büyük paket düşürmesi (MTU=1500), sahte IPv6 kara deliği, DNS/ECH/QUIC tıkanması ve katı TLS sunucularındaki bağlantı kopmaları giderildi; Test Merkezi'ne Son Hata Alan Siteler kartı eklendi.",
    highlightEn: "Fixed large-packet drops (MTU=1500), bogus IPv6 blackholes, DNS/ECH/QUIC stalls, and strict TLS disconnects on Android APK; added the Recent Failed Sites card in Test Center.",
    changes: [
      {
        type: "fix",
        textTr: "TUN ve hevtunnel MTU Eşitlemesi: hevtunnel.yaml içinde geçersiz socks5.mtu kaldırıldı ve tunnel.mtu=1500 ile Android VpnService MTU değeri eşitlendi.",
        textEn: "TUN & hevtunnel MTU Alignment: Removed invalid socks5.mtu and set tunnel.mtu=1500 in hevtunnel.yaml to match Android VpnService.",
      },
      {
        type: "fix",
        textTr: "Gerçek IPv6 Algılaması: Fiziksel ağda küresel IPv6 çıkışı yoksa IPv4-only tünel açılır ve AAAA sorguları anında boş NOERROR yanıtıyla kapatılır.",
        textEn: "Physical IPv6 Gating: Opens an IPv4-only tunnel when no global IPv6 route exists and answers AAAA queries with empty NOERROR.",
      },
      {
        type: "perf",
        textTr: "DoH + Bellek İçi DNS Önbelleği ve HTTPS(65) Filtresi: 120 sn TTL DNS önbelleği, 1500 ms DoH/TCP-53 yarışı ve ECH/QUIC zorlaması yapan HTTPS/SVCB yanıtlarının filtrelenmesi sağlandı.",
        textEn: "DoH + In-Memory DNS Cache & HTTPS(65) Filter: Added a 120s TTL DNS cache, 1500ms raced DoH/TCP-53 resolution, and empty NOERROR filtering for HTTPS/SVCB queries.",
      },
      {
        type: "feature",
        textTr: "Canlı Blacklist, Resmi/Banka Muafiyeti, Otomatik Düz-Geçiş ve Hata Halkası: Parçalı Post-Quantum ClientHello birleştirmesi, el sıkışmada düşen sitelerin otomatik düz geçişe alınması ve Test Merkezi'nde Son Hata Alan Siteler listesi eklendi.",
        textEn: "Live Blacklist, Official/Banking Safelist, Auto-Passthrough & Failure Ring: Added fragmented Post-Quantum ClientHello coalescing, automatic passthrough on rejected TLS handshakes, and a Failed Sites panel in Test Center.",
      },
    ],
  },
  {
    version: "v0.4.0",
    titleTr: "Tüm Sitelere Uygula, Güvenli Güncelleme Doğrulaması ve DNS Sağlık Denetimi",
    titleEn: "Apply to All Sites, Verified Updates & DNS Health Check",
    date: "23 Ekim 2026",
    isLatest: false,
    highlightTr: "Hedef listesinde olmayan engelli siteler (özellikle yetişkin siteleri ve aynaları) artık sıfır hız kaybıyla açılır; güncellemeler imza ile doğrulanır; Ağ Paylaşımı ekranı kaldırıldı.",
    highlightEn: "Blocked sites missing from the target list (adult sites and mirrors in particular) now open with zero speed loss; updates are signature-verified; the Network Sharing screen was removed.",
    changes: [
      {
        type: "feature",
        textTr: "Tüm Sitelere Uygula: Varsayılan açık ayar, DPI atlatmayı hedef listesi yerine tüm HTTPS/HTTP bağlantılarının ilk paketine uygular. Aktarım hızı etkilenmez.",
        textEn: "Apply to All Sites: a default-on setting applies DPI bypass to the first packet of every HTTPS/HTTP connection instead of the target list. Throughput is unaffected.",
      },
      {
        type: "fix",
        textTr: "DNS Sağlık Denetimi: Motor çalışırken de sistem DNS'i sınanır; yetişkin site çözümlemesi de yoklanır ve zehirlenme varsa Panoda uyarı bandı çıkar.",
        textEn: "DNS Health Check: the system resolver is probed even while the engine runs, including an adult-site lookup, and the Dashboard warns on poisoning.",
      },
      {
        type: "security",
        textTr: "Güncelleme Doğrulaması: Doğrudan indirilen paketler minisign imzasıyla doğrulanır, yalnızca GitHub sürüm adreslerinden kabul edilir; indirme için toplam süre sınırı kaldırıldı.",
        textEn: "Update Verification: directly downloaded packages are minisign-verified and accepted only from GitHub release URLs; the total download time limit was removed.",
      },
      {
        type: "fix",
        textTr: "Sürüm Yayın Hattı: Etiket ile uygulama sürümü uyuşmazlığı yayını durdurur; latest.json yayın sonrası adres bazında doğrulanır.",
        textEn: "Release Pipeline: a tag/app version mismatch now stops the release, and latest.json URLs are verified after publishing.",
      },
      {
        type: "fix",
        textTr: "Ağ & Cihaz Paylaşımı ekranı kaldırıldı.",
        textEn: "The Network & Device Sharing screen was removed.",
      },
    ],
  },
  {
    version: "v0.3.9",
    titleTr: "Çoklu Platform OTA GüncellemeTahkimi, Zorunlu Yayın Kalkanı ve Otomatik İmzalama",
    titleEn: "Multi-Platform OTA Update Hardening, Mandatory Broadcast Shield & Automated Signing",
    date: "15 Ekim 2026",
    highlightTr: "Güncelleme bildirim bandındaki sürüm etiketi hatası ('vavailable') giderildi; Filo Yönetim Paneli'nden gönderilen zorunlu (mandatory) güncellemeler için kapatılamaz kilitli kurulum akışı eklendi; Windows, macOS ve Android paket seçicileri platforma duyarlı hale getirildi ve NSIS kurulum kancaları WinDivert sürücü kilidine karşı tahkim edildi.",
    highlightEn: "Fixed the update banner version tag regression ('vavailable'); enforced un-dismissible installation flow for mandatory fleet OTA broadcasts; made Windows, macOS, and Android package selectors strictly platform-aware; and hardened NSIS installer hooks against WinDivert kernel driver locks.",
    changes: [
      {
        type: "fix",
        textTr: "Güncelleme Bandı Sürüm Etiketi: UpdateModal ve UpdateBanner arasındaki sürüm aktarımı düzeltilerek 'vavailable' yerine gerçek SemVer numarasının (v0.3.9) gösterilmesi sağlandı.",
        textEn: "Update Banner Version Tag: Fixed callback state synchronization between UpdateModal and UpdateBanner so the exact SemVer string (v0.3.9) is rendered instead of 'vavailable'.",
      },
      {
        type: "feature",
        textTr: "Zorunlu (Mandatory) OTA Yayın Kalkanı: Yönetim panelinden 'Zorunlu Güncelleme' bayrağıyla gönderilen yayınlar kapatılamaz modal olarak açılır ve GitHub API hız limitine takılsa dahi doğrudan yedek indirme bağlantısıyla kurulur.",
        textEn: "Mandatory OTA Broadcast Shield: Broadcasts flagged as mandatory by the Fleet Dashboard now enforce an un-dismissible modal and seamlessly fall back to the direct broadcast payload if GitHub API is rate-limited.",
      },
      {
        type: "perf",
        textTr: "Asenkron İndirme ve Platform İzolasyonu: Büyük kurulum paketlerinin indirilmesi Tokio spawn_blocking iş parçacığına taşındı; macOS (.pkg), Android (.apk) ve Windows (.exe/.zip) indirme bağlantıları işletim sistemine göre tam izole edildi.",
        textEn: "Async Download & Platform Isolation: Offloaded binary streaming to Tokio spawn_blocking threads and strictly isolated macOS (.pkg), Android (.apk), and Windows (.exe/.zip) asset URLs per client OS.",
      },
      {
        type: "security",
        textTr: "NSIS WinDivert Sürücü Tahkimi ve Minisign İmzalama: Kurulum öncesinde anticore-desktop.exe ve WinDivert çekirdek sürücüsü otomatik durdurularak dosya kilidi hataları önlendi; paketleme betiğine otomatik .sig ve latest.json üretimi eklendi.",
        textEn: "NSIS WinDivert Driver Hardening & Minisign Signing: Added pre-install hooks to terminate anticore-desktop.exe and stop WinDivert kernel services before file extraction, and automated .sig and latest.json generation in packaging scripts.",
      },
    ],
  },
  {
    version: "v0.3.8",
    titleTr: "Discord Voice Sensör Onarımı, Çoklu Platform Telemetri Kalkanı ve Dinamik Android Desteği",
    titleEn: "Discord Voice Probe Fix, Multi-Platform Telemetry Shield & Dynamic Android Support",
    date: "8 Ekim 2026",
    isLatest: false,
    highlightTr: "Discord ses sunucularındaki sahte DNS zehirlenmesi alarmı giderildi; Android ve macOS cihazlar için dinamik platform ve donanım tespiti sağlandı; oyun ve kullanıcı uygulamalarının telemetri görünürlüğü tahkim edildi.",
    highlightEn: "Resolved false-positive DNS poisoning alerts on Discord voice probes; added dynamic platform and device model resolution for Android and macOS; reinforced telemetry visibility for gaming and communication apps.",
    changes: [
      {
        type: "fix",
        textTr: "Discord Voice Uç Noktası: Fiktif NXDOMAIN dönen rotterdam.discord.gg adresi gateway.discord.gg ile güncellendi; sahte DNS manipülasyonu alarmları sıfırlandı.",
        textEn: "Discord Voice Probe: Replaced dead rotterdam.discord.gg probe endpoint with gateway.discord.gg, completely eliminating false-positive DNS manipulation warnings.",
      },
      {
        type: "feature",
        textTr: "Dinamik Çoklu Platform Tespiti: İşletim sistemi platformu (Windows, macOS, Android, Linux) ve CPU mimarisi (x64, arm64) istemci tarafından dinamik ve kesin tespit edilerek telemetriye bağlandı.",
        textEn: "Dynamic Multi-Platform Detection: Client dynamically resolves active OS platform and CPU architecture for accurate fleet telemetry.",
      },
      {
        type: "feature",
        textTr: "Android Cihaz Modeli Desteği: Android istemcilerde ro.product.model ve ro.serialno desteği entegre edilerek cihazların gerçek model adıyla filo yönetiminde görünmesi sağlandı.",
        textEn: "Android Device Model Integration: Support for ro.product.model and ro.serialno enables devices to be identified with exact hardware models in the fleet dashboard.",
      },
      {
        type: "perf",
        textTr: "Kullanıcı Uygulamaları Telemetrisi: Discord, Steam, Roblox, Spotify ve Telegram trafiği yerel tamponda beyaz listeye alınarak ağ radarına kayıpsız aktarımı güvenceye alındı.",
        textEn: "User App Telemetry: Whitelisted Discord, Steam, Roblox, Spotify, and Telegram traffic in the local buffer for lossless network radar transmission.",
      },
    ],
  },
  {
    version: "v0.3.7",
    titleTr: "Sıfır Gecikmeli Başlangıç (0ms Startup), Modüler Paket Optimizasyonu ve Android APK Hazırlığı",
    titleEn: "Zero-Latency Startup (0ms), Modular Bundle Optimization & Android APK Foundations",
    date: "26 Eylül 2026",
    isLatest: false,
    highlightTr: "Uygulama açılışında ISP DNS engelleri nedeniyle yaşanan 3-5 saniyelik çalıştırma gecikmesi giderildi; arayüz kontrolleri ve profil seçimi anında hazır hale getirildi. Vite derlemesi modüler chunk mimarisine bölünerek bellek ve çalıştırma performansı artırıldı, Android APK çapraz derleme hazırlıkları tamamlandı.",
    highlightEn: "Completely eliminated the 3-5 second startup toggle freeze caused by ISP DNS resolution timeouts; controls are now interactive instantly (0ms). Chunk splitting optimized frontend bundles and initial load times, alongside core architecture preparations for Android APK.",
    changes: [
      {
        type: "perf",
        textTr: "Sıfır Gecikmeli Açılış (Zero-Delay Startup): DNS sağlık testi arka plana asenkron olarak ayrıştırıldı; başlat butonu ve profil seçici açılışta 3-5 saniye bekleme zorunluluğu olmadan anında aktif hale getirildi.",
        textEn: "Zero-Delay Startup: Decoupled asynchronous DNS health checks from core profile initialization, enabling instant interactive toggle without the 3-5 second DNS timeout block.",
      },
      {
        type: "perf",
        textTr: "Modüler Kod Bölümleme (Manual Chunk Splitting): React çekirdeği, Lucide ikonları ve Tauri IPC katmanları ayrı parçalara bölünerek sayfa yükleme ve bellek tüketimi optimize edildi.",
        textEn: "Modular Code Splitting: Segmented vendor, icon, and Tauri IPC dependencies into isolated chunks, resolving bundle size warnings and enhancing runtime memory efficiency.",
      },
      {
        type: "fix",
        textTr: "Rust Motoru ve Masaüstü Kod Temizliği: Clippy ve derleyici uyarıları giderildi, WinDivert meta veri atamaları ve yapılandırma fonksiyonları modern deyimlere geçirildi.",
        textEn: "Rust Engine & Desktop Code Hygiene: Addressed compiler and Clippy lints across core and transport crates, modernizing struct initialization and build configurations.",
      },
      {
        type: "feature",
        textTr: "Android APK Mimari Hazırlığı: Mobil platformlarda DPI bypass için yerel proxy ve VpnService tabanlı çekirdek entegrasyonu yol haritasına alındı ve altyapı hazırlandı.",
        textEn: "Android APK Architectural Foundation: Prepared core proxy interception and VpnService abstraction layers for cross-platform Android mobile deployment.",
      },
    ],
  },
  {
    version: "v0.3.6",
    titleTr: "Entegre Destek Merkezi, 5 Dilli Yerelleştirme, LAN Proxy Güvenli DNS ve Performans Optimizasyonu",
    titleEn: "Integrated Support Center, 5-Language Localization, LAN Proxy Secure DNS & Performance Optimization",
    date: "15 Eylül 2026",
    isLatest: false,
    highlightTr: "Kullanıcıların arıza, öneri veya erişim sorunlarını doğrudan iletebilecekleri entegre Destek merkezi, Türkçe ve İngilizce'ye ek olarak Rusça, Almanca ve Fransızca tam dil desteği, Ağ Paylaşımında mobil cihazlar için güvenli DNS fallback entegrasyonu, ham günlük görünümü yerine odaklanmış daha hızlı ve sade arayüz yapısı.",
    highlightEn: "Integrated Support & Feedback center for reporting issues and suggestions, expanded multi-language support adding Russian, German, and French, public secure DNS fallback for LAN proxy connected devices, and streamlined, high-performance UI architecture.",
    changes: [
      {
        type: "feature",
        textTr: "Entegre Destek & Geri Bildirim Merkezi: Kurulum ile Ayarlar arasına eklenen minimalist form ile Hata, Erişim Engeli, Öneri ve Diğer kategorilerinde doğrudan teknik ekibe bildirim gönderme imkanı.",
        textEn: "Integrated Support & Feedback Center: Added a dedicated, minimalist support section positioned between Setup and Settings allowing users to submit bug reports, connectivity blockers, and suggestions directly.",
      },
      {
        type: "feature",
        textTr: "5 Dilli Küresel Yerelleştirme: Türkçe ve İngilizce desteğine ek olarak Rusça, Almanca ve Fransızca tam sözlükleriyle entegre edildi; başlık çubuğu ve ayarlar paneline dil seçici eklendi.",
        textEn: "5-Language Localization: Expanded language options beyond Turkish and English to include complete Russian, German, and French translations with quick selectors in the titlebar and settings.",
      },
      {
        type: "feature",
        textTr: "Ağ Paylaşımı (LAN Proxy) Güvenli DNS Desteği: Mobil cihaz ve konsolların yerel proxy kullanımında ISP DNS kısıtlamalarına takılmaması için genel güvenli DNS fallback çözümleyicisi ve anlık bağlantı tanı testi eklendi.",
        textEn: "LAN Proxy Secure DNS Fallback: Integrated public secure DNS fallback resolving ISP DNS redirection for connected mobile and console devices, alongside live local socket diagnostics.",
      },
      {
        type: "fix",
        textTr: "Güncelleme Döngüsü & Sürüm Senkronizasyonu: Önbellekteki sürüm uyuşmazlıklarından kaynaklanan bildirim döngüleri giderildi; SemVer sürüm denetimi katı kurallarla güçlendirildi.",
        textEn: "Update Loop & Version Synchronization: Hardened SemVer version checks and eliminated false-positive update notification loops caused by asynchronous version queries.",
      },
      {
        type: "perf",
        textTr: "Performans ve Arayüz Sadeleştirmesi: Ham geliştirici günlükleri yerine doğrudan operasyonel kontrole odaklanıldı, ana ekran bağlantı kısayolları 2 sütunlu şık ızgara mimarisine geçirildi.",
        textEn: "Performance & UI Streamlining: Shifted focus from developer log tables to streamlined operational controls, upgrading connection shortcuts to a responsive 2-column grid.",
      },
    ],
  },
  {
    version: "v0.3.5",
    titleTr: "Medya ve Video Oynatıcı CDN Genişletmesi (69+ Hedef), Ağ Paylaşımı (LAN Proxy) ve macOS Ayrık Root Mimarisi",
    titleEn: "Media & Video Player CDN Expansion (69+ Targets), LAN Proxy Overhaul & macOS Unprivileged GUI Separation",
    date: "14 Eylül 2026",
    isLatest: false,
    highlightTr: "Kısıtlı video ve medya akış servislerinde oynatıcıların siyah ekranda kalma sorununun 69 yeni medya CDN'i, akıllı auto-heal ve QUIC optimizasyonuyla çözülmesi, mobil ve harici cihazlar için tam donanımlı LAN Proxy paylaşımı, macOS üzerinde bağımsız çalışan motor mimarisi.",
    highlightEn: "Permanent fix for video player black screen issues across streaming platforms via 69 new media CDNs, auto-healing and QUIC optimization, feature-complete LAN Proxy sharing with captive portal support, and unprivileged GUI architecture on macOS.",
    changes: [
      {
        type: "feature",
        textTr: "69+ Yeni Medya & Oynatıcı CDN Alan Adı: Kısıtlı video ve medya akış servislerinin video dağıtım, HLS manifest ve oynatıcı script CDN alan adları çekirdek hedef listesine eklendi.",
        textEn: "69+ New Media & Player CDN Domains: Streaming, HLS manifest, and player script CDNs for media and streaming platforms were integrated directly into the core target list.",
      },
      {
        type: "fix",
        textTr: "QUIC (UDP 443) ve Pasif Savunma Varsayılanları: Video CDN'lerine bağlanan tarayıcıların UDP zaman aşımına takılmasını önlemek için QUIC engelleme ve sahte ISP TCP RST paketlerini düşüren pasif savunma varsayılan olarak zorunlu kılındı.",
        textEn: "Enforced QUIC (UDP 443) Blocking & Passive Defense: Eliminated browser UDP hanging on video CDNs by dropping UDP 443 and discarding ISP-injected fake TCP RST packets by default.",
      },
      {
        type: "feature",
        textTr: "Akıllı Otomatik Onarma (Auto-Heal): Mevcut kurulumlardaki kullanıcıya özel alan adları korunarak eksik çekirdek ve medya CDN alan adları yerel listeye otomatik eklendi; Siteler sekmesine tek tıkla senkronizasyon ve 'Medya CDN' filtre seçeneği eklendi.",
        textEn: "Smart Blacklist Auto-Healing: Automatically detects and appends missing core CDN targets to existing local blacklist.txt without overwriting user custom domains; added one-click sync and 'Media CDN' filter option.",
      },
      {
        type: "feature",
        textTr: "Ağ Paylaşımı (LAN Proxy) Kapsamlı Onarımı: Mobil cihazların Wi-Fi proxy'sine bağlandığında 'İnternet Yok' uyarısı almasını önleyen düz HTTP captive portal desteği, GET / ve /status anlık bağlantı doğrulama sayfası, Windows Güvenlik Duvarı kural otomasyonu ve fiziksel MAC/üretici tespiti eklendi.",
        textEn: "LAN Proxy Overhaul: Added plain HTTP captive portal support preventing 'No Internet' flags on mobile devices, live GET /status verification page, automated Windows Defender firewall rules, and connected device physical MAC/OUI vendor resolution.",
      },
      {
        type: "fix",
        textTr: "macOS Yetkisiz GUI ↔ Root CLI Motoru Ayrımı: macOS Aqua/WebKit kısıtlarından kaynaklanan pencere kapanması ve AppleScript TCC (-1743) hataları giderildi; arayüz unprivileged olarak sabitlenip motor arka planda sudoers NOPASSWD ile bağımsız alt süreç olarak bağlandı.",
        textEn: "macOS Unprivileged GUI ↔ Root Engine Separation: Resolved WindowServer process termination and AppleScript TCC (-1743) errors by decoupling the unprivileged GUI from the background root CLI engine.",
      },
      {
        type: "perf",
        textTr: "Dashboard Konsol Sadeleştirmesi: Kontrol konsolu başlığındaki kalabalık üst etiket ve rozetler kaldırılarak daha odaklı ve minimalist bir tasarım sağlandı.",
        textEn: "Dashboard Header Cleanup: Removed redundant eyebrow labels and badges from the main console header for a cleaner, high-focus interface.",
      },
    ],
  },
  {
    version: "v0.3.4",
    titleTr: "macOS Kalıcı Root İzni (sudoers), LaunchAgent Başlangıcı ve Derleme Tabanlı Güncelleme",
    titleEn: "macOS Persistent Root Privileges (sudoers), LaunchAgent Autostart & Build-Aware Updates",
    date: "13 Eylül 2026",
    highlightTr: "macOS ortamında tekrarlayan şifre diyaloglarının sudoers NOPASSWD ile çözülmesi, yerel LaunchAgent başlangıç motoru, derleme zaman damgalı otomatik revizyon tespiti ve tek tıkla doğrudan PKG güncelleme yükleyicisi.",
    highlightEn: "Elimination of repetitive macOS admin prompts via sudoers NOPASSWD, native LaunchAgent autostart, build-timestamp-aware revision update detection, and one-click direct PKG updater.",
    changes: [
      {
        type: "feature",
        textTr: "macOS Kalıcı ve Sessiz Root Yükseltmesi: /etc/sudoers.d/anticore kuralı ve main.rs açılış kancasıyla, yönetici şifresi kurulumda veya ilk yetkilendirmede yalnızca 1 kez istenir. Sonraki tüm açılışlarda sıfır şifre diyaloğuyla arka planda root haklarında başlar.",
        textEn: "macOS Persistent & Silent Root Elevation: Configured /etc/sudoers.d/anticore NOPASSWD rule. Prompts for admin password only once during setup; subsequent launches re-exec silently as root without any OS dialogs.",
      },
      {
        type: "feature",
        textTr: "Derleme Zamanı (Build-Aware) Tabanlı Güncelleme Tespiti: İkili dosyaya derleme zaman damgası (ANTICORE_BUILD_TIME) gömüldü. Sürüm numarası aynı kalsa bile uzak depodaki yeni yapılar revizyon olarak algılanır ve kullanıcılara bildirim iletilir.",
        textEn: "Build-Timestamp-Aware Update Detection: Embedded compilation timestamp (ANTICORE_BUILD_TIME). Even without SemVer bumps, newer CI/CD revisions are detected and presented to users.",
      },
      {
        type: "feature",
        textTr: "macOS Doğrudan PKG/DMG Güncelleme Kurulumu: İndirilen güncelleme paketleri macOS üzerinde installer komutuyla doğrudan kurularak uygulama kesintisiz yeniden başlatılır.",
        textEn: "macOS Direct PKG/DMG Update Installer: Downloaded update packages are installed directly via macOS installer utility and automatically relaunched.",
      },
      {
        type: "feature",
        textTr: "macOS Yerel LaunchAgent Başlangıcı: ~/Library/LaunchAgents entegrasyonuyla sistem başlangıcında arka planda sessizce başlatma seçeneği getirildi.",
        textEn: "macOS Native LaunchAgent Autostart: Added native ~/Library/LaunchAgents integration to autostart Anticore in the background on user login.",
      },
      {
        type: "feature",
        textTr: "macOS HIG Standartları & Platform Paritesi: Sol üst Traffic Lights pencere kontrolleri, donanım pencere şasisi, WebKit antialiasing optimizasyonu ve macOS Ağ Onarımı (dscacheutil / pfctl) terminolojisi tamamlandı.",
        textEn: "macOS HIG Standards & Platform Parity: Top-left traffic lights window controls, rounded hardware chassis, WebKit antialiasing, and macOS network repair (dscacheutil / pfctl) parity.",
      },
    ],
  },
  {
    version: "v0.3.3",
    titleTr: "Kesintisiz Yerel Bildirim Motoru, Arayüz Bildirim Bandı & Anlık Simülasyon Testi",
    titleEn: "Seamless Native Notification Engine, In-App Update Banner & Instant Test Simulation",
    date: "12 Eylül 2026",
    isLatest: false,
    highlightTr: "Tauri v2 yerel bildirim motoru entegrasyonu, başlık altında sabit UpdateBanner bildirim bandı, PowerShell bağımlılığının kaldırılması ve Ayarlar ekranında anlık bildirim testi.",
    highlightEn: "Tauri v2 native notification plugin integration, sticky in-app UpdateBanner, elimination of fragile PowerShell toast scripts, and live notification testing in Settings.",
    changes: [
      {
        type: "feature",
        textTr: "Tauri v2 Yerel Bildirim Eklentisi (tauri-plugin-notification): Windows 10/11 WinRT ve macOS NotificationCenter doğrudan yerel C/Rust API'leri üzerinden bağlandı. PowerShell alt süreç çağırma kaldırıldı; bildirimler hiçbir güvenlik engeline takılmadan sistem bildirim alanına doğrudan iletilir.",
        textEn: "Tauri v2 Native Notification Plugin: Windows 10/11 WinRT and macOS UNUserNotificationCenter connected directly through native Rust APIs. Fragile PowerShell subprocess invocation eliminated, ensuring 100% reliable system notification delivery.",
      },
      {
        type: "feature",
        textTr: "Sabit Arayüz Bildirim Bandı (UpdateBanner): Yeni sürüm algılandığında veya açılışta başlık çubuğunun hemen altında dikkat çekici, kesintisiz bir bildirim bandı belirir. Kullanıcı akışını bölmeden tek tıkla güncelleme detaylarına ve doğrudan kurulum adımlarına erişim sağlar.",
        textEn: "Sticky In-App Update Banner (UpdateBanner): When a new release is detected or at startup, an elegant banner appears directly below the titlebar. Allows one-click access to release details and direct installation without interrupting the workflow.",
      },
      {
        type: "feature",
        textTr: "Canlı Bildirim Simülasyon Testi: Ayarlar ekranına 'Bildirim Sistemini Test Et' butonu eklendi. Kullanıcı ve geliştiriciler, hem yerel işletim sistemi bildirim kartını hem de arayüz üst bandını tek tıkla test edebilir.",
        textEn: "Live Notification Simulation: Added a 'Test Notification System' button in Settings. Allows developers and users to verify both native OS notification cards and in-app banners instantly.",
      },
      {
        type: "fix",
        textTr: "Windows AUMID Sessiz Engelleme Çözümü: Windows Eylem Merkezi'nde PowerShell AppID'sinin onaylı olmamasından kaynaklanan sessiz bildirim düşme (silent drop) sorunu kalıcı olarak giderildi.",
        textEn: "Resolved Windows AUMID Silent Drop: Fixed issue where Windows Notification Service silently dropped toast notifications due to unregistered PowerShell AppIDs.",
      },
    ],
  },
  {
    version: "v0.3.2",
    titleTr: "Tek Dosya (Single-File) Portable, Kesintisiz Güncelleme Fallback & SemVer 2.0 Uyumluluğu",
    titleEn: "Single-File Portable Architecture, Seamless CDN Fallback & SemVer 2.0 Parity",
    date: "12 Eylül 2026",
    isLatest: false,
    highlightTr: "Tüm eski sürümlerle uyumlu SemVer 2.0 güncelleme döngüsü, sınırsız CDN fallback kanalı, bağımsız tek EXE taşınabilir sürüm ve tam iki dilli başlık çubuğu.",
    highlightEn: "SemVer 2.0 upgrade loop compatible with all legacy versions, unlimited CDN fallback channel, self-contained single EXE portable and bilingual titlebar.",
    changes: [
      {
        type: "feature",
        textTr: "Gömülü Sürücü & Bağımsız Tek Dosya (In-Binary Embedding): WinDivert çekirdek sürücüsü (WinDivert.dll, WinDivert64.sys) ve WebView2 kütüphanesi doğrudan Anticore.exe ikili dosyasının içine statik olarak derlendi. Uygulama harici hiçbir DLL/SYS dosyasına ihtiyaç duymadan tek bir EXE olarak her yerde bağımsız çalışır.",
        textEn: "In-Binary Driver Embedding & Single-File Portable: WinDivert kernel drivers (WinDivert.dll, WinDivert64.sys) and WebView2Loader are now statically embedded directly into Anticore.exe. The application runs anywhere as a single self-contained executable with zero loose files.",
      },
      {
        type: "feature",
        textTr: "Kesintisiz Güncelleme Yedekleme Kanalı (CDN latest.json Fallback): GitHub API hız sınırı (rate limit) aşıldığında veya API engellendiğinde, güncelleme motoru otomatik olarak doğrudan GitHub CDN üzerindeki latest.json dosyasına geçerek güncelleme bildirimlerinin kesilmesini kalıcı olarak engeller.",
        textEn: "Zero-Rate-Limit CDN Fallback: When GitHub REST API rate limit is exceeded or unreachable, the updater transparently falls back to direct GitHub CDN latest.json endpoint, ensuring 100% notification reliability.",
      },
      {
        type: "feature",
        textTr: "Kendi Kendini Onarma & Çıkartma (Self-Extracting Auto-Heal): Uygulama boş bir dizinde tek başına çalıştırıldığında gerekli sürücüleri milisaniyeler içinde disk üzerine sessizce çıkartır ve Windows çekirdek imza gereksinimlerini eksiksiz karşılar.",
        textEn: "Self-Extracting Auto-Heal: When launched alone in any directory, Anticore automatically provisions runtime drivers to disk within milliseconds, satisfying Windows kernel code integrity requirements.",
      },
      {
        type: "fix",
        textTr: "Evrensel SemVer 2.0 Sürüm Standartlaşması: Eski sürümlerin (v0.3.0 / v0.3.1) 4 parçalı revizyonları parse edememesi sorunu giderildi; 3 parçalı SemVer (0.3.2) ile tüm eski istemcilerin güncellemeleri anında algılaması sağlandı.",
        textEn: "Universal SemVer 2.0 Standardization: Resolved issue where legacy clients (v0.3.0 / v0.3.1) failed to parse 4-part versions; 3-part SemVer (0.3.2) restores seamless update discovery across all clients.",
      },
      {
        type: "fix",
        textTr: "Başlık Çubuğu Dil Standardizasyonu: Üst başlık çubuğunda Türkçe arayüzde görünen İngilizce durum rozeti giderildi; bekleme modu ETKİN DEĞİL · BEKLEMEDE / INACTIVE · STANDBY olarak dinamik bağlandı, pencere kontrolleri ve araç ipuçları iki dilli yapıldı.",
        textEn: "Titlebar Language Standardization: Fixed hardcoded English status badge in Turkish mode; standby status now displays INACTIVE · STANDBY / ETKİN DEĞİL · BEKLEMEDE dynamically with fully localized window controls.",
      },
      {
        type: "fix",
        textTr: "Sürücü Hata Ayrıştırması & Sahte Yönetici Uyarısı Çözümü: WinDivertOpen hata kodları ayrıştırıldı; yönetici yetkisi varken oluşan dosya eksikliklerinin sahte 'yönetici oturumu gerektirir' uyarısı üretmesi engellendi.",
        textEn: "Driver Error Classification & False Admin Prompt Resolution: WinDivertOpen error codes properly classified; file absences under active admin sessions no longer trigger misleading elevation prompts.",
      },
    ],
  },
  {
    version: "v0.3.1.1",
    titleTr: "Kalıntısız Sistem Temizliği (Purge), 10 Donanım Teması & Akıllı Bildirimler",
    titleEn: "Zero-Trace System Purge, 10 Hardware Themes & Intelligent Notifications",
    date: "11 Eylül 2026",
    isLatest: false,
    highlightTr: "Tek tıkla sıfır-iz sistem kaldırma, donanım temaları, çift platform kurulum sihirbazı ve kesintisiz güncelleme bildirimleri.",
    highlightEn: "1-click zero-trace system purge, hardware themes, cross-platform setup wizard, and seamless update notifications.",
    changes: [
      {
        type: "feature",
        textTr: "Sistemden Tamamen Kaldır (Zero-Trace Purge): Ayarlar ekranına tek tıkla Anticore ile ilişkili tüm servisleri, WinDivert çekirdek sürücüsünü, DNS/DoH kayıtlarını, başlangıç görevlerini, kısayolları ve uygulama verilerini arkada hiçbir iz bırakmadan temizleyen kaldırma motoru eklendi.",
        textEn: "Complete System Purge (Zero-Trace): One-click uninstallation engine in Settings that completely removes all services, WinDivert kernel drivers, DNS/DoH entries, startup tasks, shortcuts, and application data without leaving traces.",
      },
      {
        type: "feature",
        textTr: "10 Morfolojik Donanım Teması & Marka Renkleri: #020617 koyu zemin, #ff642b canlı köz birincil ve #00edff siber camgöbeği ikincil renkleriyle donatılan 10 bağımsız donanım karakteri entegre edildi.",
        textEn: "10 Morphological Hardware Themes & Brand Palette: 10 distinct hardware themes tuned with #020617 void background, #ff642b live ember primary, and #00edff cyan secondary accents.",
      },
      {
        type: "feature",
        textTr: "Çift Platform Kurulum & Bağımsız Çalıştırma: Hem Windows hem macOS için sistem servisi kurulumu veya tek seferlik taşınabilir (portable) çalıştırma seçenekleri netleştirildi.",
        textEn: "Cross-Platform Setup & Portable Execution: Streamlined persistent system service installation and single-run portable execution for both Windows and macOS.",
      },
      {
        type: "fix",
        textTr: "Gelişmiş Güncelleme Algılama & Bildirimleri: Çok parçalı sürüm numaraları ve OTA bildirimleri optimize edildi; açılışta ve arka planda yeni sürümler gecikmesiz bildirilir.",
        textEn: "Enhanced Update Detection & Notifications: Multi-part versioning and OTA notifications refined to ensure instant alerts both on startup and in the background.",
      },
      {
        type: "security",
        textTr: "Hukuki Dil & Dağıtım Standartlaştırması: Tüm kullanıcı dokümanları ve dağıtım paketleri ISS kaynaklı DPI kısıtlamalarına odaklı nötr ve teknik terminolojiyle güncellendi.",
        textEn: "Legal Terminology & Distribution Neutralization: All documentation and distribution packages standardized with neutral ISP DPI terminology.",
      },
    ],
  },
  {
    version: "v0.3.1",
    titleTr: "Çift Platform (Windows & macOS), 10 Donanım Teması & Canlı Telemetri",
    titleEn: "Cross-Platform (Windows & macOS), 10 Hardware Themes & Live Telemetry",
    date: "11 Eylül 2026",
    isLatest: false,
    highlightTr: "macOS/Windows tam uyumluluğu, 10 morfolojik tema, taktik sistem tepsisi ve sıfır-çakışmalı akıllı güncelleyici.",
    highlightEn: "macOS/Windows full parity, 10 morphological themes, tactical system tray and zero-conflict smart updater.",
    changes: [
      {
        type: "feature",
        textTr: "10 Morfolojik Donanım Teması: Yalnızca renk değil; kart sınırları, köşe kavisleri, gölge derinlikleri ve reaktif atmosfer parçacıklarıyla 10 bağımsız donanım karakteri (Obsidian Core, Cyberpunk Volt, Luxury Gold, Crimson Protocol, Cobalt Matrix, Amber CRT, Amethyst Void, Abyss Aqua, Solar Flare, Titanium Clean).",
        textEn: "10 Morphological Hardware Themes: Not just color shifts; distinct card radii, border depths, shadow layers, and reactive atmospheric particles defining 10 unique hardware characters.",
      },
      {
        type: "feature",
        textTr: "Gelişmiş Pencere ve Sistem Tepsisi Yönetimi: Sistem tepsisi simgesini gizleme/gösterme, pencereyi her zaman en üstte sabitleme ve kapatıldığında arka planda tepsiye küçültme kontrolleri Ayarlar ekranına eklendi.",
        textEn: "Advanced Window & Tray Controls: System tray icon visibility toggle, Always-on-Top window pinning, and Minimize-to-Tray on close added to Settings.",
      },
      {
        type: "feature",
        textTr: "5 Seçenekli Taktik Sistem Tepsisi Menüsü: Sağ tık menüsü Aç, Başlat, Durdur, Güncellemeleri Kontrol Et ve Kapat olmak üzere tam 5 fonksiyonla donatıldı; Menü Çubuğu Hızlı Paneline anlık güncelleme butonu entegre edildi.",
        textEn: "5-Item Tactical System Tray Menu: System tray menu standardized with Open, Start, Stop, Check for Updates, and Quit; added quick-update button to Tray Quick Panel.",
      },
      {
        type: "feature",
        textTr: "Sıfır-Çakışmalı Akıllı Güncelleyici: Güncelleme sırasında eski süreçlerin ve sürücülerin dosya kilidi oluşturmasını engelleyen yükleyici süreç sonlandırma kancası ve hazırlık motoru eklendi.",
        textEn: "Zero-Conflict Smart Updater: Automated process teardown hooks in installer ensuring seamless in-place updates without file locks or driver collisions.",
      },
      {
        type: "feature",
        textTr: "Çift Platform Yerel Sistem Bildirimleri: Yeni sürüm çıktığında Windows WinRT Toast ve macOS UserNotification üzerinden yerel sesli sistem uyarıları bağlandı.",
        textEn: "Cross-Platform Native Notifications: Audible desktop toast notifications via Windows WinRT and macOS Notification Center when new updates are detected.",
      },
      {
        type: "feature",
        textTr: "macOS Yerel Motoru (UTUN & PFCTL): KEXT uzantısı gerektirmeden Userspace TUN ve Paket Filtresi (PF) ile tam hat hızında DPI atlatma desteği eklendi.",
        textEn: "macOS Native Engine (UTUN & PFCTL): Driverless Userspace TUN and Packet Filter anchor redirection for native DPI evasion without kernel extensions.",
      },
      {
        type: "feature",
        textTr: "Ayrıştırılmış Apple Silicon (ARM64) & Intel (x64) Paketleri: Modern M serisi Mac'ler ve Intel Mac'ler için optimize edilmiş bağımsız DMG ve App kurulum kalıpları sunuldu.",
        textEn: "Dedicated Apple Silicon & Intel Packages: Separate, optimized DMG installers and App bundles for both ARM64 (M1-M5) and Intel (x86_64) Mac platforms.",
      },
      {
        type: "feature",
        textTr: "macOS Menü Çubuğu Paneli & LaunchDaemon: Üst menü çubuğuna kenetlenen taktik Hızlı Panel ve arayüzsüz sistem başlangıcı için LaunchDaemon servisi.",
        textEn: "macOS Menu Bar Quick Panel & LaunchDaemon: Compact tactical flyout docked to the menu bar and system LaunchDaemon configuration for headless startup.",
      },
      {
        type: "feature",
        textTr: "Uygulama İçi Otomatik Güncelleme: GitHub Releases entegrasyonu ile yeni sürümler anında açılışta algılanır ve tek tıkla güncellenir.",
        textEn: "In-App Auto Updater: Direct GitHub Releases integration silently detects new updates on startup with 1-click update.",
      },
      {
        type: "feature",
        textTr: "3D İzometrik Ağ Trafiği Görselleştirmesi: Anlık PPS ve ağ akışı, derinlikli izometrik 3D sütunlar ve dinamik aydınlatma ile görselleştirildi.",
        textEn: "3D Isometric Traffic Visualizer: Real-time PPS and network activity rendered via isometric 3D canvas bars with dynamic lighting.",
      },
      {
        type: "feature",
        textTr: "Canlı Durum Orbu: Konsol reaktöründe aktifken yeşil dönen çift uydu, 140 3D parçacık küresi ve nabız atan aura, durduğunda kırmızı durağan ışıma eklendi.",
        textEn: "Live Status Orb: Console reactor now features 140 3D z-sorted particles, gyroscopic dual orbital rings, and pulsing aura when active.",
      },
      {
        type: "feature",
        textTr: "Ağ & Cihaz Paylaşımı (LAN Proxy & Hotspot Transit): Wi-Fi üzerindeki telefon ve tabletler için SOCKS5, HTTP ve Hotspot şeffaf koruması eklendi.",
        textEn: "LAN Device Sharing: SOCKS5, HTTP PAC proxy and Hotspot transparent NAT transit capture for phones and tablets.",
      },
      {
        type: "feature",
        textTr: "Windows Ağ Yığını & Winsock Sıfırlama: Ağ Onarımı paneline Winsock, TCP/IP yığını sıfırlama ve bağdaştırıcı yenileme araçları eklendi.",
        textEn: "Network Stack & Winsock Reset: Integrated netsh winsock reset, TCP/IP stack reset and adapter release/renew tools in Network Repair.",
      },
      {
        type: "feature",
        textTr: "Hedef Siteler Izgara Düzeni & Kategori Hapları: Siteler ekranı modern 2 sütunlu kart ızgarasına ve yuvarlak kategori butonlarına kavuşturuldu.",
        textEn: "Target Sites Grid Layout & Category Pills: Transformed sites screen into a responsive 2-column card grid with refined category filter pills.",
      },
      {
        type: "fix",
        textTr: "Post-Quantum Kyber & MSS Parçalı TLS Çözümlemesi: MSS sınırını aşan (1500+ bayt) büyük ClientHello paketlerinde SNI kayıpsız ayrıştırılır.",
        textEn: "Post-Quantum Kyber & Segmented TLS Parsing: Reliably extracts SNI across TCP MSS boundaries for massive Kyber and ECH handshakes.",
      },
      {
        type: "fix",
        textTr: "Sentetik TLS El Sıkışma Kalibrasyonu: Test Merkezi'nde modern tarayıcı uzantıları (TLS 1.2/1.3, gruplar, algoritmalar) eklenerek yanlış engelleme alarmları önlendi.",
        textEn: "Synthetic TLS Handshake Calibration: Enhanced Blockcheck with full modern browser TLS extensions to prevent CDN/DPI false positive blocks.",
      },
      {
        type: "fix",
        textTr: "Tray Quick Panel Gerçek Sayaçları: Sahte 'Ölçülmedi' yazıları kaldırıldı; gerçek Anlık Hız (PPS), İşlenen Paket ve Çalışma Süresi (Uptime) bağlandı.",
        textEn: "Tray Quick Panel Real Telemetry: Removed unmeasured placeholders; connected real live PPS, processed packets and uptime timer.",
      },
      {
        type: "fix",
        textTr: "Dinamik Kara Liste: Çekirdek çalışırken eklenen/silinen siteler Çekirdeği yeniden başlatmadan anında belleğe aktarılır.",
        textEn: "Dynamic Blacklist: Adding/removing sites updates active memory instantly without restarting the engine.",
      },
      {
        type: "fix",
        textTr: "Topluluk Kara Listesi 404 Onarımı: Çalışan güncel Zapret Türkiye hostlist kaynağına geçildi; offline yerleşik yedek liste ve hata bildirim alanı sağlandı.",
        textEn: "Community Blacklist 404 Fix: Switched to live Zapret Turkey hostlist with built-in offline fallback database and dedicated error alerts.",
      },
      {
        type: "security",
        textTr: "Otomatik Yönetici (UAC) Başlatma: Uygulama manifestine requireAdministrator gömüldü; izin bildirim döngüleri engellendi.",
        textEn: "Automatic Administrator Elevation: Embedded requireAdministrator manifest to avoid runtime permission loop prompts.",
      },
      {
        type: "security",
        textTr: "GoodbyeDPI & Splitwire Süreç Kilitlerinin Çözülmesi: Eski araçların kilitlediği dosyalar ve WinDivert servisleri tek tıkla sonlandırılabilir.",
        textEn: "Legacy Process Lock Resolution: Forcefully terminates locked GoodbyeDPI/Splitwire processes and drivers for clean uninstallation.",
      },
      {
        type: "perf",
        textTr: "Superonline & Discord DPI Evasion: Sandvine/Procera donanımına karşı TTL=4 ve 2 bayt sabit parçalama dizilimi optimize edildi.",
        textEn: "Superonline & Discord DPI Evasion: Calibrated TTL=4 and 2-byte TLS fragmentation against Sandvine/Procera DPI hardware.",
      },
      {
        type: "perf",
        textTr: "Disk Alanı & Derleme Önbelleği Temizliği: Eski Rust derleme önbellekleri temizlenerek ikili dosya bütünlüğü bozulmadan 34.3 GB alan geri kazanıldı.",
        textEn: "Disk Footprint & Build Cache Cleanup: Purged stale compilation caches reclaiming 34.3 GB disk space while preserving full binary integrity.",
      },
    ],
  },
  {
    version: "v0.3.0",
    titleTr: "Kamuya Açık Kaynak Lansmanı & 8 Donanım Teması",
    titleEn: "Public Open-Source Release & 8 Hardware Themes",
    date: "9 Eylül 2026",
    highlightTr: "GitHub kamu yayını, çoklu pencere Tray Quick Panel ve 8 bağımsız morfolojik tema dünyası.",
    highlightEn: "GitHub public launch, multi-window Tray Quick Panel and 8 distinct atmospheric hardware themes.",
    changes: [
      {
        type: "feature",
        textTr: "10 Morfolojik Donanım Teması: Obsidian Core, Cyberpunk 2077, Quiet Luxury, Crimson Hazard, Cobalt Matrix, Amber CRT, Amethyst Nebula, Abyss Aqua, Solar Flare ve Titanium Lab.",
        textEn: "10 Morphological Hardware Themes: Obsidian Core, Cyberpunk 2077, Quiet Luxury, Crimson Hazard, Cobalt Matrix, Amber CRT, Amethyst Nebula, Abyss Aqua, Solar Flare and Titanium Lab.",
      },
      {
        type: "feature",
        textTr: "Sistem Tepsisi (Tray) Sol Tık Hızlı Erişim: Görev çubuğunda yüzen hafif, milimetrik hizalanan 340x460px mini kokpit paneli.",
        textEn: "System Tray Left-Click Quick Panel: Floating frameless 340x460px mini cockpit panel with auto-dismiss.",
      },
      {
        type: "feature",
        textTr: "Windows DoH ve DNS Manipülasyon Koruması: Operatörlerin hatalı IP yönlendirmelerine ve DNS zehirlenmesine karşı otomatik DoH ve Cloudflare 1.1.1.1 onarımı.",
        textEn: "Windows DoH & DNS Manipulation Protection: Automatic encrypted DNS (DoH) and Cloudflare 1.1.1.1 restoration against ISP redirection.",
      },
      {
        type: "security",
        textTr: "TCP Soket Teardown: Çekirdek kapatıldığında açık kalan Keep-Alive TLS oturumlarını anında sonlandıran Win32 TCB sıfırlayıcı.",
        textEn: "TCP Socket Teardown: Kernel-level Win32 TCB terminator to cut persistent Keep-Alive connections upon engine stop.",
      },
      {
        type: "perf",
        textTr: "ECH & Kyber 2048 Bayt Desteği: Post-Quantum Kyber ve Encrypted Client Hello taşıyan dev paketler için arabellek genişletildi.",
        textEn: "ECH & Kyber 2048-byte Support: Buffer enlarged for massive Post-Quantum Kyber and Encrypted Client Hello TLS packets.",
      },
    ],
  },
  {
    version: "v0.2.0",
    titleTr: "Masaüstü Kullanıcı Arayüzü & ISP Optimizasyonu",
    titleEn: "Desktop User Interface & ISP Calibration",
    date: "1 Eylül 2026",
    highlightTr: "Tauri v2 tabanlı yerel GUI, Türkiye ISP profilleri ve Test Merkezi.",
    highlightEn: "Tauri v2 native GUI, Turkey ISP profile presets and Test Center.",
    changes: [
      {
        type: "feature",
        textTr: "Modern Masaüstü Kokpiti: React 18, Vite ve Tailwind CSS ile inşa edilmiş tepkisel arayüz.",
        textEn: "Modern Desktop Cockpit: Responsive control center built with React 18, Vite and Tailwind CSS.",
      },
      {
        type: "feature",
        textTr: "Türkiye ISP Profilleri: Türk Telekom, Turkcell Superonline, Vodafone, Kablonet ve TurkNet için özel kurallar.",
        textEn: "Turkey ISP Profiles: Tailored evasion strategies for Türk Telekom, Turkcell Superonline, Vodafone and Kablonet.",
      },
      {
        type: "feature",
        textTr: "Test Merkezi (Blockcheck): Canlı TCP/TLS el sıkışması göndererek hedeflerin erişilebilirliğini test eden sonda Çekirdeği.",
        textEn: "Test Center (Blockcheck): Synthetic TLS handshake probing engine for validating target reachability.",
      },
    ],
  },
  {
    version: "v0.1.0",
    titleTr: "Çekirdek Çekirdek & WinDivert FFI Prototipi",
    titleEn: "Core Engine & WinDivert FFI Prototype",
    date: "15 Ağustos 2026",
    highlightTr: "Rust tabanlı L3/L4/L7 paket yakalama ve cerrahi manipülasyon çekirdeği.",
    highlightEn: "Rust-based L3/L4/L7 packet capture and surgical DPI manipulation core.",
    changes: [
      {
        type: "feature",
        textTr: "WinDivert 2.x Sürücü Entegrasyonu: Windows ağ yığınında paket yakalama ve sıfır gecikmeli enjeksiyon.",
        textEn: "WinDivert 2.x Driver Integration: In-kernel packet interception and zero-latency injection.",
      },
      {
        type: "feature",
        textTr: "TLS SNI Parçalama ve Sahte Paket Üretimi: Fixed, SNI-Mid ve Fake TTL manipülasyon adımları.",
        textEn: "TLS SNI Fragmentation & Fake Packets: Fixed offset, SNI-Mid and Fake TTL packet manipulation steps.",
      },
    ],
  },
];

export default function ChangelogView() {
  const { lang } = useI18n();
  const [filterType, setFilterType] = useState<string>("all");
  const [searchQuery, setSearchQuery] = useState<string>("");

  const filteredReleases = useMemo(() => {
    return RELEASES.map((rel) => {
      const filteredChanges = rel.changes.filter((c) => {
        const matchesType = filterType === "all" || c.type === filterType;
        const text = lang === "tr" ? c.textTr : c.textEn;
        const matchesSearch =
          searchQuery.trim() === "" ||
          text.toLowerCase().includes(searchQuery.toLowerCase()) ||
          rel.version.toLowerCase().includes(searchQuery.toLowerCase());
        return matchesType && matchesSearch;
      });
      return { ...rel, changes: filteredChanges };
    }).filter((rel) => rel.changes.length > 0 || searchQuery.trim() === "");
  }, [filterType, searchQuery, lang]);

  const getTypeBadge = (type: ChangeItem["type"]) => {
    switch (type) {
      case "feature":
        return {
          label: lang === "tr" ? "YENİ" : "NEW",
          color: "bg-live/15 text-live border-live/30",
          icon: Sparkles,
        };
      case "fix":
        return {
          label: lang === "tr" ? "DÜZELTME" : "FIX",
          color: "bg-sky/15 text-sky border-sky/30",
          icon: Wrench,
        };
      case "security":
        return {
          label: lang === "tr" ? "GÜVENLİK" : "SECURITY",
          color: "bg-amber-500/15 text-amber-400 border-amber-500/30",
          icon: ShieldCheck,
        };
      case "perf":
        return {
          label: lang === "tr" ? "PERFORMANS" : "PERF",
          color: "bg-purple-500/15 text-purple-400 border-purple-500/30",
          icon: Zap,
        };
    }
  };

  return (
    <div className="mx-auto max-w-5xl space-y-6 pb-12">
      {/* ── Üst Başlık ── */}
      <header className="pb-4 border-b border-border-brutal flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <h2 className="text-xl font-extrabold tracking-tight text-paper-bright">
              {lang === "tr" ? "Yama Notları & Sürüm Günlüğü" : "Changelog & Release Notes"}
            </h2>
            <span className="badge badge-live font-mono text-[10px] uppercase font-bold">
              SemVer 2.0
            </span>
          </div>
          <p className="mt-1 text-xs text-paper-muted">
            {lang === "tr"
              ? "Anticore çekirdeği ve masaüstü arayüzündeki tüm yenilikler, onarımlar ve teknik detaylar."
              : "All features, hotfixes and architectural updates across the Anticore engine and GUI."}
          </p>
        </div>

        <button
          onClick={() => void api.openBrowserUrl("https://github.com/MonarchDevLab/Anticore/releases")}
          className="btn btn-secondary text-xs flex items-center gap-1.5 cursor-pointer shrink-0"
        >
          <ExternalLink size={13} />
          <span>GitHub Releases</span>
        </button>
      </header>

      {/* ── Filtreleme ve Arama Çubuğu ── */}
      <div className="flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 p-3 rounded-2xl bg-surface-card border border-border-brutal">
        <div className="relative flex-1">
          <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-paper-muted" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder={lang === "tr" ? "Yama notlarında ara (örn. Discord, UAC, Tray)..." : "Search changelog (e.g. Discord, UAC, Tray)..."}
            className="w-full pl-9 pr-3 py-1.5 rounded-xl bg-surface-subtle border border-border-brutal text-xs text-paper placeholder:text-paper-faint focus:outline-none focus:border-live transition-colors"
          />
        </div>

        <div className="flex items-center gap-1.5 overflow-x-auto no-scrollbar">
          {[
            { id: "all", labelTr: "Tümü", labelEn: "All" },
            { id: "feature", labelTr: "Yeni", labelEn: "Features" },
            { id: "fix", labelTr: "Düzeltmeler", labelEn: "Fixes" },
            { id: "security", labelTr: "Güvenlik", labelEn: "Security" },
            { id: "perf", labelTr: "Performans", labelEn: "Performance" },
          ].map((tab) => {
            const active = filterType === tab.id;
            return (
              <button
                key={tab.id}
                onClick={() => setFilterType(tab.id)}
                className={`px-3 py-1.5 rounded-xl text-xs font-semibold whitespace-nowrap transition-[transform,opacity] duration-150 active:scale-[0.97] cursor-pointer border ${
                  active
                    ? "bg-live/15 text-live border-live/30 shadow-sm"
                    : "bg-surface-subtle text-paper-muted border-border-brutal hover:text-paper hover:bg-surface-hover"
                }`}
              >
                {lang === "tr" ? tab.labelTr : tab.labelEn}
              </button>
            );
          })}
        </div>
      </div>

      {/* ── Sürümler Zaman Çizelgesi ── */}
      <div className="space-y-6 tabular-nums" aria-busy="false">
        {filteredReleases.map((rel) => (
          <article
            key={rel.version}
            className={`card p-5 lg:p-6 rounded-2xl border transition-opacity duration-150 ${
              rel.isLatest
                ? "border-live/40 bg-surface-card shadow-[var(--shadow-brutal-live)]"
                : "border-border-brutal bg-surface-card"
            }`}
          >
            {/* Sürüm Başlık Satırı */}
            <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 pb-4 border-b border-border-brutal">
              <div className="flex items-center gap-3">
                <div
                  className={`h-10 w-10 rounded-xl flex items-center justify-center font-mono font-bold text-sm border shadow-sm ${
                    rel.isLatest
                      ? "bg-live text-void border-live shadow-live/20 font-black"
                      : "bg-surface-elevated text-paper-bright border-border-brutal"
                  }`}
                >
                  <Tag size={18} />
                </div>
                <div>
                  <div className="flex items-center gap-2">
                    <h3 className="text-base font-black font-mono text-paper-bright">
                      {rel.version}
                    </h3>
                    {rel.isLatest && (
                      <span className="px-2 py-0.5 rounded-full bg-live/20 text-live border border-live/40 text-[10px] font-extrabold uppercase tracking-wider animate-pulse">
                        {lang === "tr" ? "GÜNCEL SÜRÜM" : "LATEST"}
                      </span>
                    )}
                  </div>
                  <h4 className="text-xs font-bold text-paper mt-0.5">
                    {lang === "tr" ? rel.titleTr : rel.titleEn}
                  </h4>
                </div>
              </div>

              <div className="flex items-center gap-1.5 text-xs text-paper-faint font-mono">
                <Calendar size={13} />
                <span>{rel.date}</span>
              </div>
            </div>

            {/* Vurgu / Özet Cümlesi */}
            {(rel.highlightTr || rel.highlightEn) && (
              <div className="mt-3.5 p-3 rounded-xl bg-surface-subtle/70 border border-border-brutal text-xs text-paper-muted flex items-start gap-2.5">
                <Layers size={14} className="text-live shrink-0 mt-0.5" />
                <span>{lang === "tr" ? rel.highlightTr : rel.highlightEn}</span>
              </div>
            )}

            {/* Değişiklik Maddeleri */}
            <div className="mt-4 space-y-2.5">
              {rel.changes.map((item, idx) => {
                const badge = getTypeBadge(item.type);
                const Icon = badge.icon;
                return (
                  <div
                    key={idx}
                    className="p-3 rounded-xl bg-surface-subtle/40 border border-border-brutal hover:border-border-brutal-strong transition-colors flex items-start gap-3 text-xs"
                  >
                    <span
                      className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-md border text-[10px] font-bold tracking-wider uppercase shrink-0 mt-0.5 ${badge.color}`}
                    >
                      <Icon size={11} />
                      <span>{badge.label}</span>
                    </span>
                    <span className="text-paper leading-relaxed font-sans">
                      {lang === "tr" ? item.textTr : item.textEn}
                    </span>
                  </div>
                );
              })}
            </div>
          </article>
        ))}
      </div>
    </div>
  );
}
