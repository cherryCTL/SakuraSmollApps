//! v0.9.74: the changelog BUNDLED INTO the binary — the update popup's
//! REAL patch list.
//!
//! Field report: «بهتره هر بار که اپدیت میکنی اپ رو اون پیام اپدیت که
//! مینویسه change log رو بنویسی الان سه نسخه اس این اپدیت نمیشه» — the
//! local update offer's "what's new" list was a hand-cut static method in
//! i18n that every release had to remember to re-write (and three releases
//! in a row nobody did). This module makes the list SELF-MAINTAINING: the
//! project's CHANGELOG.md rides along inside the binary
//! ([`BUNDLED_CHANGELOG`]) and [`changelog_notes`] cuts the notes for
//! every version strictly between the installed one and this running
//! build — a «version — title» line per section plus the section's first
//! few bold-led bullets, bounded the same way the remote patch list is.
//!
//! Why the bundled changelog can answer the LOCAL offer honestly: the
//! running AppImage IS the new version, and it was built from the source
//! tree that owns the changelog — every version between the old install
//! and this build is described right here. The REMOTE offer (an older
//! binary learning about a GitHub release) keeps taking its notes from
//! the release body; an old binary cannot know a new release's notes any
//! other way.
//!
//! v0.9.77: the changelog speaks BOTH languages. Field report: «ترجمه‌ی
//! فارسی و انگلیسی برای چنج‌لاگ و چیزایی که جدید اضافه شدن نشون بده» —
//! the popup's notes used to ride whatever language the file happened to
//! be written in (all Persian), so an English interface showed Persian
//! bullets. The file format grew per-bullet language markers and a
//! bilingual section title, and the cut is now language-aware:
//!
//! - `## 0.9.77 (عنوانِ فارسی | English title) — …` — the parenthesised
//!   title splits on `|`: fa on the left, en on the right. A heading
//!   without `|` keeps one title for both languages (every section
//!   written before v0.9.77).
//! - `- fa: **سرپرست**: متن` / `- en: **Lead**: text` — a bullet's
//!   language marker, right after the dash. UNMARKED bullets are the
//!   file's historical Persian (they answer Persian cuts directly, and
//!   serve an English cut only as the honest fallback when a section
//!   predates the bilingual format and has no `en:` bullets at all).
//! - The remote release body uses the SAME markers (`- fa: …` /
//!   `- en: …`); [`lines_for_language`] filters an already-cleaned
//!   remote note list by language the same way, so a bilingual release
//!   body shows each interface its own half.

/// v0.9.74: the project changelog embedded at build time. The path is
/// relative to this file (`crates/netscope-core/src/services/`), so the
/// file is the workspace root's CHANGELOG.md.
pub const BUNDLED_CHANGELOG: &str = include_str!("../../../../CHANGELOG.md");

/// The patch list is a SUMMARY — same bounds the remote patch list uses.
const MAX_NOTES_LINES: usize = 24;
const MAX_NOTE_CHARS: usize = 220;
/// Bold-led bullets kept per version section (the section's own headline
/// line rides above them).
const MAX_BULLETS_PER_SECTION: usize = 4;

/// v0.9.77: cut the notes for one language. Per section the headline
/// uses that language's title half, and the bullets are that language's
/// marked bullets — falling back to the section's UNMARKED (legacy
/// Persian) bullets when it has none, so a section written before the
/// bilingual format still shows its real notes instead of nothing.
pub fn changelog_notes(
    changelog: &str,
    from: &str,
    to: &str,
    language: crate::i18n::Language,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for section in sections_in_range(changelog, from, to) {
        let headline = section_title_line(&section, language);
        if let Some(headline) = headline {
            push_capped(&mut lines, headline, MAX_NOTES_LINES, MAX_NOTE_CHARS);
        }
        for bullet in section.bullets_for(language).take(MAX_BULLETS_PER_SECTION) {
            push_capped(
                &mut lines,
                clean_bullet(bullet),
                MAX_NOTES_LINES,
                MAX_NOTE_CHARS,
            );
        }
    }
    lines
}

