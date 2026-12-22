//! Blacklist (hedef domain listesi) yönetimi ve eşleşme.
//!
//! Format: satır başına bir domain; `#` yorum; boş satır atlanır.
//! Eşleşme suffix bazlıdır: "discord.com" -> "cdn.discord.com" da eşleşir.

use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Blacklist {
    domains: HashSet<String>,
    /// Kullanıcının düz geçiş listesi (`passthrough.txt`).
    exemptions: HashSet<String>,
    /// Liste yok sayılır, tüm TLS/HTTP trafiği hedeflenir.
    target_all: bool,
}

impl Blacklist {
    pub fn from_lines(text: &str) -> Self {
        Self { domains: parse_domains(text), ..Default::default() }
    }

    /// Sites the user wants left alone, one per line.
    pub fn set_exemptions(&mut self, text: &str) {
        self.exemptions = parse_domains(text);
    }

    /// The one decision, shared by every platform, whether a host is processed.
    /// The user's exemption wins, then the target list, then the built-in bank
    /// and public service exemption. `all_sites` applies to what is left.
    pub fn targets(&self, host: &str, all_sites: bool) -> bool {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        if contains_domain(&self.exemptions, &host) {
            return false;
        }
        contains_domain(&self.domains, &host) || (all_sites && !is_builtin_safe_passthrough(&host))
    }

    pub fn set_target_all(&mut self, on: bool) {
        self.target_all = on;
    }

    pub fn target_all(&self) -> bool {
        self.target_all
    }

    pub fn from_file(path: &Path) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::from_lines(&text))
    }

    /// SNI/Host değerinin listedeki herhangi bir domaine (veya alt alanına)
    /// denk gelip gelmediği.
    pub fn matches(&self, hostname: &[u8]) -> bool {
        let host = String::from_utf8_lossy(hostname).to_ascii_lowercase();
        contains_domain(&self.domains, &host)
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }

    /// Tüm domainler (rastgele sıra).
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.domains.iter()
    }
}

/// Created in the data folder to ask a detached engine to stop. The engine then
/// drains captured packets, which killing the process would drop.
pub const STOP_REQUEST_FILE: &str = "detached.stop";

/// True when a stop was requested. The request is removed.
pub fn take_stop_request(data_dir: &Path) -> bool {
    std::fs::remove_file(data_dir.join(STOP_REQUEST_FILE)).is_ok()
}

fn parse_domains(text: &str) -> HashSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        // Olası önek temizliği ("*.example.com" -> "example.com")
        .map(|line| line.trim_start_matches("*.").to_ascii_lowercase())
        .filter(|domain| !domain.is_empty())
        .collect()
}

/// Matches the host itself or any parent: a.b.discord.com -> b.discord.com -> discord.com
pub(crate) fn contains_domain(domains: &HashSet<String>, host: &str) -> bool {
    let mut rest = host;
    loop {
        if !rest.is_empty() && domains.contains(rest) {
            return true;
        }
        match rest.find('.') {
            Some(dot) => rest = &rest[dot + 1..],
            None => return false,
        }
    }
}

fn domain_matches_root(host: &str, root: &str) -> bool {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let r = root.trim().trim_end_matches('.').to_ascii_lowercase();
    if h.is_empty() || r.is_empty() {
        return false;
    }
    h == r || h.ends_with(&format!(".{r}"))
}

/// Hedef alan adının yerleşik kamu/banka muafiyet listesinde olup olmadığını kontrol eder.
pub fn is_builtin_safe_passthrough(host: &str) -> bool {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if h.is_empty() {
        return false;
    }
    const SAFE_TLDS: &[&str] = &[".gov.tr", ".bel.tr", ".edu.tr", ".k12.tr", ".pol.tr", ".tsk.tr"];
    if SAFE_TLDS.iter().any(|tld| h.ends_with(tld)) {
        return true;
    }
    const SAFE_ROOTS: &[&str] = &[
        "turkiye.gov.tr",
        "edevlet.gov.tr",
        "enabiz.gov.tr",
        "gib.gov.tr",
        "uyap.gov.tr",
        "garantibbva.com.tr",
        "isbank.com.tr",
        "ziraatbank.com.tr",
        "akbank.com",
        "yapikredi.com.tr",
        "vakifbank.com.tr",
        "qnbfinansbank.com",
        "denizbank.com",
        "halkbank.com.tr",
        "kuveytturk.com.tr",
        "teb.com.tr",
        "ing.com.tr",
        "albaraka.com.tr",
        "turkiyefinans.com.tr",
        "ziraatkatilim.com.tr",
        "vakifkatilim.com.tr",
        "odeabank.com.tr",
        "fibabanka.com.tr",
        "enpara.com",
        "papara.com",
        "iyzico.com",
        "paytr.com",
        "param.com.tr",
        "bkmexpress.com.tr",
        "troyodeme.com",
    ];
    SAFE_ROOTS.iter().any(|root| domain_matches_root(&h, root))
}

