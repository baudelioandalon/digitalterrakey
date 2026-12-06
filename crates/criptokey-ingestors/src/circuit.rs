use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorStatus {
    Healthy,
    Degraded,
    CircuitOpen,
}

#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    max_failures: u32,
    cooldown_secs: u64,
    consecutive_failures: u32,
    opened_at_sec: Option<u64>,
}

impl CircuitBreaker {
    pub fn new(max_failures: u32, cooldown_secs: u64) -> Self {
        Self {
            max_failures,
            cooldown_secs,
            consecutive_failures: 0,
            opened_at_sec: None,
        }
    }

    pub fn allow_request(&self, now_sec: u64) -> bool {
        match self.opened_at_sec {
            None => true,
            Some(opened) => now_sec.saturating_sub(opened) >= self.cooldown_secs,
        }
    }

    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.opened_at_sec = None;
    }

    pub fn record_failure(&mut self, now_sec: u64) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= self.max_failures {
            self.opened_at_sec = Some(now_sec);
        }
    }

    pub fn status(&self) -> ConnectorStatus {
        if self.opened_at_sec.is_some() {
            ConnectorStatus::CircuitOpen
        } else if self.consecutive_failures > 0 {
            ConnectorStatus::Degraded
        } else {
            ConnectorStatus::Healthy
        }
    }

    pub fn backoff_secs(&self) -> u64 {
        let exp = 2u64.saturating_pow(self.consecutive_failures.min(5));
        exp.clamp(2, 60)
    }
}
