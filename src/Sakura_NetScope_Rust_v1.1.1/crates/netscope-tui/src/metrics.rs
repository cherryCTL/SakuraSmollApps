//! Dashboard metrics — the Rust port of the reference's `prov_metrics`,
//! `cat_summary` and `internet_state`, computed from the shared
//! `ScanSnapshot` history instead of Bash global arrays.
//!
//! These are pure projections over Core state: no probing, no side effects.

use sakura_netscope_core::model::{
    ProbeStatus, Provider, ProviderGroup, Region, ScanSnapshot, Settings, TargetGroup,
};

/// Minimum completed samples before a verdict (the reference's default).
pub const MIN_SAMPLES: usize = 1;

/// Quality ladder, best to worst (the reference's `QUAL_NAMES`).
pub const QUAL_NAMES: [&str; 6] = ["EXCELLENT", "GOOD", "DECENT", "USABLE", "POOR", "AWFUL"];

/// A provider is "reachable" in a cycle when any check answered.
fn reachable(status: &ProbeStatus) -> bool {
    matches!(status, ProbeStatus::Up | ProbeStatus::Degraded)
}

/// Per-provider rolling metrics for one dashboard row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderMetrics {
    pub samples: usize,
    pub ones: usize,
    pub pct: i32,
    /// UP / DOWN / DEGRADED / PENDING / WARMING UP / INACTIVE.
    pub state: &'static str,
    /// Whether the *latest* completed cycle answered.
    pub last_ok: Option<bool>,
    /// The latest cycle's latency, when any check answered.
    pub last_rtt: Option<u64>,
    /// Which check carried the latest latency: `i` ICMP, `h` HTTPS, `d` DNS.
    pub via: char,
}

/// Compute one provider's metrics from the shared snapshot.
pub fn provider_metrics(
    provider: &Provider,
    snapshot: &ScanSnapshot,
    settings: &Settings,
) -> ProviderMetrics {
    let enabled = provider.enabled(settings);
    let history = snapshot.history.get(&provider.id);
    let samples = history.map(|h| h.len()).unwrap_or(0);
    let ones = history
        .map(|h| h.iter().filter(|s| reachable(s)).count())
        .unwrap_or(0);
    let last_ok = history.and_then(|h| h.back()).map(reachable);
    let last_rtt = snapshot
        .rtt_history
        .get(&provider.id)
        .and_then(|q| q.back().copied());

    if !enabled {
        return ProviderMetrics {
            samples,
            ones,
            pct: 0,
            state: "INACTIVE",
            last_ok: Some(false),
            last_rtt: None,
            via: '-',
        };
    }

    // Which check produced the reported latency (the reference's P_VIA).
    let via = snapshot
        .results
        .get(&provider.id)
        .and_then(|result| {
            result
                .checks
                .iter()
                .filter(|check| check.success)
                .min_by_key(|check| check.latency_ms.unwrap_or(u64::MAX))
                .map(|check| match check.kind.as_str() {
                    "icmp" => 'i',
                    "dns" => 'd',
                    _ => 'h',
                })
        })
        .unwrap_or('-');

    if samples == 0 {
        return ProviderMetrics {
            samples,
            ones,
            pct: -1,
            state: "PENDING",
            last_ok: None,
            last_rtt,
            via,
        };
    }

    // Show the current reachability immediately; do not hide the bar during
    // warm-up.
    let mut pct = (ones * 100 / samples) as i32;
    if samples < MIN_SAMPLES {
        return ProviderMetrics {
            samples,
            ones,
            pct,
            state: "WARMING UP",
            last_ok,
            last_rtt,
            via,
        };
    }
    let degraded_now = snapshot
        .results
        .get(&provider.id)
        .and_then(|result| result.latency_ms)
        .is_some_and(|rtt| rtt >= settings.degraded_rtt_ms);
    let state: &'static str = if pct == 0 {
        "DOWN"
    } else if last_ok == Some(false) {
        if pct >= 50 { "DEGRADED" } else { "DOWN" }
    } else if pct < 80 || degraded_now {
        "DEGRADED"
    } else {
        "UP"
    };
    // A current DOWN result must not leave a visibly green bar during an
    // outage.
    if state == "DOWN" {
        pct = 0;
    }
    ProviderMetrics {
        samples,
        ones,
        pct,
        state,
        last_ok,
        last_rtt,
        via,
    }
}

/// Aggregate metrics for one dashboard category (GLOBAL or INSIDE).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategorySummary {
    /// Providers with enough samples to count toward the verdict.
    pub eligible: usize,
    /// Eligible providers whose latest cycle answered.
    pub reachable: usize,
    pub samples: usize,
    pub mean: Option<u64>,
    pub median: Option<u64>,
    pub loss: Option<u32>,
    /// CONNECTED / DEGRADED / DISCONNECTED / UNKNOWN.
    pub status: &'static str,
    pub quality: &'static str,
    pub pct: i32,
}

