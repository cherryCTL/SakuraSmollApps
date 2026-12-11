use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Region {
    Global,
    Inside,
}

impl Region {
    pub fn label(self) -> &'static str {
        match self {
            Self::Global => "GLOBAL",
            Self::Inside => "LOCAL",
        }
    }

    /// Localised label for dialogs.
    pub fn localized(self, t: &crate::i18n::Texts) -> &'static str {
        match self {
            Self::Global => t.d_region_global,
            Self::Inside => t.d_region_inside,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderGroup {
    Providers,
    Sites,
    Mirrors,
}

impl ProviderGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Providers => "PROVIDERS",
            Self::Sites => "SITES",
            Self::Mirrors => "MIRRORS",
        }
    }

    /// Localised section label.
    pub fn localized(self, t: &crate::i18n::Texts) -> &'static str {
        match self {
            Self::Providers => t.section_providers,
            Self::Sites => t.section_sites,
            Self::Mirrors => t.section_mirrors,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CheckKind {
    Icmp,
    Https,
    Dns,
}

impl CheckKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Icmp => "ICMP",
            Self::Https => "HTTPS",
            Self::Dns => "DNS",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub host: String,
    pub checks: Vec<CheckKind>,
    pub note: String,
    pub region: Region,
    pub group: ProviderGroup,
}

impl Provider {
    pub fn new(
        id: &str,
        name: &str,
        host: &str,
        checks: &[CheckKind],
        note: &str,
        region: Region,
        group: ProviderGroup,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            host: host.into(),
            checks: checks.to_vec(),
            note: note.into(),
            region,
            group,
        }
    }

    pub fn enabled(&self, settings: &crate::model::Settings) -> bool {
        match (self.region, self.group) {
            (Region::Global, ProviderGroup::Providers) => settings.scan_global_providers,
            (Region::Global, ProviderGroup::Sites) => settings.scan_global_sites,
            (Region::Inside, ProviderGroup::Providers) => settings.scan_inside_providers,
            (Region::Inside, ProviderGroup::Sites) => settings.scan_inside_sites,
            (Region::Global, ProviderGroup::Mirrors) => settings.scan_global_mirrors,
            (Region::Inside, ProviderGroup::Mirrors) => settings.scan_inside_mirrors,
        }
    }
}