/// v0.9.77: filter an already-cleaned remote note list
/// (`clean_note_lines` output) by language — lines marked `- fa:` /
/// `- en:` in the release body arrive here as `fa: …` / `en: …` after
/// the dash stripping and keep only their own language's half; UNMARKED
/// lines (an English auto-generated body, a legacy Persian body) pass
/// through untouched, exactly as before.
pub fn lines_for_language(lines: &[String], language: crate::i18n::Language) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| {
            if let Some(rest) = line.strip_prefix("en:") {
                (language == crate::i18n::Language::En)
                    .then(|| rest.trim().to_string())
            } else if let Some(rest) = line.strip_prefix("fa:") {
                (language == crate::i18n::Language::Fa)
                    .then(|| rest.trim().to_string())
            } else {
                Some(line.clone())
            }
        })
        .filter(|line| !line.is_empty())
        .collect()
}

/// One parsed `## <version> (<title>) — …` section.
struct ChangelogSection {
    version: String,
    /// The parenthesised title from the heading — the Persian half.
    title_fa: String,
    /// v0.9.77: the heading's English title half (`title | title`); when
    /// the heading carries no `|`, this equals `title_fa` (one title,
    /// both languages).
    title_en: String,
    /// The section's `- **Lead**: …` bullet lines, in file order, each
    /// carrying its optional v0.9.77 language marker.
    bullets: Vec<Bullet>,
}

/// One bullet line with its optional v0.9.77 language marker
/// (`- fa: …` / `- en: …`); `None` is the file's historical unmarked
/// Persian.
struct Bullet {
    language: Option<crate::i18n::Language>,
    text: String,
}

impl ChangelogSection {
    /// The bullets for one language: its own marked bullets, or — when
    /// the section has none — its unmarked legacy bullets.
    fn bullets_for(
        &self,
        language: crate::i18n::Language,
    ) -> impl Iterator<Item = &str> {
        let marked: Vec<&str> = self
            .bullets
            .iter()
            .filter(|bullet| bullet.language == Some(language))
            .map(|bullet| bullet.text.as_str())
            .collect();
        if !marked.is_empty() {
            marked.into_iter()
        } else {
            self.bullets
                .iter()
                .filter(|bullet| bullet.language.is_none())
                .map(|bullet| bullet.text.as_str())
                .collect::<Vec<&str>>()
                .into_iter()
        }
    }
}

/// Split a changelog into its version sections and keep the ones with
/// `from < version <= to` (numeric SemVer comparison, file order kept).
fn sections_in_range(changelog: &str, from: &str, to: &str) -> Vec<ChangelogSection> {
    let mut all: Vec<ChangelogSection> = Vec::new();
    for (raw_version, title_fa, title_en, rest) in split_sections(changelog) {
        let bullets = rest
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("- "))
            .map(parse_bullet)
            .collect();
        all.push(ChangelogSection {
            version: raw_version,
            title_fa,
            title_en,
            bullets,
        });
    }
    all.into_iter()
        .filter(|section| {
            crate::services::updater::is_older_than(from, &section.version)
                && !crate::services::updater::is_older_than(to, &section.version)
        })
        .collect()
}

/// `- fa: **Lead**: rest` → the marker split off; a plain
/// `- **Lead**: rest` bullet is unmarked (legacy Persian).
fn parse_bullet(line: &str) -> Bullet {
    let body = line.strip_prefix("- ").unwrap_or(line);
    if let Some(rest) = body.strip_prefix("en:") {
        return Bullet {
            language: Some(crate::i18n::Language::En),
            text: format!("- {}", rest.trim()),
        };
    }
    if let Some(rest) = body.strip_prefix("fa:") {
        return Bullet {
            language: Some(crate::i18n::Language::Fa),
            text: format!("- {}", rest.trim()),
        };
    }
    Bullet {
        language: None,
        text: line.to_string(),
    }
}

