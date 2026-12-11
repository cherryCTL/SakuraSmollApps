//! v0.9.28: the target-prefix catalog — the GUI's editable source for the
//! four monitoring islands (international network / local network /
//! international sites / local sites).
//!
//! A "prefix" is a named, saved SET of monitored items (a name + a host or
//! address). Each island selects one prefix at a time; switching the prefix
//! swaps the rows the island shows (and what gets scanned). The local
//! groups ship country presets (Iran, Japan, Turkey, …), each with 19
//! default items; the international groups ship a single default prefix
//! with 19 items. Users add, rename and delete prefixes and items freely —
//! the catalog persists as `target_prefixes.json` beside the settings.
//!
//! The TUI keeps the plain `providers.conf` pipeline for now (the catalog
//! is consumed by the GUI only, per the v0.9.28 field report).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{Provider, ProviderGroup, Region, provider::CheckKind};
use crate::i18n::Language;

/// One of the four dashboard groups the prefix system covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetGroup {
    GlobalNetwork,
    LocalNetwork,
    GlobalSites,
    LocalSites,
}

impl TargetGroup {
    pub const ALL: [Self; 4] = [
        Self::GlobalNetwork,
        Self::LocalNetwork,
        Self::GlobalSites,
        Self::LocalSites,
    ];

    pub fn region(self) -> Region {
        match self {
            Self::GlobalNetwork | Self::GlobalSites => Region::Global,
            Self::LocalNetwork | Self::LocalSites => Region::Inside,
        }
    }

    pub fn provider_group(self) -> ProviderGroup {
        match self {
            Self::GlobalNetwork | Self::LocalNetwork => ProviderGroup::Providers,
            Self::GlobalSites | Self::LocalSites => ProviderGroup::Sites,
        }
    }

    /// Stable storage key (the JSON map key).
    pub fn key(self) -> &'static str {
        match self {
            Self::GlobalNetwork => "global-network",
            Self::LocalNetwork => "local-network",
            Self::GlobalSites => "global-sites",
            Self::LocalSites => "local-sites",
        }
    }
}

/// One monitored item inside a prefix: a display name plus the host or IP
/// address the probes target. `checks`/`note` keep whatever the seeded
/// providers carried so a re-import loses nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetItem {
    pub id: String,
    pub name: String,
    pub host: String,
    #[serde(default)]
    pub note: String,
    /// Check kinds as lowercase words ("icmp", "https", "dns"); empty means
    /// the default pair icmp+https.
    #[serde(default)]
    pub checks: Vec<String>,
}

impl TargetItem {
    fn curated(id: &str, name: &str, host: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            host: host.into(),
            note: String::new(),
            checks: Vec::new(),
        }
    }

    fn from_provider(provider: &Provider) -> Self {
        Self {
            id: provider.id.clone(),
            name: provider.name.clone(),
            host: provider.host.clone(),
            note: provider.note.clone(),
            checks: provider
                .checks
                .iter()
                .map(|check| match check {
                    CheckKind::Icmp => "icmp".to_string(),
                    CheckKind::Https => "https".to_string(),
                    CheckKind::Dns => "dns".to_string(),
                })
                .collect(),
        }
    }

    fn checks(&self) -> Vec<CheckKind> {
        let parsed: Vec<CheckKind> = self
            .checks
            .iter()
            .filter_map(|word| match word.trim().to_ascii_lowercase().as_str() {
                "icmp" => Some(CheckKind::Icmp),
                "https" => Some(CheckKind::Https),
                "dns" => Some(CheckKind::Dns),
                _ => None,
            })
            .collect();
        if parsed.is_empty() {
            vec![CheckKind::Icmp, CheckKind::Https]
        } else {
            parsed
        }
    }
}

/// A named set of items. `country` marks the country presets (`Some("iran")`)
/// so the UI can localise their names; user prefixes carry `None`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetPrefix {
    pub id: String,
    pub name: String,
    pub items: Vec<TargetItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// The whole editable catalog: prefixes per group plus the selected prefix
/// per group. Unknown keys survive load/save (forward-compatible).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetCatalog {
    pub schema_version: u32,
    /// group key → ordered prefixes.
    pub groups: BTreeMap<String, Vec<TargetPrefix>>,
    /// group key → selected prefix id (validated on read).
    pub selected: BTreeMap<String, String>,
}

/// One shipped country preset: local-network and local-sites item lists,
/// each exactly 19 entries by default.
pub struct CountryPreset {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_fa: &'static str,
    pub network: &'static [(&'static str, &'static str)],
    pub sites: &'static [(&'static str, &'static str)],
}

/// Localised display name for a country id ("iran" → "Iran" / "ایران").
pub fn country_label(id: &str, lang: Language) -> Option<&'static str> {
    let preset = country_presets().iter().find(|preset| preset.id == id)?;
    Some(match lang {
        Language::En => preset.name_en,
        Language::Fa => preset.name_fa,
    })
}