pub fn default_providers() -> Vec<Provider> {
    use CheckKind::{Dns, Https, Icmp};
    use ProviderGroup::{Mirrors, Providers, Sites};
    use Region::{Global, Inside};
    vec![
        Provider::new(
            "google-dns",
            "Google DNS",
            "8.8.8.8",
            &[Icmp, Https],
            "Google Public DNS",
            Global,
            Providers,
        ),
        Provider::new(
            "cloudflare",
            "Cloudflare",
            "1.1.1.1",
            &[Icmp, Https],
            "Resolver / backbone / CDN",
            Global,
            Providers,
        ),
        Provider::new(
            "aws",
            "AWS",
            "aws.amazon.com",
            &[Icmp, Https],
            "Amazon Web Services",
            Global,
            Providers,
        ),
        Provider::new(
            "azure",
            "Azure",
            "azure.microsoft.com",
            &[Icmp, Https],
            "Microsoft Azure",
            Global,
            Providers,
        ),
        Provider::new(
            "akamai",
            "Akamai",
            "www.akamai.com",
            &[Icmp, Https],
            "Akamai CDN",
            Global,
            Providers,
        ),
        Provider::new(
            "ntt",
            "NTT",
            "ntt.com",
            &[Icmp, Https],
            "NTT Global IP Network",
            Global,
            Providers,
        ),
        Provider::new(
            "lumen",
            "Lumen / Level3",
            "4.2.2.2",
            &[Icmp, Dns],
            "Lumen / Level3 resolver",
            Global,
            Providers,
        ),
        Provider::new(
            "alibaba-cloud",
            "Alibaba Cloud",
            "www.alibabacloud.com",
            &[Icmp, Https],
            "Cloud platform",
            Global,
            Providers,
        ),
        Provider::new(
            "cogent",
            "Cogent",
            "cogentco.com",
            &[Icmp, Https],
            "Tier-1 transit",
            Global,
            Providers,
        ),
        Provider::new(
            "digitalocean",
            "DigitalOcean",
            "www.digitalocean.com",
            &[Icmp, Https],
            "Cloud hosting",
            Global,
            Providers,
        ),
        Provider::new(
            "google",
            "google.com",
            "google.com",
            &[Icmp, Https],
            "Google",
            Global,
            Sites,
        ),
        Provider::new(
            "youtube",
            "youtube.com",
            "youtube.com",
            &[Icmp, Https],
            "YouTube",
            Global,
            Sites,
        ),
        Provider::new(
            "facebook",
            "facebook.com",
            "facebook.com",
            &[Icmp, Https],
            "Facebook",
            Global,
            Sites,
        ),
        Provider::new(
            "instagram",
            "instagram.com",
            "instagram.com",
            &[Icmp, Https],
            "Instagram",
            Global,
            Sites,
        ),
        Provider::new(
            "whatsapp",
            "whatsapp.com",
            "whatsapp.com",
            &[Icmp, Https],
            "WhatsApp",
            Global,
            Sites,
        ),
        Provider::new("x", "x.com", "x.com", &[Icmp, Https], "X", Global, Sites),
        Provider::new(
            "wikipedia",
            "wikipedia.org",
            "www.wikipedia.org",
            &[Icmp, Https],
            "Wikimedia",
            Global,
            Sites,
        ),
        Provider::new(
            "telegram",
            "telegram.org",
            "telegram.org",
            &[Icmp, Https],
            "Telegram",
            Global,
            Sites,
        ),
        Provider::new(
            "github",
            "github.com",
            "github.com",
            &[Icmp, Https],
            "GitHub",
            Global,
            Sites,
        ),
        Provider::new(
            "netflix",
            "netflix.com",
            "netflix.com",
            &[Icmp, Https],
            "Netflix",
            Global,
            Sites,
        ),
        Provider::new(
            "hamrah-aval",
            "Hamrah Aval",
            "mci.ir",
            &[Icmp, Https],
            "MCI operator website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "irancell",
            "Irancell",
            "irancell.ir",
            &[Icmp, Https],
            "Operator website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "mokhaberat",
            "Mokhaberat",
            "tci.ir",
            &[Icmp, Https],
            "TCI website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "shatel",
            "Shatel",
            "shatel.ir",
            &[Icmp, Https],
            "ISP website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "arvancloud",
            "ArvanCloud",
            "arvancloud.ir",
            &[Icmp, Https],
            "Cloud / CDN; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "asiatech",
            "Asiatech",
            "asiatech.ir",
            &[Icmp, Https],
            "ISP website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "rightel",
            "Rightel",
            "rightel.ir",
            &[Icmp, Https],
            "Operator website; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "parspack",
            "ParsPack",
            "parspack.com",
            &[Icmp, Https],
            "Cloud hosting; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "iranserver",
            "IranServer",
            "iranserver.com",
            &[Icmp, Https],
            "Hosting provider; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "hamravesh",
            "Hamravesh",
            "hamravesh.com",
            &[Icmp, Https],
            "Cloud platform; hosting not verified",
            Inside,
            Providers,
        ),
        Provider::new(
            "digikala",
            "digikala.com",
            "digikala.com",
            &[Icmp, Https],
            "Digikala",
            Inside,
            Sites,
        ),
        Provider::new(
            "aparat",
            "aparat.com",
            "aparat.com",
            &[Icmp, Https],
            "Aparat",
            Inside,
            Sites,
        ),
        Provider::new(
            "divar",
            "divar.ir",
            "divar.ir",
            &[Icmp, Https],
            "Divar",
            Inside,
            Sites,
        ),
        Provider::new(
            "snapp",
            "snapp.ir",
            "snapp.ir",
            &[Icmp, Https],
            "Snapp",
            Inside,
            Sites,
        ),
        Provider::new(
            "rubika",
            "rubika.ir",
            "rubika.ir",
            &[Icmp, Https],
            "Rubika",
            Inside,
            Sites,
        ),
        Provider::new(
            "eitaa",
            "eitaa.com",
            "eitaa.com",
            &[Icmp, Https],
            "Eitaa",
            Inside,
            Sites,
        ),
        Provider::new(
            "splus",
            "splus.ir",
            "splus.ir",
            &[Icmp, Https],
            "Soroush Plus",
            Inside,
            Sites,
        ),
        Provider::new(
            "bale",
            "bale.ai",
            "bale.ai",
            &[Icmp, Https],
            "Bale",
            Inside,
            Sites,
        ),
        Provider::new(
            "cafebazaar",
            "cafebazaar.ir",
            "cafebazaar.ir",
            &[Icmp, Https],
            "Cafe Bazaar",
            Inside,
            Sites,
        ),
        Provider::new(
            "namava",
            "namava.ir",
            "namava.ir",
            &[Icmp, Https],
            "Namava",
            Inside,
            Sites,
        ),
        Provider::new(
            "arch-mirror",
            "Arch",
            "geo.mirror.pkgbuild.com",
            &[Https],
            "Arch Linux mirror",
            Global,
            Mirrors,
        ),
        Provider::new(
            "debian-mirror",
            "Debian",
            "deb.debian.org",
            &[Https],
            "Debian archive",
            Global,
            Mirrors,
        ),
        Provider::new(
            "fedora-mirror",
            "Fedora",
            "dl.fedoraproject.org",
            &[Https],
            "Fedora repositories",
            Global,
            Mirrors,
        ),
        Provider::new(
            "ubuntu-mirror",
            "Ubuntu",
            "archive.ubuntu.com",
            &[Https],
            "Ubuntu archive",
            Global,
            Mirrors,
        ),
        Provider::new(
            "nix-mirror",
            "Nix",
            "cache.nixos.org",
            &[Https],
            "Nix binary cache",
            Global,
            Mirrors,
        ),
        Provider::new(
            "flathub-mirror",
            "Flathub",
            "dl.flathub.org",
            &[Https],
            "Flathub repository",
            Global,
            Mirrors,
        ),
        Provider::new(
            "iut-mirror",
            "Isfahan U",
            "repo.iut.ac.ir",
            &[Https],
            "IUT mirror; supports several distributions",
            Inside,
            Mirrors,
        ),
        Provider::new(
            "shatel-mirror",
            "Shatel",
            "mirror.shatel.ir",
            &[Https],
            "Iranian Ubuntu and Debian mirror",
            Inside,
            Mirrors,
        ),
        Provider::new(
            "mobinhost-mirror",
            "Mobinhost",
            "mirror.mobinhost.com",
            &[Https],
            "Iranian multi-distro mirror",
            Inside,
            Mirrors,
        ),
        Provider::new(
            "iranserver-mirror",
            "IranServer",
            "mirror.iranserver.com",
            &[Https],
            "Iranian Debian and Ubuntu mirror",
            Inside,
            Mirrors,
        ),
        Provider::new(
            "pardisco-mirror",
            "PardisCo",
            "mirrors.pardisco.co",
            &[Https],
            "Iranian Linux and programming mirror",
            Inside,
            Mirrors,
        ),
        Provider::new(
            "arvan-mirror",
            "Arvan Cloud",
            "mirror.arvancloud.ir",
            &[Https],
            "Iranian multi-distro mirror",
            Inside,
            Mirrors,
        ),
    ]
}

