//! GitHub release check + update download (v0.9.70; the shared-repository
//! walk v0.3.1).
//!
//! Field report: «الان اپدیت local داریم که عالی کار میکنه ولی بهتره کاری
//! کنیم که دکمه ی install توی about اینطوری کار کنه… وقتی نصب کرد میشه
//! installed… یک منو باز میشه که انیمیشن loading نشون میده از گل ساکورا که
//! میچرخه توی یه دایره و میگه looking for an update بعد میاد گیتهاب منو
//! نگاه میکنه بخش release رو… اگه بود میگه an update avalible بعد اگه روی
//! نوشته کلیک شد اپدیت رو دانلود میکنه و نصب میکنه» — the remote half of
//! the update system:
//!
//! 1. **`check_latest_release`** — asks GitHub's release-LIST API for the
//!    family's shared release repository (cherryCTL/SakuraSmollApps), with
//!    a proper `User-Agent` (GitHub rejects anonymous API clients without
//!    one) and a short timeout. Because the repository is SHARED by every
//!    Sakura product, the walk never trusts the repository's newest
//!    release as ours: it walks the list and takes the newest release
//!    that carries one of THIS product's own assets. A `404` is not an
//!    error — the repository simply has no releases yet — and the outcome
//!    says so instead of pretending the user is up to date.
//! 2. **`RemoteRelease`** — the parsed release: the version, the cleaned
//!    patch-note lines (the release body, bullets and markdown noise
//!    stripped), and the ONE AppImage asset the download takes — always
//!    THIS product's own asset (its name carries the AppID), the
//!    architecture-matching one first (`…x86_64…AppImage` on an x86_64
//!    host), any of ours as the fallback, never a sibling product's.
//! 3. **`download_release_asset`** — streams the chosen asset into a
//!    uniquely-named file in the system temp dir, reporting progress
//!    (bytes received / total when the server tells us) after every chunk,
//!    and verifying the byte count against the release's declared size.
//!    The file is the update's SOURCE: the updater's
//!    `perform_update_from` copies it into the install location, so the
//!    temp file is disposable the moment the install finishes.
//!
//! Everything is best-effort and honest: a network failure is an `Err`
//! with the reason, never a silent "no update".

use std::path::PathBuf;

use serde_json::Value;

use crate::services::updater::{CURRENT_VERSION, is_older_than, version_key};

/// The family's shared release repository — the release source law
/// (Blueprint §23.12, revision 4.7.0): **`cherryCTL/SakuraSmollApps` is
/// the DEFAULT update source of every Sakura product**, because that is
/// the ONE repository where every product the owner builds is released.
/// A different repository is an owner-granted exception (assigned when
/// the requesting user asks for their own) — never an agent's own
/// initiative; the re-point is this single seam plus the README's
/// identity-seam row. Because the repository is SHARED, the check asks
/// the release LIST (not `releases/latest`, which answers for the whole
/// repository and may name a sibling product's release) and walks it:
/// a release belongs to THIS product only when one of its assets carries
/// the AppID in its file name (§23.10 — the build system names every
/// artifact from the product identity), sibling releases are skipped
/// without error, and the newest of ours decides. A repository (or
/// window) without any release of ours answers
/// [`ReleaseCheckOutcome::NoReleases`] honestly. Setting `None` disables
/// the remote half (every check answers
/// [`ReleaseCheckOutcome::NotConfigured`] without network traffic).
pub const RELEASES_LIST_URL: Option<&str> =
    Some("https://api.github.com/repos/cherryCTL/SakuraSmollApps/releases?per_page=100");

/// GitHub's API refuses clients without a User-Agent; ours names the
/// product and its version.
const USER_AGENT: &str = concat!("SakuraStarter/", env!("CARGO_PKG_VERSION"));
const CHECK_TIMEOUT_SECS: u64 = 15;
const CONNECT_TIMEOUT_SECS: u64 = 20;
/// The patch list is a SUMMARY, not the whole release essay.
const MAX_NOTES_LINES: usize = 24;
const MAX_NOTE_CHARS: usize = 220;