/// Türkiye ve küresel erişim kısıtlaması uygulanan siteler için genişletilmiş varsayılan hedef listesi.
pub const DEFAULT_BLACKLIST: &str = r#"# Anticore Varsayılan Hedef Listesi (Erişim Kısıtlı & DPI Filtreli Alan Adları)

# --- Discord Ekosistemi ---
discord.com
gateway.discord.gg
cdn.discordapp.com
discordapp.net
discordapp.com
discord.gg
discord.media
discordstatus.com
media.discordapp.net
images-ext-1.discordapp.net
images-ext-2.discordapp.net
dis.gd

# --- Roblox Ekosistemi ---
roblox.com
rbxcdn.com
roblox.cn
setup.rbxcdn.com
api.roblox.com
assetdelivery.roblox.com
clientsettings.roblox.com
clientsettingscdn.roblox.com
versioncompatibility.api.roblox.com

# --- Wattpad & Yayıncılık ---
wattpad.com
wp-assets.emu.io
wattpad.net

# --- Ekşi Sözlük ve Aynaları ---
eksisozluk.com
eksisozluk1923.com
eksisozluk2023.com
eksisozluk42.com
eksisozluk111.com
eksisozluk.org

# --- Resim & Dosya Depolama ---
imgur.com
i.imgur.com
imgur.io
upload.ee

# --- Arşiv & Paste Servisleri ---
archive.org
web.archive.org
wayback.org
pastebin.com
ghostbin.com
justpaste.it

# --- Gizlilik, Mail & VPN Servisleri ---
proton.me
protonmail.com
protonvpn.com
mullvad.net
mullvad.com
nordvpn.com
surfshark.com
torproject.org
bridges.torproject.org
tailscale.com
wireguard.com

# --- Oyun, Akış ve Topluluk ---
steamcommunity.com
steampowered.com
geforcenow.com
nvidiagrid.net
kick.com
nyaa.si
nyaa.land
torrentfreak.com
1337x.to
thepiratebay.org
rutracker.org
fitgirl-repacks.site
dodi-repacks.site

# --- Sosyal Medya & Ağ ---
instagram.com
cdninstagram.com
threads.net

# --- Bağımsız Haber & Bilgi Kaynakları ---
dw.com
voaturkce.com
amerikaninsesi.com
artigercek.com
habersol.org.tr

# --- Yetişkin & Kısıtlı İçerik ve Video CDN'leri ---
pornhub.com
phncdn.com
phprcdn.com
rncdn7.com
pornhubpremium.com
modelhub.com
trafficjunky.com
trafficjunky.net
ptncdn.com
brazzers.com
brazzers-cdn.com
realitykings.com
mofos.com
babes.com

xvideos.com
xvideos2.com
xvideos3.com
xvideos-cdn.com
xv-cdn.com
xvideos.es
static-assets-xv.com

xnxx.com
xnxx2.com
xnxx3.com
xnxx-cdn.com
xnxx.tv

xhamster.com
xhamster2.com
xhamster3.com
xhamsterlive.com
xhamster.desi
xhcdn.com

redtube.com
redtube.net
rdtcdn.com
youporn.com
ypncdn.com
youporn.ph

spankbang.com
spankbang.party
sb-cd.com

stripchat.com
stripcdn.com
strpcdn.com

chaturbate.com
cbimg.org

eporner.com
eporner-cdn.com

beeg.com
tube8.com
porn.com
hqporner.com
heavy-r.com
motherless.com
bravotube.net
erome.com
erome-cdn.com

onlyfans.com
of-media.com
onlyfans-media.com
fansly.com
fanslycdn.com
coomer.party
coomer.su
kemono.party
kemono.su

