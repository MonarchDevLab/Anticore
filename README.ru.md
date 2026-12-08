<div align="center">

<p align="center">
  <img src="assets/banner-en.png?v=0.4.1-r2" alt="Anticore - Zero-Loss DPI Circumvention Suite" width="100%" />
</p>

# ANTICORE

### Локальный комплекс обхода DPI и восстановления свободы сети без потери скорости для Windows, macOS и Android

<p align="center">
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/v/release/MonarchDevLab/Anticore?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00F5A0" alt="Версия" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/releases/latest"><img src="https://img.shields.io/github/downloads/MonarchDevLab/Anticore/total?style=for-the-badge&color=07090E&labelColor=0D131D&logo=github&logoColor=00EDFF" alt="Загрузки" /></a>
  <a href="https://github.com/MonarchDevLab/Anticore/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/MonarchDevLab/Anticore/ci.yml?branch=main&style=for-the-badge&color=07090E&labelColor=0D131D&logo=githubactions&logoColor=00F5A0" alt="Статус CI" /></a>
  <img src="https://img.shields.io/badge/%D0%9F%D0%BB%D0%B0%D1%82%D1%84%D0%BE%D1%80%D0%BC%D0%B0-Windows%20%7C%20macOS%20%7C%20Android-07090E?style=for-the-badge&labelColor=0D131D&logo=windows&logoColor=00EDFF" alt="Платформа" />
  <img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B5%D0%BA-Rust%202021%20%C2%B7%20Tauri%202.0%20%C2%B7%20React%2018.3-07090E?style=for-the-badge&labelColor=0D131D&logo=rust&logoColor=FF642B" alt="Стек" />
  <img src="https://img.shields.io/badge/%D0%94%D1%80%D0%B0%D0%B9%D0%B2%D0%B5%D1%80%D1%8B-WinDivert%20%C2%B7%20utun%20%C2%B7%20VpnService-07090E?style=for-the-badge&labelColor=0D131D&logo=shield&logoColor=00EDFF" alt="Драйверы" />
  <img src="https://img.shields.io/badge/%D0%A2%D0%B5%D1%81%D1%82%D1%8B-132%2F132%20%D0%9F%D1%80%D0%BE%D0%B9%D0%B4%D0%B5%D0%BD%D0%BE-07090E?style=for-the-badge&labelColor=0D131D&logo=checkmarx&logoColor=00F5A0" alt="Тесты" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-MIT%20%C2%B7%20Minisign-07090E?style=for-the-badge&labelColor=0D131D&logo=opensourceinitiative&logoColor=FFFFFF" alt="Лицензия" /></a>
</p>

<p align="center">
  <strong>Хирургическое 3-точечное разделение TLS, гоночный RFC 8484 DoH и локальный движок без удалённых прокси</strong><br />
  <em>Разработка: Monolith Works · Распространение: MonarchDevLab</em>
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

## Содержание