/// Split the changelog on `## ` headings: every heading yields
/// `(version, fa title, en title, body-until-next-heading)`. Lines before
/// the first heading are dropped.
fn split_sections(changelog: &str) -> Vec<(String, String, String, String)> {
    let mut sections: Vec<(String, String, String, String)> = Vec::new();
    let mut current: Option<(String, String, String, Vec<&str>)> = None;
    for line in changelog.lines() {
        if let Some(heading) = line.trim().strip_prefix("## ") {
            if let Some((version, title_fa, title_en, body)) = current.take() {
                sections.push((version, title_fa, title_en, body.join("\n")));
            }
            let (version, title_fa, title_en) = split_heading(heading);
            current = Some((version, title_fa, title_en, Vec::new()));
        } else if let Some((_, _, _, body)) = current.as_mut() {
            body.push(line);
        }
    }
    if let Some((version, title_fa, title_en, body)) = current.take() {
        sections.push((version, title_fa, title_en, body.join("\n")));
    }
    sections
}

/// `0.9.73 (انبارِ ابزار: …) — گزارشِ …` → (`"0.9.73"`, fa title, en
/// title). v0.9.77: a title carrying `fa | en` splits into its halves —
/// `0.9.77 (عنوان | Title) — …` → (`"عنوان"`, `"Title"`); a heading
/// without parentheses keeps empty titles, and a parenthesised title
/// without `|` uses itself for BOTH languages (every pre-v0.9.77
/// section).
fn split_heading(heading: &str) -> (String, String, String) {
    let version = heading
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string();
    let parenthesised = heading
        .split_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(title, _)| title.trim().to_string())
        .unwrap_or_default();
    let (title_fa, title_en) = match parenthesised.split_once('|') {
        Some((fa, en)) => (fa.trim().to_string(), en.trim().to_string()),
        None => {
            let shared = parenthesised.clone();
            (parenthesised, shared)
        }
    };
    (version, title_fa, title_en)
}

/// The section's «version — title» line in one language; `None` when the
/// heading carried no title (the version line alone says too little to
/// be worth a row).
fn section_title_line(
    section: &ChangelogSection,
    language: crate::i18n::Language,
) -> Option<String> {
    let title = match language {
        crate::i18n::Language::Fa => &section.title_fa,
        crate::i18n::Language::En => &section.title_en,
    };
    if title.is_empty() {
        return None;
    }
    Some(format!("{} — {}", section.version, title))
}

/// `- **Lead**: rest` → `Lead: rest` — markdown bold and the bullet dash
/// stripped, nothing else touched (the changelog's own words stay).
fn clean_bullet(bullet: &str) -> String {
    bullet
        .trim()
        .trim_start_matches("- ")
        .replace("**", "")
        .trim()
        .to_string()
}