/// v0.9.70: the release the check found — everything the update center
/// renders (the version, the patch list) and the download needs (the
/// asset's URL, name and declared size).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRelease {
    /// The release's version (parsed from its tag, `v` stripped).
    pub version: String,
    /// The cleaned, trimmed patch-note lines from the release body.
    pub notes: Vec<String>,
    /// The chosen AppImage asset's file name.
    pub asset_name: String,
    /// The chosen asset's direct download URL.
    pub asset_url: String,
    /// The chosen asset's declared size in bytes (when GitHub tells us).
    pub asset_size: Option<u64>,
}

/// v0.9.70: what one check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseCheckOutcome {
    /// A strictly newer release of ours with a downloadable AppImage asset.
    Available(RemoteRelease),
    /// The newest release of ours is not newer than this build.
    UpToDate,
    /// The repository has no release of ours (no releases at all, or none
    /// carrying one of this product's assets in the walked window).
    NoReleases,
    /// The product has no release source configured (`RELEASES_LIST_URL`
    /// is `None`). Both frontends render it as "update source not
    /// configured".
    NotConfigured,
}

/// v0.9.70/v0.3.1: ask GitHub for the family repository's release list
/// and walk it to the newest release of OURS. Never touches the disk; one
/// HTTPS request with a short timeout. A product without a configured
/// source answers `NotConfigured` without any network traffic at all.
pub async fn check_latest_release() -> Result<ReleaseCheckOutcome, String> {
    let Some(url) = RELEASES_LIST_URL else {
        return Ok(ReleaseCheckOutcome::NotConfigured);
    };
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(CHECK_TIMEOUT_SECS))
        .build()
        .map_err(|error| format!("building the check client failed: {error}"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("reaching GitHub failed: {error}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        // The documented answer of a repository without any release — the
        // family repository starts exactly like that.
        return Ok(ReleaseCheckOutcome::NoReleases);
    }
    if !response.status().is_success() {
        return Err(format!(
            "GitHub answered HTTP {}",
            response.status().as_u16()
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("reading GitHub's answer failed: {error}"))?;
    parse_release_list_check(&body, CURRENT_VERSION, std::env::consts::ARCH)
}

/// v0.9.70: stream the release's chosen AppImage asset into a uniquely
/// named file in the system temp dir, reporting progress to `on_progress`
/// as (bytes received, total bytes when known). The byte count is verified
/// against the release's declared size — a short download is an error, not
/// a corrupted install. The progress callback rides BY VALUE with a bare
/// `FnMut` bound and NO `Send`: the GUI's closure carries a Dioxus `Signal`
/// (UnsyncStorage — neither Send nor Sync), and the app spawns the
/// download through Dioxus's own `spawn`, which — exactly like every other
/// future in the shell that holds a Signal across an await — accepts the
/// non-Send future.
pub async fn download_release_asset(
    release: &RemoteRelease,
    mut on_progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .build()
        .map_err(|error| format!("building the download client failed: {error}"))?;
    let response = client
        .get(&release.asset_url)
        .send()
        .await
        .map_err(|error| format!("downloading the update failed: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "the download answered HTTP {}",
            response.status().as_u16()
        ));
    }
    let total = response.content_length().or(release.asset_size);
    // The version is digits and dots by construction (it came through
    // `parse_version_from_stem`), so it is a safe file name.
    let destination = std::env::temp_dir().join(format!(
        "SakuraStarter-update-{}.AppImage",
        release.version
    ));
    let mut file = tokio::fs::File::create(&destination)
        .await
        .map_err(|error| format!("creating the temporary download file failed: {error}"))?;
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;
    let mut stream = response.bytes_stream();
    let mut received: u64 = 0;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("the download was interrupted: {error}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|error| format!("writing the download failed: {error}"))?;
        received += chunk.len() as u64;
        on_progress(received, total);
    }
    file.flush()
        .await
        .map_err(|error| format!("finishing the download failed: {error}"))?;
    if let Some(expected) = release.asset_size {
        if received != expected {
            let _ = tokio::fs::remove_file(&destination).await;
            return Err(format!(
                "the download is incomplete ({} of {} bytes)",
                received, expected
            ));
        }
    }
    Ok(destination)
}

/// v0.9.70/v0.3.1: parse a version out of a release tag — `v0.9.70` →
/// `0.9.70`, `0.9.70` → `0.9.70`, `1.0` → `1.0`, and the product-scoped
/// shared-repository form `starter-v0.4.0` → `0.4.0` (§23.12 recommends
/// product-scoped tags so tags never collide across products; the parser
/// accepts both). A tag without a dotted digit run (`beta`, `v1`) is not
/// a version; the check says so with an error rather than guessing.
pub fn version_from_tag(tag: &str) -> Option<String> {
    let trimmed = tag.trim().trim_start_matches(['v', 'V']);
    crate::services::updater::parse_version_from_stem(trimmed)
}

/// v0.9.70: the cleaned patch-note lines of a release body — blank lines
/// dropped, markdown bullets/headings/bold stripped, every line capped,
/// and the whole list bounded (the patch list is a summary, not the essay).
pub fn clean_note_lines(body: &str) -> Vec<String> {
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.replace("**", ""))
        .map(|line| {
            line.trim_start_matches(['-', '*', '#', '>', '•'])
                .trim()
                .to_string()
        })
        .filter(|line| !line.is_empty())
        .take(MAX_NOTES_LINES)
        .map(|line| {
            if line.chars().count() > MAX_NOTE_CHARS {
                let cut: String = line.chars().take(MAX_NOTE_CHARS).collect();
                format!("{cut}…")
            } else {
                line
            }
        })
        .collect()
}

/// v0.3.1: the check's pure core — the release-LIST JSON (the family
/// repository's `/releases` answer), the running version and the host
/// architecture walk in, the outcome walks out. The walk:
///
/// - draft and prerelease entries are never candidates;
/// - a release belongs to THIS product only when one of its assets
///   carries the AppID in its file name — a sibling product's release is
///   SKIPPED without error (the shared repository's newest release may
///   be a sibling's, and it must neither install here nor mask our own
///   update sitting deeper in the list);
/// - a release of ours whose tag carries no readable version is an
///   honest error, never a guessed update;
/// - the NEWEST release of ours (numeric comparison, not list order)
///   decides: strictly newer than the running version is an update,
///   anything else is up to date.
///
/// Parameterised so the in-file battery runs it against fixture JSON
/// with zero network.
pub fn parse_release_list_check(
    body: &str,
    current: &str,
    arch: &str,
) -> Result<ReleaseCheckOutcome, String> {
    let value: Value = serde_json::from_str(body)
        .map_err(|error| format!("GitHub's answer is not valid JSON: {error}"))?;
    let Value::Array(releases) = value else {
        // Not a list — the documented shape of a repository without any
        // release (the 404 body) or a non-list answer. Honest empty.
        return Ok(ReleaseCheckOutcome::NoReleases);
    };
    let mut newest_of_ours: Option<(Vec<u64>, RemoteRelease)> = None;
    for entry in releases {
        // Drafts and prereleases are never candidates (the old
        // `releases/latest` endpoint excluded them; the walk keeps that).
        if entry.get("draft").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if entry.get("prerelease").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        // Ours only: a release without one of this product's AppID-carrying
        // assets is a sibling product's (or an asset-less note release) —
        // skipped, never an error, never an install.
        let Some(asset) = our_asset_from_json(&entry, arch) else {
            continue;
        };
        let tag = entry
            .get("tag_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        if tag.is_empty() {
            continue;
        }
        let Some(version) = version_from_tag(tag) else {
            return Err(format!("the release tag \"{tag}\" carries no readable version"));
        };
        let notes = clean_note_lines(entry.get("body").and_then(Value::as_str).unwrap_or_default());
        let release = RemoteRelease {
            version: version.clone(),
            notes,
            asset_name: asset.0,
            asset_url: asset.1,
            asset_size: asset.2,
        };
        let key = version_key(&version);
        if newest_of_ours
            .as_ref()
            .is_none_or(|(best, _)| key > *best)
        {
            newest_of_ours = Some((key, release));
        }
    }
    match newest_of_ours {
        None => Ok(ReleaseCheckOutcome::NoReleases),
        Some((_, release)) => {
            if is_older_than(current, &release.version) {
                Ok(ReleaseCheckOutcome::Available(release))
            } else {
                Ok(ReleaseCheckOutcome::UpToDate)
            }
        }
    }
}

/// The ONE AppImage asset the download may take from a release — THIS
/// product's own assets only (Blueprint §23.12): an asset belongs to the
/// product when its file name carries the AppID (`starter` — the build
/// system names every artifact from the product identity), so the
/// architecture-matching asset of ours is chosen first and any of ours is
/// the fallback, but a sibling product's AppImage is never even a
/// candidate. `None` = the release is not ours.
fn our_asset_from_json(entry: &Value, arch: &str) -> Option<(String, String, Option<u64>)> {
    let empty = Vec::new();
    let assets = entry
        .get("assets")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let mut arch_match: Option<(String, String, Option<u64>)> = None;
    let mut any_of_ours: Option<(String, String, Option<u64>)> = None;
    for asset in assets {
        let Some(name) = asset.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(url) = asset.get("browser_download_url").and_then(Value::as_str) else {
            continue;
        };
        let lower = name.to_lowercase();
        if !lower.ends_with(".appimage") {
            continue;
        }
        // The product's own assets carry its AppID in the file name
        // (`SakuraStarter-<version>-…`). A foreign product's asset (a
        // sibling Sakura app sharing the family repository) is skipped,
        // never downloaded, never installed.
        if !lower.contains(crate::APP_ID) {
            continue;
        }
        let size = asset.get("size").and_then(Value::as_u64);
        let candidate = (name.to_string(), url.to_string(), size);
        let matches_arch = (arch == "x86_64" && (lower.contains("x86_64") || lower.contains("amd64")))
            || (arch == "aarch64" && (lower.contains("aarch64") || lower.contains("arm64")));
        if matches_arch && arch_match.is_none() {
            arch_match = Some(candidate.clone());
        }
        if any_of_ours.is_none() {
            any_of_ours = Some(candidate);
        }
    }
    arch_match.or(any_of_ours)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_json(
        tag: &str,
        body: &str,
        assets: &[(&str, &str, u64)],
        prerelease: bool,
    ) -> String {
        let body = serde_json::to_string(body).unwrap();
        let assets: Vec<String> = assets
            .iter()
            .map(|(name, url, size)| {
                format!(
                    r#"{{"name": "{name}", "browser_download_url": "{url}", "size": {size}}}"#
                )
            })
            .collect();
        format!(
            r#"{{"tag_name": "{tag}", "name": "release", "prerelease": {prerelease}, "body": {body}, "assets": [{}]}}"#,
            assets.join(", ")
        )
    }

    fn list_json(releases: &[String]) -> String {
        format!("[{}]", releases.join(", "))
    }

    #[test]
    fn tags_parse_with_and_without_the_v_prefix() {
        assert_eq!(version_from_tag("v0.9.70").as_deref(), Some("0.9.70"));
        assert_eq!(version_from_tag("0.9.70").as_deref(), Some("0.9.70"));
        assert_eq!(version_from_tag(" V1.2 ").as_deref(), Some("1.2"));
        // The product-scoped shared-repository form (§23.12).
        assert_eq!(
            version_from_tag("starter-v0.4.0").as_deref(),
            Some("0.4.0")
        );
        // No dotted digit run → not a version.
        assert_eq!(version_from_tag("beta"), None);
        assert_eq!(version_from_tag("v1"), None);
        assert_eq!(version_from_tag(""), None);
    }

    #[test]
    fn note_lines_strip_markdown_noise_and_stay_bounded() {
        let notes = clean_note_lines(
            "- **Perennial garden**: fixed count\n\n## Heading\n* bullet\n> quote\nplain line\n",
        );
        assert_eq!(
            notes,
            vec![
                "Perennial garden: fixed count".to_string(),
                "Heading".to_string(),
                "bullet".to_string(),
                "quote".to_string(),
                "plain line".to_string(),
            ]
        );
        // The long-line cap and the list bound.
        let essay = "line\n".repeat(60);
        assert_eq!(clean_note_lines(&essay).len(), MAX_NOTES_LINES);
        let long = "x".repeat(MAX_NOTE_CHARS + 50);
        let capped = clean_note_lines(&long);
        assert_eq!(capped.len(), 1);
        assert!(capped[0].chars().count() <= MAX_NOTE_CHARS + 1);
        assert!(capped[0].ends_with('…'));
    }

    #[test]
    fn a_newer_release_with_an_arch_asset_is_available() {
        let list = list_json(&[release_json(
            "starter-v0.4.0",
            "- the element showcase\n- calmer petals",
            &[
                (
                    "SakuraStarter-0.4.0-x86_64.AppImage",
                    "https://example.com/x86.AppImage",
                    123_456,
                ),
                (
                    "SakuraStarter-0.4.0-aarch64.AppImage",
                    "https://example.com/arm.AppImage",
                    99,
                ),
            ],
            false,
        )]);
        let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
        let ReleaseCheckOutcome::Available(release) = outcome else {
            panic!("a newer release must be available, got {outcome:?}");
        };
        assert_eq!(release.version, "0.4.0");
        assert_eq!(release.asset_name, "SakuraStarter-0.4.0-x86_64.AppImage");
        assert_eq!(release.asset_url, "https://example.com/x86.AppImage");
        assert_eq!(release.asset_size, Some(123_456));
        assert_eq!(
            release.notes,
            vec![
                "the element showcase".to_string(),
                "calmer petals".to_string()
            ]
        );
        // The same list on an aarch64 host picks the aarch64 asset.
        let arm = parse_release_list_check(&list, "0.3.1", "aarch64").unwrap();
        let ReleaseCheckOutcome::Available(arm_release) = arm else {
            panic!("aarch64 must also get its update");
        };
        assert_eq!(
            arm_release.asset_name,
            "SakuraStarter-0.4.0-aarch64.AppImage"
        );
    }

    #[test]
    fn a_siblings_newer_release_never_masks_our_update() {
        // The shared repository's newest release is a sibling product's
        // (a newer tag, its own AppImage); OUR newer release sits deeper
        // in the list. The walk skips the sibling and still finds ours —
        // and never downloads the sibling's binary.
        let sibling = release_json(
            "netscope-v0.9.99",
            "the sibling's release",
            &[(
                "SakuraNetScope-0.9.99-x86_64.AppImage",
                "https://example.com/sibling.AppImage",
                42,
            )],
            false,
        );
        let ours = release_json(
            "starter-v0.4.0",
            "- our update",
            &[(
                "SakuraStarter-0.4.0-x86_64.AppImage",
                "https://example.com/ours.AppImage",
                7,
            )],
            false,
        );
        let list = list_json(&[sibling, ours]);
        let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
        let ReleaseCheckOutcome::Available(release) = outcome else {
            panic!("the sibling's newer release must not mask ours, got {outcome:?}");
        };
        assert_eq!(release.version, "0.4.0");
        assert_eq!(release.asset_name, "SakuraStarter-0.4.0-x86_64.AppImage");
        assert_eq!(release.asset_url, "https://example.com/ours.AppImage");
    }

    #[test]
    fn a_repository_with_only_sibling_releases_says_no_releases_of_ours() {
        let sibling = release_json(
            "v1.0.0",
            "another product's release",
            &[
                (
                    "SakuraNetScope-1.0.0-x86_64.AppImage",
                    "https://example.com/sibling.AppImage",
                    42,
                ),
                ("notes.txt", "https://example.com/notes.txt", 1),
            ],
            false,
        );
        let list = list_json(&[sibling]);
        assert_eq!(
            parse_release_list_check(&list, "0.3.1", "x86_64").unwrap(),
            ReleaseCheckOutcome::NoReleases
        );
    }

    #[test]
    fn prereleases_and_drafts_are_never_candidates() {
        let prerelease = release_json(
            "v0.5.0",
            "a marked prerelease of ours",
            &[(
                "SakuraStarter-0.5.0-x86_64.AppImage",
                "https://example.com/pre.AppImage",
                3,
            )],
            true,
        );
        let stable = release_json(
            "v0.4.0",
            "the stable one",
            &[(
                "SakuraStarter-0.4.0-x86_64.AppImage",
                "https://example.com/stable.AppImage",
                4,
            )],
            false,
        );
        let list = list_json(&[prerelease, stable]);
        let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
        let ReleaseCheckOutcome::Available(release) = outcome else {
            panic!("the prerelease must be skipped, got {outcome:?}");
        };
        assert_eq!(release.version, "0.4.0");
    }

    #[test]
    fn an_asset_of_ours_without_arch_marks_falls_back_to_the_first() {
        let list = list_json(&[release_json(
            "0.4.0",
            "",
            &[(
                "SakuraStarter-0.4.0.AppImage",
                "https://example.com/s.AppImage",
                5,
            )],
            false,
        )]);
        let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
        let ReleaseCheckOutcome::Available(release) = outcome else {
            panic!("the fallback asset must be chosen");
        };
        assert_eq!(release.asset_name, "SakuraStarter-0.4.0.AppImage");
    }

    #[test]
    fn same_or_older_releases_are_up_to_date() {
        let list = list_json(&[release_json(
            "starter-v0.3.1",
            "",
            &[("SakuraStarter-0.3.1-x86_64.AppImage", "u", 1)],
            false,
        )]);
        assert_eq!(
            parse_release_list_check(&list, "0.3.1", "x86_64").unwrap(),
            ReleaseCheckOutcome::UpToDate
        );
        // Numeric, not lexicographic: 0.3.9 < 0.3.10.
        let nines = list_json(&[release_json(
            "v0.3.9",
            "",
            &[("SakuraStarter-0.3.9.AppImage", "u", 1)],
            false,
        )]);
        assert_eq!(
            parse_release_list_check(&nines, "0.3.10", "x86_64").unwrap(),
            ReleaseCheckOutcome::UpToDate
        );
    }

    #[test]
    fn the_semver_newest_of_ours_decides_not_the_list_order() {
        // GitHub orders by creation date, not semver: a hotfix 0.4.1
        // published AFTER 1.0.0 sits first in the list. The walk takes
        // the numeric newest of ours (1.0.0), not the first entry.
        let hotfix = release_json(
            "starter-v0.4.1",
            "",
            &[("SakuraStarter-0.4.1-x86_64.AppImage", "https://example.com/hot.AppImage", 1)],
            false,
        );
        let major = release_json(
            "starter-v1.0.0",
            "",
            &[("SakuraStarter-1.0.0-x86_64.AppImage", "https://example.com/major.AppImage", 2)],
            false,
        );
        let list = list_json(&[hotfix, major]);
        let outcome = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap();
        let ReleaseCheckOutcome::Available(release) = outcome else {
            panic!("the numeric newest of ours must decide, got {outcome:?}");
        };
        assert_eq!(release.version, "1.0.0");
        assert_eq!(release.asset_url, "https://example.com/major.AppImage");
    }

    #[test]
    fn a_repository_without_releases_says_so_honestly() {
        // The API's documented "no releases yet" answer (the 404 body) is
        // not a list — the honest empty answer.
        let outcome = parse_release_list_check(
            r#"{"message": "Not Found", "documentation_url": "https://docs.github.com/rest"}"#,
            "0.3.1",
            "x86_64",
        )
        .unwrap();
        assert_eq!(outcome, ReleaseCheckOutcome::NoReleases);
        // An empty list is the same honest answer.
        assert_eq!(
            parse_release_list_check("[]", "0.3.1", "x86_64").unwrap(),
            ReleaseCheckOutcome::NoReleases
        );
    }

    #[test]
    fn a_release_of_ours_with_a_garbage_tag_is_reported_not_guessed() {
        let list = list_json(&[release_json(
            "nightly",
            "",
            &[("SakuraStarter-nightly-x86_64.AppImage", "u", 1)],
            false,
        )]);
        let error = parse_release_list_check(&list, "0.3.1", "x86_64").unwrap_err();
        assert!(error.contains("no readable version"));
    }

    #[test]
    fn garbage_json_is_an_error() {
        assert!(parse_release_list_check("not json", "0.3.1", "x86_64").is_err());
    }
}
