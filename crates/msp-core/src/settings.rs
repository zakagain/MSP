use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Smallest allowed double-tap threshold, in milliseconds.
pub const MIN_THRESHOLD_MS: u16 = 150;
/// Largest allowed double-tap threshold, in milliseconds.
pub const MAX_THRESHOLD_MS: u16 = 500;
/// Default double-tap threshold, in milliseconds.
pub const DEFAULT_THRESHOLD_MS: u16 = 300;

/// User settings for MSP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub enabled: bool,
    pub threshold_ms: u16,
}

impl Settings {
    /// Build validated settings. Out-of-range thresholds are rejected, never clamped.
    pub fn new(enabled: bool, threshold_ms: u16) -> Result<Self, SettingsError> {
        if !(MIN_THRESHOLD_MS..=MAX_THRESHOLD_MS).contains(&threshold_ms) {
            return Err(SettingsError::ThresholdOutOfRange(threshold_ms));
        }
        Ok(Self {
            enabled,
            threshold_ms,
        })
    }

    /// The double-tap threshold as a `Duration`.
    pub fn threshold(&self) -> Duration {
        Duration::from_millis(u64::from(self.threshold_ms))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            threshold_ms: DEFAULT_THRESHOLD_MS,
        }
    }
}

/// Errors from validating settings.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error(
        "threshold {0} ms is outside the allowed range {MIN_THRESHOLD_MS}-{MAX_THRESHOLD_MS} ms"
    )]
    ThresholdOutOfRange(u16),
}
