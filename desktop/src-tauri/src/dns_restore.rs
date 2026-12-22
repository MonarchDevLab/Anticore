//! Remembers the DNS and DoH settings found before Anticore changes them and
//! decides how to put them back.
//!
//! A setting counts as ours only while it equals a server list from
//! [`PROVIDERS`]. Anything else belongs to the user and is never touched by an
//! automatic restore, including changes made after ours.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub struct Provider {
    pub key: &'static str,
    pub name: &'static str,
    pub v4: [&'static str; 2],
    pub v6: [&'static str; 2],
}

/// The first entry is the default.
pub const PROVIDERS: [Provider; 4] = [
    Provider {
        key: "google",
        name: "Google (8.8.8.8)", // Zero Leakage: public DNS
        v4: ["8.8.8.8", "8.8.4.4"], // Zero Leakage: public DNS
        v6: ["2001:4860:4860::8888", "2001:4860:4860::8844"],
    },
    Provider {
        key: "cloudflare",
        name: "Cloudflare (1.1.1.1)", // Zero Leakage: public DNS
        v4: ["1.1.1.1", "1.0.0.1"], // Zero Leakage: public DNS
        v6: ["2606:4700:4700::1111", "2606:4700:4700::1001"],
    },
    Provider {
        key: "quad9",
        name: "Quad9 (9.9.9.9)", // Zero Leakage: public DNS
        v4: ["9.9.9.9", "149.112.112.112"], // Zero Leakage: public DNS
        v6: ["2620:fe::fe", "2620:fe::9"],
    },
    Provider {
        key: "yandex",
        name: "Yandex (77.88.8.8)", // Zero Leakage: public DNS
        v4: ["77.88.8.8", "77.88.8.1"], // Zero Leakage: public DNS
        v6: ["2a02:6b8::feed:0ff", "2a02:6b8:0:1::feed:0ff"],
    },
];

pub fn provider(key: &str) -> &'static Provider {
    PROVIDERS.iter().find(|p| p.key == key).unwrap_or(&PROVIDERS[0])
}

/// Value of `EnableAutoDoh` written by Anticore.
pub const AUTO_DOH_ON: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Doh {
    pub auto: Option<u32>,
    pub template: Option<String>,
}

