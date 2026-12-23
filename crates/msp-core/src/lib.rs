//! Pure, deterministic core for MSP: gesture state machine and settings.

mod engine;
mod settings;

pub use engine::{Decision, GestureEngine, Key, KeyEvent, Modifiers, Phase, Replacement, WindowId};
pub use settings::{
    DEFAULT_THRESHOLD_MS, MAX_THRESHOLD_MS, MIN_THRESHOLD_MS, Settings, SettingsError,
};
