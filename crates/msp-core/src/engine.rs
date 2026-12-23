use std::time::Duration;

use crate::Settings;

/// Identifier for the foreground window. Used only for the active pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// Modifier keys held during a key event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    /// No modifier is held.
    pub const NONE: Self = Self {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
    };

    /// True when no modifier is held.
    pub fn is_empty(&self) -> bool {
        !(self.ctrl || self.alt || self.shift || self.win)
    }
}

/// Key kind the engine cares about. It never sees characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Space,
    Other,
}

/// Key phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Down,
    Up,
}

/// One key event, already decoded and filtered by the platform adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub phase: Phase,
    pub now: Duration,
    pub modifiers: Modifiers,
    pub foreground: WindowId,
    pub target_injectable: bool,
}

/// What MSP must do in place of the second Space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Replacement {
    pub erase_backspaces: u8,
    pub insert: &'static str,
}

impl Replacement {
    /// One Backspace, then a period and a space.
    pub const SENTENCE_END: Self = Self {
        erase_backspaces: 1,
        insert: ". ",
    };
}

/// What the hook must do with the event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    PassThrough,
    Suppress,
    Replace(Replacement),
}

/// Pure gesture state machine. See spec §3.1.
#[derive(Debug, Default)]
pub struct GestureEngine {
    /// First tap of a possible pair: its time and foreground window.
    armed: Option<(Duration, WindowId)>,
    /// True while the Space key is physically held.
    space_down: bool,
    /// True while repeats of a replaced press must be swallowed.
    swallow_repeats: bool,
}

impl GestureEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_key(&mut self, settings: Settings, event: KeyEvent) -> Decision {
        // Transition 1: disabled resets the pair and swallow flag, but still
        // tracks the physical Space key so enabling mid-hold cannot arm.
        if !settings.enabled {
            self.armed = None;
            self.swallow_repeats = false;
            if event.key == Key::Space {
                self.space_down = event.phase == Phase::Down;
            }
            return Decision::PassThrough;
        }

        match event.key {
            Key::Other => {
                // Transition 2: any other key down cancels an armed pair.
                if event.phase == Phase::Down {
                    self.armed = None;
                }
                Decision::PassThrough
            }
            Key::Space => match event.phase {
                Phase::Up => {
                    // Transition 3: release clears hold state, keeps the pair.
                    self.space_down = false;
                    self.swallow_repeats = false;
                    Decision::PassThrough
                }
                Phase::Down => {
                    if self.space_down {
                        // Transition 4: auto-repeat while Space is held.
                        if self.swallow_repeats {
                            return Decision::Suppress;
                        }
                        self.armed = None;
                        return Decision::PassThrough;
                    }

                    // Fresh Space down.
                    self.space_down = true;

                    // Transition 5: modified or non-injectable never arms.
                    if !event.modifiers.is_empty() || !event.target_injectable {
                        self.armed = None;
                        self.swallow_repeats = false;
                        return Decision::PassThrough;
                    }

                    // Transition 6: same window and inside the threshold replaces.
                    if let Some((first_at, window)) = self.armed {
                        if window == event.foreground
                            && event.now.saturating_sub(first_at) < settings.threshold()
                        {
                            self.armed = None;
                            self.swallow_repeats = true;
                            return Decision::Replace(Replacement::SENTENCE_END);
                        }
                    }

                    self.armed = Some((event.now, event.foreground));
                    self.swallow_repeats = false;
                    Decision::PassThrough
                }
            },
        }
    }
}