/// Summarise one region (providers + sites; mirrors never join a category
/// verdict, exactly like the reference).
pub fn category_summary(
    region: Region,
    providers: &[Provider],
    snapshot: &ScanSnapshot,
    settings: &Settings,
) -> CategorySummary {
    summarize(
        |provider| provider.region == region && provider.group != ProviderGroup::Mirrors,
        providers,
        snapshot,
        settings,
    )
}

/// Overall internet verdict across both categories — the reference's
/// `internet_state`, derived from the shared snapshot.
pub fn internet_state(
    providers: &[Provider],
    snapshot: &ScanSnapshot,
    settings: &Settings,
) -> (&'static str, &'static str) {
    let global = category_summary(Region::Global, providers, snapshot, settings);
    let inside = category_summary(Region::Inside, providers, snapshot, settings);
    if global.eligible + inside.eligible == 0 {
        return ("UNKNOWN", "unk");
    }
    if global.reachable > 0 {
        ("CONNECTED", "ok")
    } else if inside.reachable > 0 {
        ("LOCAL ONLY", "warn")
    } else {
        ("DISCONNECTED", "bad")
    }
}

/// v0.9.84: the summary for ONE TARGET GROUP — the dashboard's four preset
/// panels (international/local network/sites) each carry their own verdict
/// now that the TUI reads the shared target catalog. Same aggregation as
/// [`category_summary`] with the provider-group filter added, so a sites
/// panel's quality never mixes in the network rows beside it.
pub fn group_summary(
    group: TargetGroup,
    providers: &[Provider],
    snapshot: &ScanSnapshot,
    settings: &Settings,
) -> CategorySummary {
    summarize(
        |provider| provider.region == group.region() && provider.group == group.provider_group(),
        providers,
        snapshot,
        settings,
    )
}