impl TargetCatalog {
    pub fn prefixes(&self, group: TargetGroup) -> &[TargetPrefix] {
        self.groups.get(group.key()).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn prefixes_mut(&mut self, group: TargetGroup) -> &mut Vec<TargetPrefix> {
        self.groups.entry(group.key().to_string()).or_default()
    }

    /// The id of the selected prefix (falling back to the first one).
    pub fn selected_id(&self, group: TargetGroup) -> Option<String> {
        let prefixes = self.prefixes(group);
        let stored = self.selected.get(group.key());
        Some(
            stored
                .and_then(|id| prefixes.iter().find(|p| &p.id == id).map(|p| p.id.clone()))
                .or_else(|| prefixes.first().map(|p| p.id.clone()))?,
        )
    }

    pub fn selected_prefix(&self, group: TargetGroup) -> Option<&TargetPrefix> {
        let id = self.selected_id(group)?;
        self.prefixes(group).iter().find(|p| p.id == id)
    }

    pub fn set_selected(&mut self, group: TargetGroup, id: &str) {
        if self
            .prefixes(group)
            .iter()
            .any(|prefix| prefix.id == id)
        {
            self.selected
                .insert(group.key().to_string(), id.to_string());
        }
    }

    /// A fresh unique id for a new prefix with this display name.
    fn fresh_prefix_id(existing: &[TargetPrefix], name: &str) -> String {
        let base = format!("prefix-{}", slug(name));
        let base = if base.len() > 28 { base[..28].to_string() } else { base };
        let mut candidate = base.clone();
        let mut n = 2;
        while existing.iter().any(|p| p.id == candidate) {
            candidate = format!("{base}-{n}");
            n += 1;
        }
        candidate
    }

    fn fresh_item_id(existing: &[TargetItem]) -> String {
        let mut n = existing.len() + 1;
        let mut candidate = format!("item-{n}");
        while existing.iter().any(|item| item.id == candidate) {
            n += 1;
            candidate = format!("item-{n}");
        }
        candidate
    }

    /// Create a user prefix; `None` when the name is empty or taken.
    pub fn add_prefix(&mut self, group: TargetGroup, name: &str) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let prefixes = self.prefixes_mut(group);
        if prefixes
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(name))
        {
            return None;
        }
        let id = Self::fresh_prefix_id(prefixes, name);
        prefixes.push(TargetPrefix {
            id: id.clone(),
            name: name.to_string(),
            items: Vec::new(),
            country: None,
        });
        Some(id)
    }

    pub fn rename_prefix(&mut self, group: TargetGroup, id: &str, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let prefixes = self.prefixes_mut(group);
        if prefixes
            .iter()
            .any(|p| p.id != id && p.name.eq_ignore_ascii_case(name))
        {
            return false;
        }
        let Some(prefix) = prefixes.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        // A renamed country preset stops being localised-by-country.
        prefix.name = name.to_string();
        prefix.country = None;
        true
    }

    /// Remove a prefix; the selection slides to the next survivor.
    pub fn remove_prefix(&mut self, group: TargetGroup, id: &str) -> bool {
        let prefixes = self.prefixes_mut(group);
        let Some(index) = prefixes.iter().position(|p| p.id == id) else {
            return false;
        };
        prefixes.remove(index);
        let next = prefixes.first().map(|p| p.id.clone());
        if let Some(next) = next {
            self.selected.insert(group.key().to_string(), next);
        } else {
            self.selected.remove(group.key());
        }
        true
    }

    /// Add an item to a prefix; `false` on empty name/host, a bad host or a
    /// duplicate address inside the prefix.
    pub fn add_item(
        &mut self,
        group: TargetGroup,
        prefix_id: &str,
        name: &str,
        host: &str,
    ) -> bool {
        let (name, host) = (name.trim(), host.trim());
        if name.is_empty() || !super::provider::valid_host(host) {
            return false;
        }
        let Some(prefix) = self
            .prefixes_mut(group)
            .iter_mut()
            .find(|p| p.id == prefix_id)
        else {
            return false;
        };
        if prefix
            .items
            .iter()
            .any(|item| item.host.eq_ignore_ascii_case(host))
        {
            return false;
        }
        let id = Self::fresh_item_id(&prefix.items);
        prefix.items.push(TargetItem {
            id,
            name: name.to_string(),
            host: host.to_string(),
            note: String::new(),
            checks: Vec::new(),
        });
        true
    }

    pub fn update_item(
        &mut self,
        group: TargetGroup,
        prefix_id: &str,
        item_id: &str,
        name: &str,
        host: &str,
    ) -> bool {
        let (name, host) = (name.trim(), host.trim());
        if name.is_empty() || !super::provider::valid_host(host) {
            return false;
        }
        let Some(prefix) = self
            .prefixes_mut(group)
            .iter_mut()
            .find(|p| p.id == prefix_id)
        else {
            return false;
        };
        if prefix
            .items
            .iter()
            .any(|item| item.id != item_id && item.host.eq_ignore_ascii_case(host))
        {
            return false;
        }
        let Some(item) = prefix.items.iter_mut().find(|item| item.id == item_id) else {
            return false;
        };
        item.name = name.to_string();
        item.host = host.to_string();
        true
    }

    pub fn remove_item(&mut self, group: TargetGroup, prefix_id: &str, item_id: &str) -> bool {
        let Some(prefix) = self
            .prefixes_mut(group)
            .iter_mut()
            .find(|p| p.id == prefix_id)
        else {
            return false;
        };
        let before = prefix.items.len();
        prefix.items.retain(|item| item.id != item_id);
        before != prefix.items.len()
    }

    /// The selected prefix's items as probe targets (stable ids scoped to
    /// the prefix so two prefixes may share a host without colliding).
    pub fn providers_for(&self, group: TargetGroup) -> Vec<Provider> {
        let Some(prefix) = self.selected_prefix(group) else {
            return Vec::new();
        };
        let (region, provider_group) = (group.region(), group.provider_group());
        prefix
            .items
            .iter()
            .map(|item| Provider::new(
                &format!("{}-{}", prefix.id, item.id),
                &item.name,
                &item.host,
                &item.checks(),
                &item.note,
                region,
                provider_group,
            ))
            .collect()
    }

    /// The one-stop provider list for the GUI: the selected prefix of every
    /// group plus the (unchanged, providers.conf-driven) mirror rows.
    pub fn providers(&self, base: &[Provider]) -> Vec<Provider> {
        let mut out = Vec::new();
        for group in TargetGroup::ALL {
            out.extend(self.providers_for(group));
        }
        out.extend(
            base.iter()
                .filter(|provider| provider.group == ProviderGroup::Mirrors)
                .cloned(),
        );
        out
    }

    /// Select a country's preset in BOTH local groups (Settings shortcut).
    /// `false` when the country is unknown.
    pub fn select_country(&mut self, country: &str) -> bool {
        if !country_presets().iter().any(|preset| preset.id == country) {
            return false;
        }
        for group in [TargetGroup::LocalNetwork, TargetGroup::LocalSites] {
            if let Some(prefix) = self
                .prefixes(group)
                .iter()
                .find(|prefix| prefix.country.as_deref() == Some(country))
            {
                let id = prefix.id.clone();
                self.set_selected(group, &id);
            }
        }
        true
    }

    /// The country both local groups agree on (`None` when they differ or a
    /// custom prefix is active) — the Settings dropdown's current value.
    pub fn active_country(&self) -> Option<String> {
        let network = self
            .selected_prefix(TargetGroup::LocalNetwork)
            .and_then(|prefix| prefix.country.clone());
        let sites = self
            .selected_prefix(TargetGroup::LocalSites)
            .and_then(|prefix| prefix.country.clone());
        match (network, sites) {
            (Some(a), Some(b)) if a == b => Some(a),
            _ => None,
        }
    }

    /// Read-side fix-ups: unknown or missing selections fall back to each
    /// group's first prefix, and the schema version floors at 1.
    pub fn validate(&mut self) {
        self.schema_version = self.schema_version.max(1);
        for group in TargetGroup::ALL {
            if let Some(id) = self.selected_id(group) {
                self.selected.insert(group.key().to_string(), id);
            }
        }
    }
}

