use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProbeStatus {
    Up,
    Degraded,
    Down,
    Unknown,
}

impl ProbeStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Up => "UP",
            Self::Degraded => "DEGRADED",
            Self::Down => "DOWN",
            Self::Unknown => "UNKNOWN",
        }
    }
    pub fn css(self) -> &'static str {
        match self {
            Self::Up => "ok",
            Self::Degraded => "warn",
            Self::Down => "error",
            Self::Unknown => "muted",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Connected,
    LocalOnly,
    Disconnected,
    Unknown,
}

impl ConnectionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connected => "CONNECTED",
            Self::LocalOnly => "LOCAL ONLY",
            Self::Disconnected => "DISCONNECTED",
            Self::Unknown => "UNKNOWN",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckResult {
    pub kind: String,
    pub success: bool,
    pub latency_ms: Option<u64>,
    pub http_status: Option<u16>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeResult {
    pub provider_id: String,
    pub status: ProbeStatus,
    pub latency_ms: Option<u64>,
    pub checks: Vec<CheckResult>,
    pub completed_at: DateTime<Local>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScanSnapshot {
    pub results: HashMap<String, ProbeResult>,
    pub history: HashMap<String, VecDeque<ProbeStatus>>,
    /// Rolling latency samples (successful RTTs only) used by provider details.
    pub rtt_history: HashMap<String, VecDeque<u64>>,
    pub started_at: Option<DateTime<Local>>,
    pub completed_at: Option<DateTime<Local>>,
    pub is_running: bool,
    pub paused: bool,
    pub last_error: Option<String>,
}

impl Default for ScanSnapshot {
    fn default() -> Self {
        Self {
            results: HashMap::new(),
            history: HashMap::new(),
            rtt_history: HashMap::new(),
            started_at: None,
            completed_at: None,
            is_running: false,
            paused: false,
            last_error: None,
        }
    }
}

impl ScanSnapshot {
    /// Remove samples for scan groups that are currently disabled. This prevents an
    /// old success from being presented as a current measurement after a setting change.
    pub fn retain_enabled(
        &mut self,
        providers: &[crate::model::Provider],
        settings: &crate::model::Settings,
    ) {
        let enabled_ids: std::collections::HashSet<&str> = providers
            .iter()
            .filter(|provider| provider.enabled(settings))
            .map(|provider| provider.id.as_str())
            .collect();
        self.results
            .retain(|id, _| enabled_ids.contains(id.as_str()));
        self.history
            .retain(|id, _| enabled_ids.contains(id.as_str()));
        self.rtt_history
            .retain(|id, _| enabled_ids.contains(id.as_str()));
    }

    /// v0.9.29: drop samples only for targets that no longer EXIST (a
    /// prefix switch removed them). A paused scan group keeps its rows —
    /// the GUI freezes them at the last values and dims the island, so a
    /// pause is a pause, not a wipe.
    pub fn retain_existing(&mut self, providers: &[crate::model::Provider]) {
        let existing_ids: std::collections::HashSet<&str> = providers
            .iter()
            .map(|provider| provider.id.as_str())
            .collect();
        self.results
            .retain(|id, _| existing_ids.contains(id.as_str()));
        self.history
            .retain(|id, _| existing_ids.contains(id.as_str()));
        self.rtt_history
            .retain(|id, _| existing_ids.contains(id.as_str()));
    }

    /// Rolling RTT statistics for one provider: (mean, min, max, samples).
    pub fn rtt_stats(&self, provider_id: &str) -> Option<(u64, u64, u64, usize)> {
        let trail = self.rtt_history.get(provider_id)?;
        if trail.is_empty() {
            return None;
        }
        let sum: u64 = trail.iter().sum();
        let mean = sum / trail.len() as u64;
        Some((
            mean,
            *trail.iter().min()?,
            *trail.iter().max()?,
            trail.len(),
        ))
    }

    pub fn overall_state(&self, providers: &[crate::model::Provider]) -> ConnectionState {
        let mut global = 0usize;
        let mut inside = 0usize;
        let mut global_sampled = false;
        let mut inside_sampled = false;
        for provider in providers {
            if provider.group == crate::model::ProviderGroup::Mirrors {
                continue;
            }
            if let Some(result) = self.results.get(&provider.id) {
                match provider.region {
                    crate::model::Region::Global => global_sampled = true,
                    crate::model::Region::Inside => inside_sampled = true,
                }
                if result.status == ProbeStatus::Up || result.status == ProbeStatus::Degraded {
                    match provider.region {
                        crate::model::Region::Global => global += 1,
                        crate::model::Region::Inside => inside += 1,
                    }
                }
            }
        }
        if global > 0 {
            ConnectionState::Connected
        } else if inside > 0 {
            ConnectionState::LocalOnly
        } else if global_sampled || inside_sampled {
            ConnectionState::Disconnected
        } else {
            ConnectionState::Unknown
        }
    }
}

#[cfg(test)]
mod v0929_tests {
    use super::*;
    use crate::model::provider::default_providers;
    use chrono::Local;

    fn sample_for(id: &str) -> ProbeResult {
        ProbeResult {
            provider_id: id.to_string(),
            status: ProbeStatus::Up,
            latency_ms: Some(12),
            checks: Vec::new(),
            completed_at: Local::now(),
        }
    }

    /// v0.9.29: a paused group keeps its samples (the island freezes and
    /// dims its rows); only targets that no longer exist — a prefix switch
    /// — lose theirs.
    #[test]
    fn retain_existing_keeps_paused_rows_and_drops_removed_targets() {
        let providers = default_providers();
        let kept: Vec<crate::model::Provider> = providers
            .iter()
            .take(2)
            .cloned()
            .collect();
        let removed = providers
            .iter()
            .nth(2)
            .cloned()
            .expect("at least three default providers");
        let mut snapshot = ScanSnapshot::default();
        for provider in &kept {
            snapshot.results.insert(provider.id.clone(), sample_for(&provider.id));
            snapshot.history.entry(provider.id.clone()).or_default().push_back(ProbeStatus::Up);
            snapshot
                .rtt_history
                .entry(provider.id.clone())
                .or_default()
                .push_back(12);
        }
        snapshot.results.insert(removed.id.clone(), sample_for(&removed.id));
        snapshot.history.entry(removed.id.clone()).or_default().push_back(ProbeStatus::Up);

        snapshot.retain_existing(&kept);

        for provider in &kept {
            assert!(snapshot.results.contains_key(&provider.id), "kept {}", provider.id);
            assert!(snapshot.history.contains_key(&provider.id));
            assert!(snapshot.rtt_history.contains_key(&provider.id));
        }
        assert!(!snapshot.results.contains_key(&removed.id), "removed row must go");
        assert!(!snapshot.history.contains_key(&removed.id));
        assert!(!snapshot.rtt_history.contains_key(&removed.id));
    }
}