- [1. Обзор](#1-обзор)
- [2. Загрузка и установка (v0.4.1)](#2-загрузка-и-установка-v041)
- [3. Архитектура и конвейер пакетов](#3-архитектура-и-конвейер-пакетов)
- [4. Ключевые возможности и обновления v0.4.1](#4-ключевые-возможности-и-обновления-v041)
- [5. Встроенные профили](#5-встроенные-профили)
- [6. Безопасность и тестирование](#6-безопасность-и-тестирование)
- [7. Сборка из исходного кода](#7-сборка-из-исходного-кода)
- [8. Частые вопросы (FAQ)](#8-частые-вопросы-faq)
- [9. Правообладание и лицензия](#9-правообладание-и-лицензия)

---

## 1. Обзор

**Anticore (`v0.4.1`)** - локальный сетевой инструмент с открытым исходным кодом для обхода систем глубокого анализа пакетов (DPI) и DNS-блокировок на Windows, macOS и Android. Вместо маршрутизации через сторонние VPN-серверы Anticore обрабатывает только первый прикладной TCP-пакет на вашем устройстве (`decide_packet` ~`0,74 мкс`), полностью сохраняя скорость канала и пинг. Движок написан на **Rust 2021** и работает в оболочке **Tauri 2.0**, **React 18.3**, **TypeScript 5.5** и **Tailwind CSS 4**.

---

## 2. Загрузка и установка (v0.4.1)

Все официальные сборки доступны на странице релиза [v0.4.1](https://github.com/MonarchDevLab/Anticore/releases/tag/v0.4.1).

### Windows x64

| Пакет | Тип | Размер | Описание | Загрузка | Подпись |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **Установщик NSIS** | `.exe` | `4.73 MB` | Ярлыки и подписанные автообновления OTA | [Anticore_0.4.1_x64-setup.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-setup.exe.sig) |
| **Автономный Portable** | `.exe` | `17.29 MB` | Один исполняемый файл со встроенным драйвером | [Anticore.exe](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore.exe.sig) |
| **Корпоративный MSI** | `.msi` | `6.78 MB` | Тихое развёртывание через GPO, Intune и SCCM | [Anticore_0.4.1_x64_en-US.msi](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi) | [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64_en-US.msi.sig) |
| **Портативный архив** | `.zip` | `6.94 MB` | Распаковка и запуск без записи в реестр | [Anticore_0.4.1_x64-portable.zip](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64-portable.zip) | Все релизы |

### Android Universal APK (`minSdk 24` / Android 7.0+)

| Пакет | Тип | Размер | Архитектуры и ядро | Загрузка |
| :--- | :--- | :---: | :--- | :--- |
| **Universal APK** | `.apk` | `47.73 MB` | `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64` · Без root (`VpnService` + `hev-socks5-tunnel`, `MTU=1500`) + DoH RFC 8484 | [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) |

### macOS 11.0+ (Apple Silicon и Intel)

| Архитектура | Установщик PKG | Образ DMG | Архив CLI | Модели Mac |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon (`arm64`)** | [Anticore_0.4.1_arm64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg) (`7.69 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_arm64.pkg.sig)) | [Anticore_0.4.1_aarch64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_aarch64.dmg) (`8.66 MB`) | [CLI arm64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-arm64-0.4.1.tar.gz) (`0.26 MB`) | M1 / M2 / M3 / M4 |
| **Intel (`x64`)** | [Anticore_0.4.1_x64.pkg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg) (`7.99 MB`, [`.sig`](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.pkg.sig)) | [Anticore_0.4.1_x64.dmg](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore_0.4.1_x64.dmg) (`8.91 MB`) | [CLI x64](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/anticore-cli-macos-x64-0.4.1.tar.gz) (`0.27 MB`) | x86_64 Mac |

```bash
# Быстрая установка на macOS одной командой
curl -fsSL https://raw.githubusercontent.com/MonarchDevLab/Anticore/main/scripts/macos-quick-install.sh | bash
```

> [!IMPORTANT]
> **macOS Gatekeeper:** Для неподписанных `.dmg`-образов macOS добавляет атрибут карантина. Установщик `.pkg` снимает карантин автоматически; при использовании `.dmg` откройте `Системные настройки -> Конфиденциальность и безопасность -> Открыть` или выполните `sudo xattr -cr /Applications/Anticore.app`.

<details>
<summary><strong>Контрольные суммы SHA-256 v0.4.1</strong></summary>

| Файл | Размер | SHA-256 |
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

## 3. Архитектура и конвейер пакетов

```mermaid
flowchart TD
    Win["Windows: WinDivert (L3/L4/L7)"] --> Classifier["Классификатор 1-го пакета (decide_packet ~0.74 us)"]
    Mac["macOS: utun + pfctl Root CLI"] --> Classifier
    And["Android: VpnService + hev-socks5-tunnel (MTU 1500) + LanProxy"] --> Classifier

    Classifier --> Exempt{"Исключения и режим"}
    Exempt -- ".gov.tr / .edu.tr / Банки / passthrough.txt / >1400 B" --> Direct["Прямая передача"]
    Exempt -- "all_sites Вкл или Blacklist" --> Transform{"Протокол"}

    Transform -- "TLS ClientHello (TCP 443)" --> TlsSplit["3-точечный сплит (2 / sni-9 / sni_mid) + 8 KB PQ"]
    Transform -- "QUIC (UDP 443)" --> QuicDrop["Сброс QUIC -> Мгновенный откат к TCP TLS"]
    Transform -- "Android DNS (UDP/TCP 53)" --> DohRace["Гонка RFC 8484 DoH (1.1.1.1 / 8.8.8.8) + Кэш 120 с + NOERROR"]

    TlsSplit --> Dest["Целевой сервер"]
    QuicDrop --> Dest
    DohRace --> Dest
    TlsSplit -- "0 байт ServerHello" --> AutoBypass["Авто-passthrough + FailureRingBuffer (50)"]
    AutoBypass --> Dest
```

---

## 4. Ключевые возможности и обновления v0.4.1

| Подсистема | Техническая спецификация |
| :--- | :--- |
| **3-точечный сплит и 15 примитивов** | Делит `ClientHello` по смещениям `2`, `sni_offset - 9` и середине SNI (`15` шагов `StepDto`). |
| **Режим всех сайтов (`all_sites`)** | Включён по умолчанию с `v0.4.0`: обрабатывает первый пакет любого HTTP/HTTPS-соединения; переключается в режим списка в настройках. |
| **Сетевое ядро Android v0.4.1** | Выравнивание `MTU=1500` в `hevtunnel.yaml` и `VpnService.Builder`, проверка физического IPv6 (`hasGlobalPhysicalIpv6`), пустой `NOERROR` для `HTTPS(65)`/`AAAA(28)`. |
| **Гоночный DoH и DNS-кэш** | Параллельный RFC 8484 DoH (`1500 мс`, `1.1.1.1` / `8.8.8.8`) с резервом `TCP/53` и кэшем на `120 с` с переписыванием `TXID`. |
| **Сборка PQ и исключения** | Объединяет фрагментированные Post-Quantum `ClientHello` до `8 KB` (`25 мс`), защищает `.gov.tr`/банки и добавляет `FailureRingBuffer` (`50` записей) в Тест-центре. |
| **Оболочка и локализация** | `Tauri 2.0` + `React 18.3` (`1080x720`, быстрая панель `340x460`), `10` тем (+ системная) и `5` языков (`tr/en/ru/de/fr`). |

---

## 5. Встроенные профили

Определены в `engine/crates/anticore-core/src/profile.rs`: `turk_telekom` (`TTL=4`, `Fixed(2)`), `superonline` (`TTL=4`, `Fixed(2)`), `turknet` (`TTL=4`, `SniMid`), `vodafone` (`TTL=5`, `Fixed(2)`), `turkcell` (`TTL=3`, `Fixed(2)`), `kablonet` (`TTL=4`, `Fixed(2)`), `gaming` (`TTL=4`, `Fixed(2)`), `universal` (`TTL=4`, `Fixed(2)`).

---

## 6. Безопасность и тестирование

- **Открытый ключ Minisign Ed25519:** `dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1QTRFREEwMDFGNDFFNTMKUldSVEh2UUJvTzJrRmE3UGFDdG81YWtnYUdYSkhFdWQxVGJ0V2VVdHFKNDJvaGZRWS90TWx3ejMK`
- **Проверка:** `minisign -Vm Anticore_0.4.1_x64-setup.exe -p anticore.key.pub` (см. [SECURITY.md](SECURITY.md))
- **Автоматические тесты (`v0.4.1`):** `71 passed` (`engine`, `1 ignored`) + `13 passed` (`desktop/src-tauri --lib`, `1 ignored`) + `48 passed` (`vitest`, `11` файлов) = **`132 / 132`** (ожидается полевая проверка на реальном Android-устройстве).

---

## 7. Сборка из исходного кода

Требования: **Rust `stable`** (2021 Edition), **Node.js `22+`**, MSVC Build Tools (Windows) или Xcode Command Line Tools (macOS).

```bash
git clone https://github.com/MonarchDevLab/Anticore.git
cd Anticore
cd engine && cargo test --workspace && cargo build --release --workspace
cd ../desktop && npm ci && npm test && npm run build && npm run tauri build
```

---

## 8. Частые вопросы (FAQ)

<details>
<summary><strong>1. Может ли Anticore привести к блокировке в онлайн-играх (Valorant, CS2, LoL)?</strong></summary>

Нет. Anticore не вмешивается в файлы, память или игровой трафик и обрабатывает только первый пакет HTTP/HTTPS-рукопожатия.

</details>

<details>
<summary><strong>2. Как использовать Anticore на Android?</strong></summary>

Установите [Anticore-v0.4.1.apk](https://github.com/MonarchDevLab/Anticore/releases/download/v0.4.1/Anticore-v0.4.1.apk) напрямую на Android 7.0+ без root-доступа. Экран раздачи сети в десктопном приложении был удалён в `v0.4.0`; внутренний `LanProxy` используется только локальным туннелем Android.

</details>

---

## 9. Правообладание и лицензия

- **Разработка и права:** **Monolith Works** (`info@monolithworks.com.tr`) · **Канал распространения:** **MonarchDevLab**
- **Лицензия:** [Лицензия MIT](LICENSE) · Сторонние компоненты: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) · История изменений: [CHANGELOG.md](CHANGELOG.md)
- Полная документация: [README.md (Türkçe)](README.md) · [README.en.md (English)](README.en.md)