fn slug(text: &str) -> String {
    text.chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else if ch.is_ascii_whitespace() || ch == '-' || ch == '_' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

// ── Shipped data ──────────────────────────────────────────────────────────

/// Curated extras that extend the international groups to their default 19.
const GLOBAL_NETWORK_EXTRAS: &[(&str, &str)] = &[
    ("Oracle Cloud", "oracle.com"),
    ("IBM Cloud", "ibm.com"),
    ("Linode", "linode.com"),
    ("Vultr", "vultr.com"),
    ("Hetzner", "hetzner.com"),
    ("OVHcloud", "ovhcloud.com"),
    ("Tencent Cloud", "tencentcloud.com"),
    ("Google Cloud", "cloud.google.com"),
    ("Fastly", "fastly.com"),
];

const GLOBAL_SITES_EXTRAS: &[(&str, &str)] = &[
    ("reddit.com", "reddit.com"),
    ("amazon.com", "amazon.com"),
    ("microsoft.com", "microsoft.com"),
    ("apple.com", "apple.com"),
    ("linkedin.com", "linkedin.com"),
    ("twitch.tv", "twitch.tv"),
    ("spotify.com", "spotify.com"),
    ("discord.com", "discord.com"),
    ("chatgpt.com", "chatgpt.com"),
];

/// The shipped country presets. Every network/sites list has exactly 19
/// entries (a unit test holds the invariant).
pub fn country_presets() -> &'static [CountryPreset] {
    &COUNTRY_PRESETS
}