/// Manually configured servers of one interface. Empty means automatic.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    pub v4: Vec<IpAddr>,
    pub v6: Vec<IpAddr>,
    /// Without DHCP an empty IPv4 list means no DNS at all.
    pub dhcp: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// Keyed by interface id on Windows and by network service name on macOS.
    pub interfaces: BTreeMap<String, Interface>,
    pub doh: Doh,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Saved {
    v4: Option<Vec<IpAddr>>,
    v6: Option<Vec<IpAddr>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Backup {
    interfaces: BTreeMap<String, Saved>,
    doh: Option<Doh>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub guid: String,
    pub servers: Vec<IpAddr>,
}

fn parse_servers(list: &str) -> Vec<IpAddr> {
    list.split([',', ' ']).filter_map(|s| s.trim().parse().ok()).collect()
}

fn is_ours(servers: &[IpAddr]) -> bool {
    PROVIDERS.iter().any(|p| {
        [p.v4, p.v6].iter().any(|list| parse_servers(&list.join(",")) == servers)
    })
}

impl Backup {
    /// Records the latest settings that are not ours.
    pub fn record(&mut self, current: &Settings) {
        for (guid, interface) in &current.interfaces {
            let saved = self.interfaces.entry(guid.clone()).or_default();
            if !is_ours(&interface.v4) {
                saved.v4 = Some(interface.v4.clone());
            }
            if !is_ours(&interface.v6) {
                saved.v6 = Some(interface.v6.clone());
            }
        }
        if current.doh.auto != Some(AUTO_DOH_ON) {
            self.doh = Some(current.doh.clone());
        }
    }

    /// Returns only the interfaces that still carry our servers.
    pub fn restore_plan(&self, current: &Settings) -> Vec<Change> {
        self.plan(current, |interface, saved| {
            let v4 = if is_ours(&interface.v4) {
                self.original_v4(interface, saved)
            } else {
                interface.v4.clone()
            };
            let v6 = if is_ours(&interface.v6) {
                saved.and_then(|s| s.v6.clone()).unwrap_or_default()
            } else {
                interface.v6.clone()
            };
            (v4, v6)
        })
    }

    /// The explicit "reset to DHCP" action: everything becomes automatic,
    /// except IPv4 on interfaces that have no DHCP to take servers from.
    pub fn dhcp_plan(&self, current: &Settings) -> Vec<Change> {
        self.plan(current, |interface, saved| {
            let v4 = if interface.dhcp {
                Vec::new()
            } else if is_ours(&interface.v4) {
                self.original_v4(interface, saved)
            } else {
                interface.v4.clone()
            };
            (v4, Vec::new())
        })
    }

    /// DoH values to write back, or `None` when the current ones are not ours.
    /// Releases before 0.4.2 kept no backup; for those DoH is switched off.
    pub fn doh_to_restore(&self, current: &Settings) -> Option<Doh> {
        (current.doh.auto == Some(AUTO_DOH_ON)).then(|| self.doh.clone().unwrap_or_default())
    }

    fn original_v4(&self, interface: &Interface, saved: Option<&Saved>) -> Vec<IpAddr> {
        let original = saved.and_then(|s| s.v4.clone()).unwrap_or_default();
        if original.is_empty() && !interface.dhcp {
            // Working public DNS beats none.
            interface.v4.clone()
        } else {
            original
        }
    }

    fn plan(
        &self,
        current: &Settings,
        target: impl Fn(&Interface, Option<&Saved>) -> (Vec<IpAddr>, Vec<IpAddr>),
    ) -> Vec<Change> {
        current
            .interfaces
            .iter()
            .filter_map(|(guid, interface)| {
                let (v4, v6) = target(interface, self.interfaces.get(guid));
                if v4 == interface.v4 && v6 == interface.v6 {
                    return None;
                }
                Some(Change { guid: guid.clone(), servers: v4.into_iter().chain(v6).collect() })
            })
            .collect()
    }

    /// A missing file is an empty backup. A damaged one is set aside instead of
    /// failing, or the user could neither change nor reset DNS any more.
    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(backup) => Ok(backup),
                Err(_) => {
                    std::fs::rename(path, path.with_extension("damaged"))
                        .map_err(|e| format!("Bozuk DNS yedeği taşınamadı: {e}"))?;
                    Ok(Self::default())
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("DNS yedeği okunamadı: {e}")),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, text)
            .and_then(|_| std::fs::rename(&temporary, path))
            .map_err(|e| format!("DNS yedeği yazılamadı: {e}"))
    }
}

/// Builds the PowerShell that applies `changes`. Addresses are typed and
/// interface ids are checked, so nothing from the backup file reaches the
/// elevated script as free text.
pub fn restore_script(changes: &[Change], only_connected: bool) -> String {
    let targets: String = changes
        .iter()
        .filter(|c| is_interface_id(&c.guid))
        .map(|c| {
            let servers: Vec<String> = c.servers.iter().map(|ip| format!("'{ip}'")).collect();
            format!("    @{{ Guid = '{}'; Servers = @({}) }}\n", c.guid, servers.join(","))
        })
        .collect();
    let connected = if only_connected { "if ($a.Status -ne 'Up') { continue }" } else { "" };
    format!(
        r#"
$ErrorActionPreference = 'Stop'
$targets = @(
{targets})
$adapters = @(Get-NetAdapter -IncludeHidden -ErrorAction SilentlyContinue)
$failed = 0
foreach ($t in $targets) {{
    $a = $adapters | Where-Object {{ $_.InterfaceGuid -eq $t.Guid }} | Select-Object -First 1
    if (-not $a) {{ continue }}
    {connected}
    try {{
        Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses -ErrorAction Stop
        if ($t.Servers.Count -gt 0) {{
            Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses $t.Servers -ErrorAction Stop
        }}
    }} catch {{ $failed++ }}
}}
Clear-DnsClientCache
if ($failed -gt 0) {{ throw "DNS restore failed on $failed adapter(s)" }}
"#
    )
}

