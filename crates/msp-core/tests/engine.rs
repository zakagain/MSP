use std::time::{Duration, Instant};

use msp_core::{
    Decision, GestureEngine, Key, KeyEvent, Modifiers, Phase, Replacement, Settings, SettingsError,
    WindowId, DEFAULT_THRESHOLD_MS, MAX_THRESHOLD_MS, MIN_THRESHOLD_MS,
};

fn ev(key: Key, phase: Phase, ms: u64) -> KeyEvent {
    KeyEvent {
        key,
        phase,
        now: Duration::from_millis(ms),
        modifiers: Modifiers::NONE,
        foreground: WindowId(1),
        target_injectable: true,
    }
}

#[test]
fn single_tap_then_second_press_299ms_later_replaces() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 140)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 399)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
    assert_eq!(
        Replacement::SENTENCE_END,
        Replacement {
            erase_backspaces: 1,
            insert: ". ",
        }
    );
}

#[test]
fn boundary_at_threshold_arms_instead_of_replacing() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 140)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 400)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 420)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 599)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn other_key_between_taps_cancels() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 40)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Other, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Other, Phase::Up, 120)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 150)),
        Decision::PassThrough
    );
}

#[test]
fn held_space_repeats_pass_and_never_fire() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 150)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 220)),
        Decision::PassThrough
    );
    // A fresh press after release arms a new pair.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 250)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 270)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 300)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn repeats_after_replacement_are_suppressed_until_release() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 50)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 150)),
        Decision::Suppress
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::Suppress
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 250)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 300)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 320)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 350)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn modifiers_prevent_arming_and_triggering() {
    let on = Settings::default();
    let modifiers = [
        Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        },
        Modifiers {
            alt: true,
            ..Modifiers::NONE
        },
        Modifiers {
            shift: true,
            ..Modifiers::NONE
        },
        Modifiers {
            win: true,
            ..Modifiers::NONE
        },
    ];

    assert!(Modifiers::NONE.is_empty());
    for modifier in modifiers {
        assert!(!modifier.is_empty());
        let mut engine = GestureEngine::new();
        let down = KeyEvent {
            modifiers: modifier,
            ..ev(Key::Space, Phase::Down, 0)
        };
        let up = KeyEvent {
            modifiers: modifier,
            ..ev(Key::Space, Phase::Up, 40)
        };
        assert_eq!(engine.on_key(on, down), Decision::PassThrough);
        assert_eq!(engine.on_key(on, up), Decision::PassThrough);
    }

    let modified = Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    };
    let mut engine = GestureEngine::new();
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 20)),
        Decision::PassThrough
    );
    // A modified second tap passes through and clears the armed pair.
    assert_eq!(
        engine.on_key(
            on,
            KeyEvent {
                modifiers: modified,
                ..ev(Key::Space, Phase::Down, 100)
            }
        ),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(
            on,
            KeyEvent {
                modifiers: modified,
                ..ev(Key::Space, Phase::Up, 120)
            }
        ),
        Decision::PassThrough
    );
    // The next unmodified press only arms a new pair; it does not replace.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 220)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 250)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn foreground_change_starts_new_pair() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 20)),
        Decision::PassThrough
    );
    // The second press lands in a different window, so it starts a new pair.
    let other_down = KeyEvent {
        foreground: WindowId(2),
        ..ev(Key::Space, Phase::Down, 100)
    };
    let other_up = KeyEvent {
        foreground: WindowId(2),
        ..ev(Key::Space, Phase::Up, 120)
    };
    assert_eq!(engine.on_key(on, other_down), Decision::PassThrough);
    assert_eq!(engine.on_key(on, other_up), Decision::PassThrough);
    let other_second_down = KeyEvent {
        foreground: WindowId(2),
        ..ev(Key::Space, Phase::Down, 250)
    };
    assert_eq!(
        engine.on_key(on, other_second_down),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn non_injectable_target_never_replaces() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    let non_injectable_down = |ms| KeyEvent {
        target_injectable: false,
        ..ev(Key::Space, Phase::Down, ms)
    };
    let non_injectable_up = |ms| KeyEvent {
        target_injectable: false,
        ..ev(Key::Space, Phase::Up, ms)
    };

    assert_eq!(
        engine.on_key(on, non_injectable_down(0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, non_injectable_up(20)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, non_injectable_down(100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, non_injectable_up(120)),
        Decision::PassThrough
    );
    // A fresh injectable pair on the same window triggers.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 220)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 250)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn disabled_passes_and_resets() {
    let on = Settings::default();
    let off = Settings::new(false, 300).unwrap();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 20)),
        Decision::PassThrough
    );
    // Disabled passes through and clears the armed pair.
    assert_eq!(
        engine.on_key(off, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(off, ev(Key::Space, Phase::Up, 120)),
        Decision::PassThrough
    );
    // Re-enabled: the next press arms a new pair, and the following one replaces.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 220)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 250)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn enabled_mid_hold_does_not_arm() {
    let on = Settings::default();
    let off = Settings::new(false, 300).unwrap();
    let mut engine = GestureEngine::new();

    assert_eq!(
        engine.on_key(off, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    // Enabled while Space is held: the repeat keydown must not arm.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 150)),
        Decision::PassThrough
    );
    // A fresh pair after release triggers.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 220)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 250)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
}

#[test]
fn rapid_five_taps_replace_in_pairs() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();

    // Tap 1: arms.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 0)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 20)),
        Decision::PassThrough
    );
    // Tap 2: replaces.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 50)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 70)),
        Decision::PassThrough
    );
    // Tap 3: arms.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 100)),
        Decision::PassThrough
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 120)),
        Decision::PassThrough
    );
    // Tap 4: replaces.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 150)),
        Decision::Replace(Replacement::SENTENCE_END)
    );
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Up, 170)),
        Decision::PassThrough
    );
    // Tap 5: arms only.
    assert_eq!(
        engine.on_key(on, ev(Key::Space, Phase::Down, 200)),
        Decision::PassThrough
    );
}