macro_rules! country {
    (
        $id:literal, $en:literal, $fa:literal,
        network: [$($n_name:literal, $n_host:literal),* $(,)?],
        sites: [$($s_name:literal, $s_host:literal),* $(,)?]
    ) => {
        CountryPreset {
            id: $id,
            name_en: $en,
            name_fa: $fa,
            network: &[$(($n_name, $n_host)),*],
            sites: &[$(($s_name, $s_host)),*],
        }
    };
}

static COUNTRY_PRESETS: &[CountryPreset] = &[
    country!(
        "iran", "Iran", "ایران",
        network: [
            "Hamrah Aval", "mci.ir",
            "Irancell", "irancell.ir",
            "Mokhaberat (TCI)", "tci.ir",
            "Shatel", "shatel.ir",
            "ArvanCloud", "arvancloud.ir",
            "Asiatech", "asiatech.ir",
            "Rightel", "rightel.ir",
            "ParsPack", "parspack.com",
            "IranServer", "iranserver.com",
            "Hamravesh", "hamravesh.com",
            "MobinNet", "mobinnet.ir",
            "ParsOnline", "parsonline.net",
            "IRNIC", "nic.ir",
            "HostIran", "hostiran.net",
            "Datak", "datak.ir",
            "HiWeb", "hiweb.ir",
            "Taliya", "taliya.ir",
            "Sharif University", "sharif.ir",
            "Amirkabir University", "aut.ac.ir",
        ],
        sites: [
            "Digikala", "digikala.com",
            "Aparat", "aparat.com",
            "Divar", "divar.ir",
            "Snapp", "snapp.ir",
            "Rubika", "rubika.ir",
            "Eitaa", "eitaa.com",
            "Soroush Plus", "splus.ir",
            "Bale", "bale.ai",
            "Cafe Bazaar", "cafebazaar.ir",
            "Namava", "namava.ir",
            "Filimo", "filimo.com",
            "Torob", "torob.com",
            "Zoomit", "zoomit.ir",
            "Varzesh3", "varzesh3.com",
            "ISNA", "isna.ir",
            "Khabar Online", "khabaronline.ir",
            "Jobinja", "jobinja.ir",
            "FilmNet", "filmnet.ir",
            "Shaparak", "shaparak.ir",
        ]
    ),
    country!(
        "japan", "Japan", "ژاپن",
        network: [
            "NTT", "ntt.com",
            "NTT East", "ntt-east.co.jp",
            "NTT West", "ntt-west.co.jp",
            "NTT Docomo", "docomo.ne.jp",
            "KDDI", "kddi.com",
            "au", "au.com",
            "SoftBank", "softbank.jp",
            "OCN", "ocn.ne.jp",
            "IIJ", "iij.ad.jp",
            "Sakura Internet", "sakura.ad.jp",
            "BIGLOBE", "biglobe.ne.jp",
            "So-net", "so-net.ne.jp",
            "@nifty", "nifty.com",
            "Plala", "plala.or.jp",
            "eo (Kansai Electric)", "eonet.ne.jp",
            "J:COM", "jcom.co.jp",
            "Asahi Net", "asahi-net.or.jp",
            "Rakuten Mobile", "mobile.rakuten.co.jp",
            "IIJmio", "iijmio.jp",
        ],
        sites: [
            "Yahoo! Japan", "yahoo.co.jp",
            "Google Japan", "google.co.jp",
            "Amazon Japan", "amazon.co.jp",
            "Rakuten", "rakuten.co.jp",
            "Mercari", "mercari.com",
            "LINE", "line.me",
            "ZOZOTOWN", "zozo.jp",
            "NHK", "nhk.or.jp",
            "Asahi Shimbun", "asahi.com",
            "Nikkei", "nikkei.com",
            "Mainichi Shimbun", "mainichi.jp",
            "Niconico", "nicovideo.jp",
            "pixiv", "pixiv.net",
            "5channel", "5ch.net",
            "Cookpad", "cookpad.com",
            "Hatena", "hatena.ne.jp",
            "Livedoor", "livedoor.com",
            "note", "note.com",
            "Qiita", "qiita.com",
        ]
    ),
    country!(
        "turkey", "Turkey", "ترکیه",
        network: [
            "Türk Telekom", "turktelekom.com.tr",
            "Turkcell", "turkcell.com.tr",
            "Vodafone Turkey", "vodafone.com.tr",
            "Superonline", "superonline.net",
            "TurkNet", "turk.net",
            "Millenicom", "millenicom.com",
            "Türksat", "turksat.com.tr",
            "Natro", "natro.com",
            "Hosting.com.tr", "hosting.com.tr",
            "IHS", "ihs.com.tr",
            "İş Net", "isnet.net.tr",
            "DorukNet", "doruk.net.tr",
            "TRNIC", "nic.tr",
            "ODTÜ", "metu.edu.tr",
            "İTÜ", "itu.edu.tr",
            "Boğaziçi University", "bogazici.edu.tr",
            "Anadolu University", "anadolu.edu.tr",
            "Hacettepe University", "hacettepe.edu.tr",
            "TÜBİTAK", "tubitak.gov.tr",
        ],
        sites: [
            "Google Turkey", "google.com.tr",
            "sahibinden.com", "sahibinden.com",
            "Hepsiburada", "hepsiburada.com",
            "Trendyol", "trendyol.com",
            "n11.com", "n11.com",
            "Hürriyet", "hurriyet.com.tr",
            "Milliyet", "milliyet.com.tr",
            "Sabah", "sabah.com.tr",
            "Sözcü", "sozcu.com.tr",
            "NTV", "ntv.com.tr",
            "Habertürk", "haberturk.com",
            "CNN Türk", "cnnturk.com",
            "TRT", "trt.com.tr",
            "Ekşi Sözlük", "eksisozluk.com",
            "DonanımHaber", "donanimhaber.com",
            "CHIP Online", "chip.com.tr",
            "Yemeksepeti", "yemeksepeti.com",
            "Şikayetvar", "sikayetvar.com",
            "e-Devlet", "turkiye.gov.tr",
        ]
    ),
    country!(
        "germany", "Germany", "آلمان",
        network: [
            "Deutsche Telekom", "telekom.com",
            "t-online", "t-online.de",
            "Vodafone Germany", "vodafone.de",
            "O2 (Telefónica)", "o2online.de",
            "1&1", "1und1.de",
            "freenet", "freenet.de",
            "NetCologne", "netcologne.de",
            "M-net", "m-net.de",
            "Deutsche Glasfaser", "deutsche-glasfaser.de",
            "Versatel", "versatel.de",
            "Hetzner", "hetzner.com",
            "IONOS", "ionos.de",
            "Strato", "strato.de",
            "Contabo", "contabo.com",
            "DENIC", "denic.de",
            "DE-CIX", "de-cix.net",
            "TU Berlin", "tu-berlin.de",
            "TUM", "tum.de",
            "Heidelberg University", "uni-heidelberg.de",
        ],
        sites: [
            "Google Germany", "google.de",
            "Amazon Germany", "amazon.de",
            "eBay Germany", "ebay.de",
            "Otto", "otto.de",
            "Zalando", "zalando.de",
            "idealo", "idealo.de",
            "CHECK24", "check24.de",
            "ImmoScout24", "immoscout24.de",
            "AutoScout24", "autoscout24.de",
            "mobile.de", "mobile.de",
            "DER SPIEGEL", "spiegel.de",
            "FOCUS Online", "focus.de",
            "Bild", "bild.de",
            "DIE WELT", "welt.de",
            "DIE ZEIT", "zeit.de",
            "heise online", "heise.de",
            "gutefrage.net", "gutefrage.net",
            "GMX", "gmx.net",
            "Web.de", "web.de",
        ]
    ),
    country!(
        "france", "France", "فرانسه",
        network: [
            "Orange", "orange.com",
            "Orange Business", "orangebusiness.com",
            "SFR", "sfr.fr",
            "Free", "free.fr",
            "Bouygues Telecom", "bouyguestelecom.fr",
            "Iliad", "iliad.fr",
            "OVHcloud", "ovhcloud.com",
            "Scaleway", "scaleway.com",
            "Gandi", "gandi.net",
            "Online.net", "online.net",
            "Outscale", "outscale.com",
            "Clever Cloud", "clever-cloud.com",
            "AFNIC", "afnic.fr",
            "France-IX", "franceix.net",
            "RENATER", "renater.fr",
            "ENS", "ens.fr",
            "École Polytechnique", "polytechnique.edu",
            "Sorbonne Université", "sorbonne-universite.fr",
            "Nordnet", "nordnet.fr",
        ],
        sites: [
            "Google France", "google.fr",
            "Amazon France", "amazon.fr",
            "eBay France", "ebay.fr",
            "Cdiscount", "cdiscount.com",
            "Fnac", "fnac.com",
            "Leboncoin", "leboncoin.fr",
            "PagesJaunes", "pagesjaunes.fr",
            "CommentCaMarche", "commentcamarche.net",
            "Le Monde", "lemonde.fr",
            "Le Figaro", "lefigaro.fr",
            "Libération", "liberation.fr",
            "BFMTV", "bfmtv.com",
            "France Info", "francetvinfo.fr",
            "Ouest-France", "ouest-france.fr",
            "20 Minutes", "20minutes.fr",
            "Doctolib", "doctolib.fr",
            "SNCF", "sncf.com",
            "impots.gouv.fr", "impots.gouv.fr",
            "service-public.fr", "service-public.fr",
        ]
    ),
    country!(
        "uae", "UAE", "امارات",
        network: [
            "Etisalat (e&)", "etisalat.ae",
            "du", "du.ae",
            "e& group", "eand.com",
            "G42", "g42.ai",
            "Moro Hub", "morohub.ae",
            "Khazna Data Centers", "khaznadatacenters.com",
            "Datamena", "datamena.com",
            "Injazat", "injazat.com",
            "TDRA", "tdra.gov.ae",
            ".ae Registry", "nic.ae",
            "Digital Dubai", "digitaldubai.ae",
            "Dubai Internet City", "dic.ae",
            "Hub71", "hub71.ae",
            "UAE University", "uaeu.ac.ae",
            "Khalifa University", "ku.ac.ae",
            "AUS", "aus.edu",
            "University of Sharjah", "sharjah.ac.ae",
            "Zayed University", "zu.ac.ae",
            "HCT", "hct.ac.ae",
        ],
        sites: [
            "Google UAE", "google.ae",
            "U.AE portal", "u.ae",
            "dubizzle", "dubizzle.com",
            "Bayut", "bayut.com",
            "Property Finder", "propertyfinder.ae",
            "noon", "noon.com",
            "Careem", "careem.com",
            "Gulf News", "gulfnews.com",
            "Khaleej Times", "khaleejtimes.com",
            "The National", "thenationalnews.com",
            "Emirates", "emirates.com",
            "Etihad", "etihad.com",
            "flydubai", "flydubai.com",
            "ADCB", "adcb.com",
            "Emirates NBD", "emiratesnbd.com",
            "Sharaf DG", "sharafdg.com",
            "Time Out Dubai", "timeoutdubai.com",
            "Al-Futtaim", "alfuttaim.com",
            "Deliveroo UAE", "deliveroo.ae",
        ]
    ),
    country!(
        "china", "China", "چین",
        network: [
            "China Mobile", "chinamobile.com",
            "10086 (China Mobile)", "10086.cn",
            "China Telecom", "chinatelecom.com.cn",
            "189.cn (China Telecom)", "189.cn",
            "China Unicom", "chinaunicom.com",
            "10010 (China Unicom)", "10010.com",
            "CNNIC", "cnnic.cn",
            "CERNET", "edu.cn",
            "Alibaba Cloud", "aliyun.com",
            "Tencent Cloud", "cloud.tencent.com",
            "Huawei Cloud", "huaweicloud.com",
            "Baidu AI Cloud", "cloud.baidu.com",
            "UCloud", "ucloud.cn",
            "Qiniu", "qiniu.com",
            "Wangsu CDN", "chinanetcenter.com",
            "21Vianet", "21vianet.com",
            "Tsinghua University", "tsinghua.edu.cn",
            "Peking University", "pku.edu.cn",
            "Fudan University", "fudan.edu.cn",
        ],
        sites: [
            "Baidu", "baidu.com",
            "QQ", "qq.com",
            "Taobao", "taobao.com",
            "Tmall", "tmall.com",
            "JD.com", "jd.com",
            "Alipay", "alipay.com",
            "Bilibili", "bilibili.com",
            "Douyin", "douyin.com",
            "Zhihu", "zhihu.com",
            "Weibo", "weibo.com",
            "Xiaohongshu", "xiaohongshu.com",
            "Ctrip", "ctrip.com",
            "Meituan", "meituan.com",
            "Dianping", "dianping.com",
            "NetEase", "163.com",
            "Sohu", "sohu.com",
            "Sina", "sina.com.cn",
            "Toutiao", "toutiao.com",
            "Hupu", "hupu.com",
        ]
    ),
    country!(
        "india", "India", "هند",
        network: [
            "Reliance Jio", "jio.com",
            "Airtel", "airtel.in",
            "Vi (Vodafone Idea)", "vi.in",
            "BSNL", "bsnl.co.in",
            "ACT Fibernet", "actcorp.in",
            "Hathway", "hathway.net",
            "Excitel", "excitel.com",
            "Tata Communications", "tatacomm.com",
            "Sify", "sify.com",
            "CtrlS", "ctrls.com",
            "NIXI", "nixi.in",
            "ERNET", "ernet.in",
            "NIC", "nic.in",
            "MeitY", "meity.gov.in",
            "IIT Delhi", "iitd.ac.in",
            "IIT Bombay", "iitb.ac.in",
            "IISc Bangalore", "iisc.ac.in",
            "University of Delhi", "du.ac.in",
            "RailTel", "railtelindia.com",
        ],
        sites: [
            "Google India", "google.co.in",
            "Amazon India", "amazon.in",
            "Flipkart", "flipkart.com",
            "Myntra", "myntra.com",
            "Snapdeal", "snapdeal.com",
            "IRCTC", "irctc.co.in",
            "Zomato", "zomato.com",
            "Swiggy", "swiggy.com",
            "MakeMyTrip", "makemytrip.com",
            "Naukri", "naukri.com",
            "Shaadi.com", "shaadi.com",
            "Indiatimes", "indiatimes.com",
            "NDTV", "ndtv.com",
            "Aaj Tak", "aajtak.in",
            "Hindustan Times", "hindustantimes.com",
            "The Indian Express", "indianexpress.com",
            "The Hindu", "thehindu.com",
            "Moneycontrol", "moneycontrol.com",
            "Paytm", "paytm.com",
        ]
    ),
];