/// The shared aggregation core of [`category_summary`] and [`group_summary`]
/// — `select` picks the rows that join this verdict.
fn summarize(
    select: impl Fn(&Provider) -> bool,
    providers: &[Provider],
    snapshot: &ScanSnapshot,
    settings: &Settings,
) -> CategorySummary {
    let mut eligible = 0usize;
    let mut reachable_count = 0usize;
    let mut total_samples = 0usize;
    let mut total_ones = 0usize;
    let mut all_rtts: Vec<u64> = Vec::new();

    for provider in providers
        .iter()
        .filter(|p| select(p) && p.enabled(settings))
    {
        let metrics = provider_metrics(provider, snapshot, settings);
        if metrics.samples >= MIN_SAMPLES {
            eligible += 1;
            if metrics.last_ok == Some(true) {
                reachable_count += 1;
            }
        }
        if let Some(history) = snapshot.history.get(&provider.id) {
            total_samples += history.len();
            total_ones += history.iter().filter(|s| reachable(s)).count();
        }
        if let Some(rtts) = snapshot.rtt_history.get(&provider.id) {
            all_rtts.extend(rtts.iter().copied());
        }
    }

    let samples_count = all_rtts.len();
    let mut mean = None;
    let mut median = None;
    if samples_count > 0 {
        let sum: u64 = all_rtts.iter().sum();
        mean = Some(sum / samples_count as u64);
        all_rtts.sort_unstable();
        median = Some(if samples_count % 2 == 1 {
            all_rtts[samples_count / 2]
        } else {
            (all_rtts[samples_count / 2 - 1] + all_rtts[samples_count / 2]) / 2
        });
    }
    let loss =
        (total_samples > 0).then(|| ((total_samples - total_ones) * 100 / total_samples) as u32);

    if eligible == 0 {
        return CategorySummary {
            eligible,
            reachable: reachable_count,
            samples: samples_count,
            mean,
            median,
            loss,
            status: "UNKNOWN",
            quality: "N/A",
            pct: -1,
        };
    }

    let pct = (reachable_count * 100 / eligible) as i32;
    let status: &'static str = if reachable_count == 0 {
        "DISCONNECTED"
    } else if pct >= 60 {
        "CONNECTED"
    } else {
        "DEGRADED"
    };
    if reachable_count == 0 {
        return CategorySummary {
            eligible,
            reachable: reachable_count,
            samples: samples_count,
            mean,
            median,
            loss,
            status,
            quality: "N/A",
            pct,
        };
    }

    // Quality from reachability and mean latency, worst of the two.
    let reach_grade = if pct >= 95 {
        0
    } else if pct >= 85 {
        1
    } else if pct >= 70 {
        2
    } else if pct >= 50 {
        3
    } else if pct >= 25 {
        4
    } else {
        5
    };
    let mean_grade = mean
        .map(|m| {
            if m <= 40 {
                0
            } else if m <= 80 {
                1
            } else if m <= 150 {
                2
            } else if m <= 300 {
                3
            } else if m <= 600 {
                4
            } else {
                5
            }
        })
        .unwrap_or(0);
    let grade = mean_grade.max(reach_grade);

    CategorySummary {
        eligible,
        reachable: reachable_count,
        samples: samples_count,
        mean,
        median,
        loss,
        status,
        quality: QUAL_NAMES[grade],
        pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sakura_netscope_core::model::{
        CheckKind, CheckResult, ProbeResult,
        provider::{Provider, ProviderGroup, Region},
    };
    use std::collections::{HashMap, VecDeque};

    fn provider(region: Region, id: &str) -> Provider {
        Provider::new(
            id,
            id,
            "example.com",
            &[CheckKind::Https],
            "",
            region,
            ProviderGroup::Providers,
        )
    }

    fn snapshot_with(statuses: &[(&str, ProbeStatus)], rtts: &[(&str, u64)]) -> ScanSnapshot {
        let mut history: HashMap<String, VecDeque<ProbeStatus>> = HashMap::new();
        for (id, status) in statuses {
            history.entry((*id).into()).or_default().push_back(*status);
        }
        let mut rtt_history: HashMap<String, VecDeque<u64>> = HashMap::new();
        for (id, rtt) in rtts {
            rtt_history.entry((*id).into()).or_default().push_back(*rtt);
        }
        let mut results: HashMap<String, ProbeResult> = HashMap::new();
        for (id, status) in statuses {
            let latency = rtts.iter().find(|(rid, _)| rid == id).map(|(_, rtt)| *rtt);
            results.insert(
                (*id).into(),
                ProbeResult {
                    provider_id: (*id).into(),
                    status: *status,
                    latency_ms: latency,
                    checks: vec![CheckResult {
                        kind: "https".into(),
                        success: *status != ProbeStatus::Down,
                        latency_ms: latency,
                        http_status: None,
                        error: None,
                    }],
                    completed_at: chrono::Local::now(),
                },
            );
        }
        ScanSnapshot {
            results,
            history,
            rtt_history,
            started_at: None,
            completed_at: None,
            is_running: false,
            paused: false,
            last_error: None,
        }
    }

    #[test]
    fn pending_when_no_samples() {
        let settings = Settings::default();
        let snapshot = ScanSnapshot::default();
        let metrics = provider_metrics(&provider(Region::Global, "g1"), &snapshot, &settings);
        assert_eq!(metrics.state, "PENDING");
        assert_eq!(metrics.pct, -1);
    }

    #[test]
    fn down_provider_shows_zero_bar() {
        let settings = Settings::default();
        let snapshot = snapshot_with(&[("g1", ProbeStatus::Down)], &[]);
        let metrics = provider_metrics(&provider(Region::Global, "g1"), &snapshot, &settings);
        assert_eq!(metrics.state, "DOWN");
        assert_eq!(metrics.pct, 0);
    }

    #[test]
    fn up_provider_reports_pct_and_via() {
        let settings = Settings::default();
        let snapshot = snapshot_with(&[("g1", ProbeStatus::Up)], &[("g1", 42)]);
        let metrics = provider_metrics(&provider(Region::Global, "g1"), &snapshot, &settings);
        assert_eq!(metrics.state, "UP");
        assert_eq!(metrics.pct, 100);
        assert_eq!(metrics.via, 'h');
    }

    #[test]
    fn category_verdicts_follow_the_reference_thresholds() {
        let settings = Settings::default();
        let providers = vec![
            provider(Region::Global, "g1"),
            provider(Region::Global, "g2"),
            provider(Region::Inside, "i1"),
        ];
        // Both global targets answered → CONNECTED.
        let snapshot = snapshot_with(
            &[
                ("g1", ProbeStatus::Up),
                ("g2", ProbeStatus::Up),
                ("i1", ProbeStatus::Down),
            ],
            &[("g1", 30), ("g2", 50)],
        );
        let global = category_summary(Region::Global, &providers, &snapshot, &settings);
        assert_eq!(global.status, "CONNECTED");
        assert_eq!(global.pct, 100);
        // Only the inside target answered → LOCAL ONLY overall.
        assert_eq!(
            internet_state(&providers, &snapshot, &settings).0,
            "CONNECTED"
        );
        let local_only = snapshot_with(
            &[("g1", ProbeStatus::Down), ("i1", ProbeStatus::Up)],
            &[("i1", 60)],
        );
        assert_eq!(
            internet_state(&providers, &local_only, &settings).0,
            "LOCAL ONLY"
        );
        let offline = snapshot_with(&[("g1", ProbeStatus::Down), ("i1", ProbeStatus::Down)], &[]);
        assert_eq!(
            internet_state(&providers, &offline, &settings).0,
            "DISCONNECTED"
        );
    }

    #[test]
    fn mirrors_never_join_a_category_verdict() {
        let settings = Settings::default();
        let mirror = Provider::new(
            "m1",
            "Mirror",
            "mirror.example",
            &[CheckKind::Https],
            "",
            Region::Global,
            ProviderGroup::Mirrors,
        );
        let snapshot = snapshot_with(&[("m1", ProbeStatus::Up)], &[]);
        let summary = category_summary(Region::Global, &[mirror], &snapshot, &settings);
        assert_eq!(summary.status, "UNKNOWN");
        assert_eq!(summary.eligible, 0);
    }
}