/// Push one line onto the list under the global caps: over-length lines
/// are cut with an ellipsis, the list itself stops at the cap.
fn push_capped(lines: &mut Vec<String>, line: String, max_lines: usize, max_chars: usize) {
    if lines.len() >= max_lines {
        return;
    }
    if line.is_empty() {
        return;
    }
    if line.chars().count() > max_chars {
        let cut: String = line.chars().take(max_chars).collect();
        lines.push(format!("{cut}…"));
    } else {
        lines.push(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language::{En, Fa};

    const FIXTURE: &str = "intro line nobody owns\n\n\
## 0.9.77 (جزیرهٔ صدا | The Sound Island) — گزارشِ میدانی\n\n\
leading paragraph that is not a bullet.\n\n\
- fa: **صدا:** از تمِ صدای سیستم پخش می‌شود\n\
- en: **Sound**: plays through the system sound theme\n\
- fa: **کلیک:** صدای دکمه‌ها\n\
- en: **Clicks**: the button feedback\n\
### a sub-heading that must not become a note line\n\n\
## 0.9.73 (انبارِ ابزار) — گزارشِ میدانی\n\n\
- **Tool shed**: appimagetool lands in SakuraDevInv/tools and is reused forever\n\
- **Atomic download**: a `.part` file moves in only after the ELF check\n\
- **Old location adopted**: never re-fetched\n\
- **Budget report**: the shed is counted\n\
- **Fifth bullet**: beyond the per-section cap\n\n\
## 0.9.72 (قفل‌های NPV) — گزارشِ میدانی\n\n\
- **Passphrases**: the user's own list tries every locked container\n\n\
## 0.9.71 (شکوفاییِ دومِ دیالوگِ نصب) — گزارشِ میدانی\n\n\
- **Folder picker**: choose the installation folder\n\n\
## 0.9.70 (مرکزِ به‌روزرسانی) — گزارشِ میدانی\n\n\
- **Three faces**: the install button's faces\n";

    #[test]
    fn sections_between_from_and_to_both_exclusive_and_inclusive() {
        let notes = changelog_notes(FIXTURE, "0.9.71", "0.9.73", Fa);
        assert_eq!(
            notes.first().map(String::as_str),
            Some("0.9.73 — انبارِ ابزار")
        );
        // 0.9.71 itself is OUT (from is exclusive); 0.9.70 older still.
        assert!(!notes.iter().any(|line| line.contains("شکوفایی")));
        assert!(!notes.iter().any(|line| line.contains("مرکزِ به‌روزرسانی")));
        // 0.9.72 IS in range and its bullet rides along.
        assert!(notes.iter().any(|line| line.contains("قفل‌های NPV")));
        assert!(notes
            .iter()
            .any(|line| line.contains("the user's own list tries every locked container")));
    }

    #[test]
    fn per_section_bullets_are_capped_and_markdown_stripped() {
        let notes = changelog_notes(FIXTURE, "0.9.72", "0.9.73", Fa);
        // The 0.9.73 section alone: headline + exactly 4 bullets.
        let seventy_three: Vec<&String> = notes
            .iter()
            .take_while(|line| !line.contains("قفل‌های NPV"))
            .collect();
        assert_eq!(seventy_three.len(), 5);
        assert!(seventy_three.iter().any(|line| line.contains("Tool shed: ")));
        assert!(!notes.iter().any(|line| line.contains("**")));
        assert!(!notes.iter().any(|line| line.contains("Fifth bullet")));
        assert!(!notes
            .iter()
            .any(|line| line.contains("sub-heading") || line.contains("leading paragraph")));
    }

    #[test]
    fn a_range_with_nothing_in_range_is_empty_not_an_error() {
        assert!(changelog_notes(FIXTURE, "0.9.73", "0.9.73", Fa).is_empty());
        assert!(changelog_notes("", "0.9.70", "0.9.73", En).is_empty());
        assert!(changelog_notes(FIXTURE, "9.9.9", "9.9.10", Fa).is_empty());
    }

    #[test]
    fn the_whole_list_stays_under_the_global_caps() {
        // One fabricated section with far more bullets than both caps.
        let mut essay = String::from("## 0.9.74 (essay) — گزارشِ میدانی\n\n");
        for i in 0..80 {
            essay.push_str(&format!("- **bullet {i}**: padding padding padding\n"));
        }
        let notes = changelog_notes(&essay, "0.9.0", "0.9.74", Fa);
        assert!(notes.len() <= MAX_NOTES_LINES);
        assert!(notes.iter().all(|line| line.chars().count() <= MAX_NOTE_CHARS + 1));
    }

    #[test]
    fn the_real_bundled_changelog_answers_the_current_version() {
        // The shipped binary's own range: from a fictional old install to
        // THIS build — the first line names this very version.
        let notes = changelog_notes(BUNDLED_CHANGELOG, "0.0.1", env!("CARGO_PKG_VERSION"), Fa);
        assert!(!notes.is_empty());
        assert!(notes[0].starts_with(&format!("{} — ", env!("CARGO_PKG_VERSION"))));
        // Every line is bounded and markdown-clean.
        assert!(notes.iter().all(|line| line.chars().count() <= MAX_NOTE_CHARS + 1));
        assert!(!notes.iter().any(|line| line.contains("**")));
    }

    #[test]
    fn a_heading_without_parentheses_skips_its_headline_but_keeps_bullets() {
        let plain = "## 0.9.75\n\n- **bare**: no title in the heading\n";
        let notes = changelog_notes(plain, "0.9.74", "0.9.75", Fa);
        assert_eq!(notes, vec!["bare: no title in the heading".to_string()]);
    }

    // ── v0.9.77: the bilingual cut ───────────────────────────────────

    #[test]
    fn a_bilingual_section_gives_each_language_its_own_half() {
        let fa = changelog_notes(FIXTURE, "0.9.76", "0.9.77", Fa);
        assert_eq!(fa.first().map(String::as_str), Some("0.9.77 — جزیرهٔ صدا"));
        assert!(fa.iter().any(|line| line.contains("از تمِ صدای سیستم")));
        assert!(fa.iter().any(|line| line.contains("صدای دکمه‌ها")));
        assert!(!fa.iter().any(|line| line.contains("sound theme")));
        // The per-section cap rides the LANGUAGE'S OWN bullets: two fa
        // bullets under the headline.
        assert_eq!(fa.len(), 3);

        let en = changelog_notes(FIXTURE, "0.9.76", "0.9.77", En);
        assert_eq!(en.first().map(String::as_str), Some("0.9.77 — The Sound Island"));
        assert!(en.iter().any(|line| line.contains("plays through the system sound theme")));
        assert!(en.iter().any(|line| line.contains("the button feedback")));
        assert!(!en.iter().any(|line| line.contains("صدای")));
        assert_eq!(en.len(), 3);
    }

    #[test]
    fn a_legacy_section_falls_back_to_its_unmarked_bullets_in_english() {
        // 0.9.73 has no `en:` bullets — an English cut still shows its
        // real (unmarked, Persian-era) notes instead of nothing, and the
        // title serves both languages when there is no `|`.
        let en = changelog_notes(FIXTURE, "0.9.72", "0.9.73", En);
        assert_eq!(en.first().map(String::as_str), Some("0.9.73 — انبارِ ابزار"));
        assert!(en
            .iter()
            .any(|line| line.contains("appimagetool lands in SakuraDevInv/tools")));
    }

    #[test]
    fn the_real_bundled_changelog_answers_the_current_version_in_english() {
        // v0.9.77's own section is bilingual — the English cut of THIS
        // build's changelog names the version with an English headline
        // and carries English bullets.
        let notes = changelog_notes(BUNDLED_CHANGELOG, "0.9.76", env!("CARGO_PKG_VERSION"), En);
        assert!(!notes.is_empty());
        assert!(notes[0].starts_with(&format!("{} — ", env!("CARGO_PKG_VERSION"))));
        assert!(notes[0].chars().all(|ch| ch.is_ascii() || !ch.is_alphabetic()));
        assert!(notes.iter().any(|line| line.is_ascii()));
    }

    #[test]
    fn remote_note_lines_filter_by_their_language_markers() {
        let cleaned = vec![
            "fa: فچِ کانفیگ‌ها تمام شد".to_string(),
            "en: The config fetch finished".to_string(),
            "Auto-generated release notes line".to_string(),
        ];
        let fa = lines_for_language(&cleaned, Fa);
        assert_eq!(
            fa,
            vec![
                "فچِ کانفیگ‌ها تمام شد".to_string(),
                "Auto-generated release notes line".to_string(),
            ]
        );
        let en = lines_for_language(&cleaned, En);
        assert_eq!(
            en,
            vec![
                "The config fetch finished".to_string(),
                "Auto-generated release notes line".to_string(),
            ]
        );
    }
}