/// Merge a seeded provider list with curated extras up to the default size
/// of 19 items: the seed keeps its order and checks/notes, extras only add
/// hosts the seed does not already carry.
fn seed_items(seed: &[Provider], extras: &[(&str, &str)]) -> Vec<TargetItem> {
    let mut items: Vec<TargetItem> = seed.iter().map(TargetItem::from_provider).collect();
    for (name, host) in extras {
        if items
            .iter()
            .any(|item| item.host.eq_ignore_ascii_case(host))
        {
            continue;
        }
        if items.len() >= 19 {
            break;
        }
        let id = format!("extra-{}", slug(host));
        items.push(TargetItem::curated(&id, name, host));
    }
    items
}

fn curated_items(list: &[(&str, &str)]) -> Vec<TargetItem> {
    list.iter()
        .enumerate()
        .map(|(index, (name, host))| TargetItem::curated(&format!("item-{}", index + 1), name, host))
        .collect()
}

/// The first-run catalog: one prefix per international group seeded from the
/// current providers (so `providers.conf` edits survive), and the country
/// presets for both local groups with Iran selected — the Iranian defaults
/// the dashboard showed before, extended to 19.
pub fn default_catalog(base: &[Provider]) -> TargetCatalog {
    let mut catalog = TargetCatalog {
        schema_version: 1,
        ..Default::default()
    };
    for (group, extras) in [
        (TargetGroup::GlobalNetwork, GLOBAL_NETWORK_EXTRAS),
        (TargetGroup::GlobalSites, GLOBAL_SITES_EXTRAS),
    ] {
        let seed: Vec<Provider> = base
            .iter()
            .filter(|provider| {
                provider.region == group.region() && provider.group == group.provider_group()
            })
            .cloned()
            .collect();
        let items = seed_items(&seed, extras);
        catalog.prefixes_mut(group).push(TargetPrefix {
            id: "international".to_string(),
            name: "International".to_string(),
            items,
            country: None,
        });
        catalog.set_selected(group, "international");
    }
    for preset in country_presets() {
        for (group, list) in [
            (TargetGroup::LocalNetwork, preset.network),
            (TargetGroup::LocalSites, preset.sites),
        ] {
            let items = if preset.id == "iran" {
                // First run keeps whatever the old dashboard monitored
                // (defaults plus providers.conf edits) at the front, then
                // fills up with the curated Iranian extras.
                let seed: Vec<Provider> = base
                    .iter()
                    .filter(|provider| {
                        provider.region == group.region()
                            && provider.group == group.provider_group()
                    })
                    .cloned()
                    .collect();
                seed_items(&seed, list)
            } else {
                curated_items(list)
            };
            catalog.prefixes_mut(group).push(TargetPrefix {
                id: format!("country-{}", preset.id),
                name: preset.name_en.to_string(),
                items,
                country: Some(preset.id.to_string()),
            });
        }
    }
    catalog.set_selected(TargetGroup::LocalNetwork, "country-iran");
    catalog.set_selected(TargetGroup::LocalSites, "country-iran");
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::provider::default_providers;

    #[test]
    fn country_presets_carry_nineteen_items_each() {
        for preset in country_presets() {
            assert_eq!(preset.network.len(), 19, "{} network size", preset.id);
            assert_eq!(preset.sites.len(), 19, "{} sites size", preset.id);
        }
    }

    #[test]
    fn country_preset_hosts_are_unique() {
        for preset in country_presets() {
            for list in [preset.network, preset.sites] {
                let hosts: Vec<&str> = list.iter().map(|(_, host)| *host).collect();
                let mut sorted = hosts.clone();
                sorted.sort_unstable();
                sorted.dedup();
                assert_eq!(hosts.len(), sorted.len(), "{} duplicate host", preset.id);
            }
        }
    }

    #[test]
    fn default_catalog_seeds_international_once_and_countries_for_locals() {
        let base = default_providers();
        let catalog = default_catalog(&base);
        assert_eq!(catalog.prefixes(TargetGroup::GlobalNetwork).len(), 1);
        assert_eq!(catalog.prefixes(TargetGroup::GlobalSites).len(), 1);
        assert_eq!(
            catalog.prefixes(TargetGroup::GlobalNetwork)[0].items.len(),
            19
        );
        assert_eq!(catalog.prefixes(TargetGroup::GlobalSites)[0].items.len(), 19);
        let countries = country_presets().len();
        assert_eq!(catalog.prefixes(TargetGroup::LocalNetwork).len(), countries);
        assert_eq!(catalog.prefixes(TargetGroup::LocalSites).len(), countries);
        // Iran is the default local selection and carries the seeded
        // providers, checks and notes preserved (Hamrah Aval from the old
        // defaults stays first).
        let iran = catalog.selected_prefix(TargetGroup::LocalNetwork).unwrap();
        assert_eq!(iran.country.as_deref(), Some("iran"));
        assert_eq!(iran.items.len(), 19);
        assert_eq!(iran.items[0].host, "mci.ir");
        // Seeded international providers keep their checks: Lumen's
        // DNS probe survives the catalog round.
        let international = catalog.selected_prefix(TargetGroup::GlobalNetwork).unwrap();
        let lumen = international
            .items
            .iter()
            .find(|item| item.host == "4.2.2.2")
            .expect("lumen from the seeded providers");
        assert!(lumen.checks.contains(&"dns".to_string()));
    }

    #[test]
    fn providers_for_scopes_ids_to_the_prefix() {
        let catalog = default_catalog(&default_providers());
        let providers = catalog.providers_for(TargetGroup::GlobalNetwork);
        assert_eq!(providers.len(), 19);
        assert!(providers
            .iter()
            .all(|provider| provider.region == Region::Global
                && provider.group == ProviderGroup::Providers));
        assert!(providers.iter().all(|provider| provider.id.starts_with("international-")));
        let mut names: Vec<&str> = providers.iter().map(|p| p.host.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), providers.len());
    }

    #[test]
    fn prefix_and_item_mutations_hold() {
        let mut catalog = default_catalog(&default_providers());
        let group = TargetGroup::GlobalSites;
        let id = catalog
            .add_prefix(group, "My set")
            .expect("prefix created");
        assert!(catalog.add_prefix(group, "my SET").is_none(), "duplicate name");
        assert!(catalog.add_prefix(group, "   ").is_none(), "blank name");
        catalog.set_selected(group, &id);
        assert_eq!(catalog.selected_id(group).as_deref(), Some(id.as_str()));

        assert!(catalog.add_item(group, &id, "Example", "example.org"));
        assert!(!catalog.add_item(group, &id, "Dup", "EXAMPLE.org"), "duplicate host");
        assert!(!catalog.add_item(group, &id, "Bad", "not a host!"), "invalid host");
        let item_id = catalog
            .selected_prefix(group)
            .unwrap()
            .items
            .first()
            .unwrap()
            .id
            .clone();
        assert!(catalog.update_item(group, &id, &item_id, "Renamed", "example.com"));
        assert!(!catalog
            .update_item(group, &id, &item_id, "Renamed", "bad host")
        );
        assert_eq!(
            catalog.selected_prefix(group).unwrap().items[0].host,
            "example.com"
        );
        assert!(catalog.remove_item(group, &id, &item_id));
        assert!(catalog.selected_prefix(group).unwrap().items.is_empty());

        assert!(catalog.rename_prefix(group, &id, "My Tokyo set"));
        assert_eq!(
            catalog.selected_prefix(group).unwrap().name,
            "My Tokyo set"
        );
        assert!(catalog.remove_prefix(group, &id));
        assert_ne!(catalog.selected_id(group).as_deref(), Some(id.as_str()));
    }

    #[test]
    fn removing_the_selected_prefix_reselects_the_first() {
        let mut catalog = default_catalog(&default_providers());
        let group = TargetGroup::LocalSites;
        let first = catalog.prefixes(group)[0].id.clone();
        catalog.set_selected(group, &first);
        assert!(catalog.remove_prefix(group, &first));
        let next = catalog.selected_id(group).expect("another prefix remains");
        assert_eq!(next, catalog.prefixes(group)[0].id);
    }

    #[test]
    fn select_country_switches_both_local_groups() {
        let mut catalog = default_catalog(&default_providers());
        assert!(catalog.select_country("japan"));
        assert_eq!(
            catalog
                .selected_prefix(TargetGroup::LocalNetwork)
                .unwrap()
                .country
                .as_deref(),
            Some("japan")
        );
        assert_eq!(
            catalog
                .selected_prefix(TargetGroup::LocalSites)
                .unwrap()
                .country
                .as_deref(),
            Some("japan")
        );
        assert_eq!(catalog.active_country().as_deref(), Some("japan"));
        assert!(!catalog.select_country("atlantis"));
        // A custom prefix on one side breaks the shared country.
        let id = catalog
            .add_prefix(TargetGroup::LocalSites, "Custom")
            .unwrap();
        catalog.set_selected(TargetGroup::LocalSites, &id);
        assert_eq!(catalog.active_country(), None);
    }

    #[test]
    fn catalog_providers_keep_the_mirrors_from_base() {
        let base = default_providers();
        let mirror_count = base
            .iter()
            .filter(|provider| provider.group == ProviderGroup::Mirrors)
            .count();
        let providers = default_catalog(&base).providers(&base);
        let mirrors = providers
            .iter()
            .filter(|provider| provider.group == ProviderGroup::Mirrors)
            .count();
        assert_eq!(mirrors, mirror_count);
    }
}
