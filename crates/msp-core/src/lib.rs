//! Pure, deterministic core for MSP: gesture state machine, settings, and settings store.

mod engine;
mod settings;
mod store;

pub use engine::{Decision, GestureEngine, Key, KeyEvent, Modifiers, Phase, Replacement, WindowId};
pub use settings::{
    DEFAULT_THRESHOLD_MS, MAX_THRESHOLD_MS, MIN_THRESHOLD_MS, Settings, SettingsError,
};
pub use store::{SettingsStore, StoreError};