fn is_interface_id(id: &str) -> bool {
    id.len() == 38
        && id.starts_with('{')
        && id.ends_with('}')
        && id[1..37].chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Reads the raw registry values: `Get-DnsClientServerAddress` reports the
/// effective servers and cannot tell manual settings from DHCP ones.
#[cfg(windows)]
pub fn read_settings() -> Result<Settings, String> {
    use windows_registry::LOCAL_MACHINE;

    let open = |path: &str| {
        LOCAL_MACHINE
            .open(format!("SYSTEM\\CurrentControlSet\\Services\\{path}"))
            .map_err(|e| format!("Ağ ayarları okunamadı ({path}): {e}"))
    };
    let mut settings = Settings::default();
    for (path, is_v4) in [
        ("Tcpip\\Parameters\\Interfaces", true),
        ("Tcpip6\\Parameters\\Interfaces", false),
    ] {
        let parent = open(path)?;
        for guid in parent.keys().map_err(|e| format!("Ağ ayarları okunamadı ({path}): {e}"))? {
            let Ok(key) = parent.open(&guid) else { continue };
            let servers = parse_servers(&key.get_string("NameServer").unwrap_or_default());
            let interface = settings
                .interfaces
                .entry(guid.to_ascii_uppercase())
                .or_insert_with(|| Interface { v4: Vec::new(), v6: Vec::new(), dhcp: true });
            if is_v4 {
                interface.v4 = servers;
                interface.dhcp = key.get_u32("EnableDHCP").map(|v| v != 0).unwrap_or(true);
            } else {
                interface.v6 = servers;
            }
        }
    }
    let doh = open("Dnscache\\Parameters")?;
    settings.doh = Doh {
        auto: doh.get_u32("EnableAutoDoh").ok(),
        template: doh.get_string("AutoDohTemplate").ok(),
    };
    Ok(settings)
}

/// Enabled services from `networksetup -listallnetworkservices`. The first line
/// is an explanation and disabled services start with an asterisk.
#[cfg(any(target_os = "macos", test))]
fn parse_network_services(output: &str) -> Vec<String> {
    output
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('*'))
        .map(str::to_string)
        .collect()
}

/// Combines `-getdnsservers`, which prints a sentence when none are set, with `-getinfo`.
#[cfg(any(target_os = "macos", test))]
fn parse_network_service(dns: &str, info: &str) -> Interface {
    let servers = dns.lines().filter_map(|line| line.trim().parse::<IpAddr>().ok());
    let (v4, v6) = servers.partition(|ip| ip.is_ipv4());
    Interface { v4, v6, dhcp: !info.contains("Manual Configuration") }
}