pub fn parse_custom_providers(contents: &str) -> Vec<Provider> {
    let mut section: Option<(Region, ProviderGroup)> = None;
    let mut out = Vec::new();
    for (line_no, raw) in contents.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.to_ascii_lowercase().as_str() {
            "[global]" => {
                section = Some((Region::Global, ProviderGroup::Providers));
                continue;
            }
            "[global-sites]" | "[global_sites]" => {
                section = Some((Region::Global, ProviderGroup::Sites));
                continue;
            }
            "[inside]" => {
                section = Some((Region::Inside, ProviderGroup::Providers));
                continue;
            }
            "[inside-sites]" | "[inside_sites]" => {
                section = Some((Region::Inside, ProviderGroup::Sites));
                continue;
            }
            "[mirrors-global]" | "[global-mirrors]" => {
                section = Some((Region::Global, ProviderGroup::Mirrors));
                continue;
            }
            "[mirrors-inside]" | "[inside-mirrors]" => {
                section = Some((Region::Inside, ProviderGroup::Mirrors));
                continue;
            }
            _ => {}
        }
        let Some((region, group)) = section else {
            continue;
        };
        let fields: Vec<_> = line.splitn(4, '|').map(str::trim).collect();
        if fields.len() < 2 || fields[0].is_empty() || !valid_host(fields[1]) {
            continue;
        }
        let checks = fields
            .get(2)
            .copied()
            .unwrap_or("icmp,https")
            .split(',')
            .filter_map(|value| match value.trim().to_ascii_lowercase().as_str() {
                "icmp" => Some(CheckKind::Icmp),
                "https" => Some(CheckKind::Https),
                "dns" => Some(CheckKind::Dns),
                _ => None,
            })
            .collect::<Vec<_>>();
        if checks.is_empty() {
            continue;
        }
        let name = fields[0].to_string();
        let host = fields[1].to_string();
        let note = fields.get(3).copied().unwrap_or("").to_string();
        let id = format!("custom-{line_no}-{}", slug(&name));
        out.push(Provider {
            id,
            name,
            host,
            checks,
            note,
            region,
            group,
        });
    }
    out
}

/// Host validation shared with the target catalog (v0.9.28): a bare host,
/// an IP, or a URL-ish value with a bounded charset and no spaces.
pub fn valid_host(host: &str) -> bool {
    if host.contains('@') || host.contains(' ') || host.len() > 253 {
        return false;
    }
    let bare = host
        .strip_prefix("https://")
        .or_else(|| host.strip_prefix("http://"))
        .unwrap_or(host);
    !bare.is_empty()
        && bare
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-:/?_%+=$".contains(c))
}

fn slug(text: &str) -> String {
    text.chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() {
                Some(c.to_ascii_lowercase())
            } else if c.is_ascii_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}
