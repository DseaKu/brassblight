//! harness.toml

use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub run: Run,
    pub builder: Builder,
    pub director: Role,
    pub logic: Logic,
    pub assets: Assets,
    pub limits: Limits,
    #[serde(default)]
    pub budget: Budget,
}

/// Optional limits. The harness checks them before each cycle.
#[derive(Debug, Deserialize, Default)]
pub struct Budget {
    pub max_usd_per_run: Option<f64>,
    pub max_usd_per_day: Option<f64>,
    pub max_hours_per_run: Option<f64>,
    /// Wait (or stop) when the 5-hour session usage reaches this percent.
    pub max_session_percent: Option<f64>,
    /// Wait (or stop) when the 7-day usage reaches this percent.
    pub max_week_percent: Option<f64>,
    /// "wait" (default): wait for the usage limit to reset. "stop": stop the run.
    #[serde(default)]
    pub on_usage_limit: Option<String>,
}

impl Budget {
    pub fn stop_on_limit(&self) -> bool {
        self.on_usage_limit.as_deref() == Some("stop")
    }
}

#[derive(Debug, Deserialize)]
pub struct Run {
    pub max_cycles: u32,
    pub human_gate_every: u32,
    #[serde(default)]
    pub push: bool,
}

#[derive(Debug, Deserialize)]
pub struct Role {
    pub model: String,
    pub effort: String,
}

#[derive(Debug, Deserialize)]
pub struct Builder {
    pub model: String,
    pub effort: String,
    pub max_retries: u32,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Seeds {
    Mode(String),
    List(Vec<u64>),
}

#[derive(Debug, Deserialize)]
pub struct Logic {
    pub player_agents: u32,
    pub max_turns_per_session: u64,
    pub seeds: Seeds,
    pub player_model: String,
    pub player_effort: String,
    pub lead_model: String,
    pub lead_effort: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // the asset orchestra needs game/render (MVP 4)
pub struct Assets {
    pub artist_agents: u32,
    pub reviewer_agents: u32,
    pub artist_model: String,
    pub artist_effort: String,
    pub reviewer_model: String,
    pub reviewer_effort: String,
    pub lead_model: String,
    pub lead_effort: String,
}

#[derive(Debug, Deserialize)]
pub struct Limits {
    pub max_agent_turns: u64,
    pub stop_after_no_progress: u32,
    #[serde(default = "default_timeout")]
    pub agent_timeout_minutes: u64,
}

fn default_timeout() -> u64 {
    30
}

const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

impl Config {
    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let cfg: Config = toml::from_str(&text).map_err(|e| format!("bad {}: {e}", path.display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<(), String> {
        let efforts = [
            &self.builder.effort,
            &self.director.effort,
            &self.logic.player_effort,
            &self.logic.lead_effort,
            &self.assets.artist_effort,
            &self.assets.reviewer_effort,
            &self.assets.lead_effort,
        ];
        for e in efforts {
            if !EFFORTS.contains(&e.as_str()) {
                return Err(format!("unknown effort '{e}'. Use one of {EFFORTS:?}"));
            }
        }
        if let Seeds::Mode(m) = &self.logic.seeds
            && m != "random"
        {
            return Err(format!("seeds must be \"random\" or a list of numbers, not '{m}'"));
        }
        if let Some(p) = &self.budget.on_usage_limit
            && p != "wait"
            && p != "stop"
        {
            return Err(format!("on_usage_limit must be \"wait\" or \"stop\", not '{p}'"));
        }
        if self.logic.player_agents == 0 || self.run.max_cycles == 0 || self.run.human_gate_every == 0 {
            return Err("player_agents, max_cycles and human_gate_every must be at least 1".into());
        }
        Ok(())
    }

    /// Seeds for the player sessions of one cycle.
    pub fn seeds_for_cycle(&self, cycle: u32) -> Vec<u64> {
        let n = self.logic.player_agents as usize;
        match &self.logic.seeds {
            Seeds::List(list) if !list.is_empty() => (0..n).map(|i| list[i % list.len()]).collect(),
            _ => {
                let base = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0)
                    ^ ((cycle as u64) << 32);
                (0..n as u64).map(|i| (base.wrapping_add(i.wrapping_mul(0x9E37_79B9))) % 1_000_000_007).collect()
            }
        }
    }
}