#[cfg(target_os = "macos")]
fn networksetup(args: &[&str]) -> Result<String, String> {
    let output = std::process::Command::new("/usr/sbin/networksetup")
        .args(args)
        .output()
        .map_err(|e| format!("Ağ servisleri okunamadı: {e}"))?;
    if !output.status.success() {
        return Err(format!("Ağ servisleri okunamadı: {}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(target_os = "macos")]
pub fn network_services() -> Result<Vec<String>, String> {
    networksetup(&["-listallnetworkservices"]).map(|output| parse_network_services(&output))
}

#[cfg(target_os = "macos")]
pub fn read_settings() -> Result<Settings, String> {
    let mut settings = Settings::default();
    for service in network_services()? {
        let interface = parse_network_service(
            &networksetup(&["-getdnsservers", &service])?,
            &networksetup(&["-getinfo", &service])?,
        );
        settings.interfaces.insert(service, interface);
    }
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAN: &str = "{AAAAAAAA-0000-0000-0000-000000000001}";
    const WIFI: &str = "{AAAAAAAA-0000-0000-0000-000000000002}";

    fn interface(v4: &str, v6: &str, dhcp: bool) -> Interface {
        Interface { v4: parse_servers(v4), v6: parse_servers(v6), dhcp }
    }

    fn settings(list: &[(&str, Interface)]) -> Settings {
        Settings {
            interfaces: list.iter().map(|(g, i)| (g.to_string(), i.clone())).collect(),
            doh: Doh::default(),
        }
    }

    /// The state after "apply secure DNS" with the given provider.
    fn applied(before: &Settings, key: &str) -> Settings {
        let p = provider(key);
        let mut after = before.clone();
        for i in after.interfaces.values_mut() {
            i.v4 = parse_servers(&p.v4.join(","));
            i.v6 = parse_servers(&p.v6.join(","));
        }
        after
    }

    fn servers_for<'a>(plan: &'a [Change], guid: &str) -> Option<&'a [IpAddr]> {
        plan.iter().find(|c| c.guid == guid).map(|c| c.servers.as_slice())
    }

    #[test]
    fn untouched_dns_is_never_reset() {
        let current = settings(&[
            (LAN, interface("192.168.1.2", "", false)),
            (WIFI, interface("", "", true)),
        ]);
        assert!(Backup::default().restore_plan(&current).is_empty());
    }

    #[test]
    fn restores_manual_and_automatic_dns_after_provider_changes() {
        let before = settings(&[
            (LAN, interface("192.168.1.2,192.168.1.3", "fd00::53", false)),
            (WIFI, interface("", "", true)),
        ]);
        let mut backup = Backup::default();
        backup.record(&before);
        let google = applied(&before, "google");
        backup.record(&google); // switching provider must not replace the original
        let current = applied(&google, "cloudflare");

        let plan = backup.restore_plan(&current);
        assert_eq!(servers_for(&plan, LAN).unwrap(), parse_servers("192.168.1.2,192.168.1.3,fd00::53"));
        assert!(servers_for(&plan, WIFI).unwrap().is_empty());
    }

    #[test]
    fn keeps_changes_the_user_made_after_ours() {
        let before = settings(&[(LAN, interface("", "", true))]);
        let mut backup = Backup::default();
        backup.record(&before);
        let mut current = applied(&before, "google");
        current.interfaces.get_mut(LAN).unwrap().v4 = parse_servers("192.168.1.9");

        let plan = backup.restore_plan(&current);
        assert_eq!(servers_for(&plan, LAN).unwrap(), parse_servers("192.168.1.9"));
    }

    #[test]
    fn without_a_backup_only_dhcp_interfaces_return_to_automatic() {
        let current = applied(
            &settings(&[(LAN, interface("", "", false)), (WIFI, interface("", "", true))]),
            "google",
        );
        let plan = Backup::default().restore_plan(&current);
        assert_eq!(servers_for(&plan, LAN).unwrap(), parse_servers("8.8.8.8,8.8.4.4")); // Zero Leakage: public DNS
        assert!(servers_for(&plan, WIFI).unwrap().is_empty());
    }

    #[test]
    fn explicit_dhcp_reset_never_leaves_a_static_interface_without_dns() {
        let before = settings(&[
            (LAN, interface("192.168.1.2", "", false)),
            (WIFI, interface("192.168.1.2", "", true)),
        ]);
        assert_eq!(servers_for(&Backup::default().dhcp_plan(&before), LAN), None);
        assert!(servers_for(&Backup::default().dhcp_plan(&before), WIFI).unwrap().is_empty());

        let mut backup = Backup::default();
        backup.record(&before);
        let plan = backup.dhcp_plan(&applied(&before, "quad9"));
        assert_eq!(servers_for(&plan, LAN).unwrap(), parse_servers("192.168.1.2"));
        assert!(servers_for(&plan, WIFI).unwrap().is_empty());
    }

    #[test]
    fn restores_previous_doh_values() {
        let original = Doh { auto: Some(1), template: Some("https://dns.example/q".into()) };
        let mut backup = Backup::default();
        backup.record(&Settings { doh: original.clone(), ..Default::default() });
        let ours = Settings { doh: Doh { auto: Some(AUTO_DOH_ON), template: None }, ..Default::default() };
        backup.record(&ours);
        assert_eq!(backup.doh_to_restore(&ours), Some(original.clone()));
        assert_eq!(backup.doh_to_restore(&Settings { doh: original, ..Default::default() }), None);
        assert_eq!(Backup::default().doh_to_restore(&ours), Some(Doh::default()));
    }

    #[test]
    fn parses_macos_network_services() {
        let list = "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Old VPN\nUSB 10/100 LAN\n";
        assert_eq!(parse_network_services(list), ["Wi-Fi", "USB 10/100 LAN"]);
        assert_eq!(
            parse_network_service("There aren't any DNS Servers set on Wi-Fi.\n", "DHCP Configuration\nIP address: 192.168.1.5\n"),
            interface("", "", true)
        );
        assert_eq!(
            parse_network_service("192.168.1.2\nfd00::53\n", "Manual Configuration\nIP address: 192.168.1.5\n"),
            interface("192.168.1.2", "fd00::53", false)
        );
    }

    #[test]
    fn backup_file_roundtrip_and_corruption() {
        let path = std::env::temp_dir().join(format!("anticore-dns-{}.json", std::process::id()));
        assert_eq!(Backup::load(&path).unwrap(), Backup::default());
        let mut backup = Backup::default();
        backup.record(&settings(&[(LAN, interface("192.168.1.2", "", false))]));
        backup.save(&path).unwrap();
        assert_eq!(Backup::load(&path).unwrap(), backup);
        std::fs::write(&path, "{").unwrap();
        assert_eq!(Backup::load(&path).unwrap(), Backup::default());
        assert!(!path.exists());
        std::fs::remove_file(path.with_extension("damaged")).unwrap();
    }

    /// Runs the generated script against stub cmdlets, so no setting changes.
    #[cfg(windows)]
    #[test]
    fn script_targets_the_right_adapters() {
        let changes = [
            Change { guid: LAN.into(), servers: parse_servers("192.168.1.2") },
            Change { guid: WIFI.into(), servers: Vec::new() },
            Change { guid: "'; Write-Output PWNED; '".into(), servers: Vec::new() },
        ];
        let stubs = format!(
            "function Get-NetAdapter {{ param([switch]$IncludeHidden,$ErrorAction) \
               [pscustomobject]@{{InterfaceGuid='{LAN}';ifIndex=7;Status='Up'}}; \
               [pscustomobject]@{{InterfaceGuid='{WIFI}';ifIndex=9;Status='Disconnected'}} }}\n\
             function Set-DnsClientServerAddress {{ param($InterfaceIndex,[switch]$ResetServerAddresses,$ServerAddresses,$ErrorAction) \
               \"$InterfaceIndex reset=$ResetServerAddresses servers=$ServerAddresses\" }}\n\
             function Clear-DnsClientCache {{ 'flush' }}\n"
        );
        let run = |only_connected| {
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command"])
                .arg(format!("{stubs}{}", restore_script(&changes, only_connected)))
                .output()
                .unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).lines().map(str::to_string).collect::<Vec<_>>()
        };
        let lan = ["7 reset=True servers=", "7 reset=False servers=192.168.1.2"];
        assert_eq!(run(false), [lan[0], lan[1], "9 reset=True servers=", "flush"]);
        assert_eq!(run(true), [lan[0], lan[1], "flush"]);
    }

    /// Reads this machine's registry; changes nothing.
    #[cfg(windows)]
    #[test]
    fn reads_interfaces_from_the_registry() {
        let settings = read_settings().unwrap();
        assert!(!settings.interfaces.is_empty());
        assert!(settings.interfaces.keys().all(|id| is_interface_id(id)));
    }
}