rule34.xxx
rule34.paheal.net
e-hentai.org
exhentai.org
nhentai.net
gelbooru.com
danbooru.donmai.us
civitai.com
civitai.work
"#;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_request_is_taken_once() {
        let dir = std::env::temp_dir().join(format!("anticore-stop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!take_stop_request(&dir));
        std::fs::write(dir.join(STOP_REQUEST_FILE), "").unwrap();
        assert!(take_stop_request(&dir));
        assert!(!take_stop_request(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn exemption_precedence() {
        let mut bl = Blacklist::from_lines("discord.com\nisbank.com.tr\n");
        // Listing a bank by hand overrides the built-in exemption for that bank only.
        assert!(bl.targets("www.isbank.com.tr", true));
        assert!(!bl.targets("www.akbank.com", true));
        assert!(bl.targets("example.com", true));
        assert!(!bl.targets("example.com", false));

        bl.set_exemptions("# comment\ndiscord.com\nexample.com\n");
        assert!(!bl.targets("cdn.Discord.com.", true));
        assert!(!bl.targets("example.com", true));
        assert!(bl.targets("notexample.com", true));
    }

    #[test]
    fn default_targets_do_not_override_builtin_exemptions() {
        let bl = Blacklist::from_lines(DEFAULT_BLACKLIST);
        let clash: Vec<_> = bl.iter().filter(|d| is_builtin_safe_passthrough(d)).collect();
        assert!(clash.is_empty(), "{clash:?}");
    }

    #[test]
    fn parses_and_ignores_comments() {
        let bl = Blacklist::from_lines("# yorum\n\nexample.com\n*.foo.org\n");
        assert_eq!(bl.len(), 2);
    }

    #[test]
    fn suffix_matching_includes_subdomains() {
        let bl = Blacklist::from_lines("discord.com\n");
        assert!(bl.matches(b"discord.com"));
        assert!(bl.matches(b"cdn.discordapp.com") == false); // farklı kök
        assert!(bl.matches(b"cdn.discord.com"));
        assert!(bl.matches(b"a.b.c.discord.com"));
        assert!(!bl.matches(b"notdiscord.com"));
        assert!(!bl.matches(b"discord.com.evil.tld")); // son ek değil, ön ek tuzağı
    }

    #[test]
    fn video_cdn_matching_covers_streaming_subdomains() {
        let bl = Blacklist::from_lines(DEFAULT_BLACKLIST);
        // Pornhub & MindGeek video CDNs
        assert!(bl.matches(b"pornhub.com"));
        assert!(bl.matches(b"www.pornhub.com"));
        assert!(bl.matches(b"phncdn.com"));
        assert!(bl.matches(b"ci.phncdn.com"));
        assert!(bl.matches(b"ev.phncdn.com"));
        assert!(bl.matches(b"ei.phncdn.com"));
        assert!(bl.matches(b"di.phncdn.com"));
        assert!(bl.matches(b"ev.phncdn.com.lds.rncdn7.com"));
        assert!(bl.matches(b"rncdn7.com"));

        // XVideos & XNXX video CDNs
        assert!(bl.matches(b"xvideos.com"));
        assert!(bl.matches(b"xvideos-cdn.com"));
        assert!(bl.matches(b"cdn77-vid.xvideos-cdn.com"));
        assert!(bl.matches(b"img-egc.xvideos-cdn.com"));
        assert!(bl.matches(b"xv-cdn.com"));
        assert!(bl.matches(b"hls.xv-cdn.com"));
        assert!(bl.matches(b"xnxx.com"));
        assert!(bl.matches(b"xnxx-cdn.com"));

        // XHamster & Stripchat & SpankBang CDNs
        assert!(bl.matches(b"xhamster.com"));
        assert!(bl.matches(b"xhcdn.com"));
        assert!(bl.matches(b"ic-vt-n0.xhcdn.com"));
        assert!(bl.matches(b"spankbang.com"));
        assert!(bl.matches(b"sb-cd.com"));
        assert!(bl.matches(b"sp.sb-cd.com"));
        assert!(bl.matches(b"stripchat.com"));
        assert!(bl.matches(b"stripcdn.com"));
        assert!(bl.matches(b"img.stripcdn.com"));
        assert!(bl.matches(b"eporner.com"));
        assert!(bl.matches(b"eporner-cdn.com"));
    }

    #[test]
    fn target_all_flag_is_off_by_default() {
        let mut bl = Blacklist::from_lines("discord.com
");
        assert!(!bl.target_all());
        bl.set_target_all(true);
        assert!(bl.target_all());
    }

    #[test]
    fn empty_host_never_matches() {
        let bl = Blacklist::from_lines("discord.com\n");
        assert!(!bl.matches(b""));
    }
}