#[test]
fn settings_reject_out_of_range_values() {
    assert!(matches!(
        Settings::new(true, 149),
        Err(SettingsError::ThresholdOutOfRange(149))
    ));
    assert!(matches!(
        Settings::new(true, 501),
        Err(SettingsError::ThresholdOutOfRange(501))
    ));
    assert!(Settings::new(true, 150).is_ok());
    assert!(Settings::new(true, 300).is_ok());
    assert!(Settings::new(true, 500).is_ok());
    assert_eq!(Settings::new(true, 150).unwrap().threshold_ms, 150);
    assert_eq!(Settings::new(true, 300).unwrap().threshold_ms, 300);
    assert_eq!(Settings::new(true, 500).unwrap().threshold_ms, 500);

    let defaults = Settings::default();
    assert!(defaults.enabled);
    assert_eq!(defaults.threshold_ms, 300);

    assert_eq!(MIN_THRESHOLD_MS, 150);
    assert_eq!(MAX_THRESHOLD_MS, 500);
    assert_eq!(DEFAULT_THRESHOLD_MS, 300);
}

#[test]
#[ignore = "release-mode benchmark"]
fn hot_path_budget() {
    let on = Settings::default();
    let mut engine = GestureEngine::new();
    let event_count: u64 = 1_000_000;
    let mut ms: u64 = 0;

    let start = Instant::now();
    for i in 0..event_count {
        let phase = if i % 2 == 0 {
            Phase::Down
        } else {
            Phase::Up
        };
        let decision = engine.on_key(on, ev(Key::Space, phase, ms));
        std::hint::black_box(decision);
        ms = ms.wrapping_add(10);
    }
    let elapsed = start.elapsed();

    let avg_ns = elapsed.as_nanos() as f64 / event_count as f64;
    assert!(
        avg_ns < 1_000.0,
        "hot path budget exceeded: {avg_ns:.1} ns per event, budget is 1000 ns"
    );
}
