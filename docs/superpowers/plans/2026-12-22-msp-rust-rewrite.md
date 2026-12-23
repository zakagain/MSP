# MSP Native Rust Rewrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> **Progress log:** Read `docs/superpowers/plans/2026-12-22-msp-rust-rewrite-progress.md` before you start. After every step, append one entry to that log and tick the step checkbox here. Commit the log entry with the step.

**Goal:** Replace the AutoHotkey script and static page with a native Tauri 2 Windows app whose Rust backend detects double-tap Space and whose React/TypeScript frontend provides the settings window and a prerendered marketing site.

**Architecture:** `msp-core` is a pure, deterministic gesture state machine and settings store. `msp-windows` adapts it to a `WH_KEYBOARD_LL` hook and synchronous, ordered `SendInput` batches built on the stack. `msp-app` is the Tauri host: a port-driven `AppService`, thin IPC commands, a single `DesktopShell` owning tray/window/status publication, autostart, and window lifecycle. The pnpm workspace holds the desktop React UI and the prerendered React site; both share brand tokens. GitHub Actions builds, tests, deploys the site, and drafts releases.

**Tech Stack:** Rust 2024 (MSVC), Tauri 2.13, `windows-sys` 0.101, React 19.3, TypeScript 7.1, Vite 8.4, Vitest, pnpm 10, Node 24, GitHub Actions, NSIS.

**Spec:** `docs/superpowers/specs/2026-12-22-msp-rust-rewrite-design.md`

## Global Constraints

- Target Windows 10 build 1809+ and Windows 11, x86_64, MSVC only. Do not add macOS/Linux builds.
- Rust edition 2024, minimum Rust 1.85 (`windows-sys` floor), stable toolchain. Tauri/Tauri CLI `2.13.x`; `windows-sys = "0.101"`; React `>=19.3`; Vite `>=8.4`; TypeScript `>=7.1`; Node 24 LTS; pnpm 10. Commit `Cargo.lock` and `pnpm-lock.yaml`.
- All crates and JS packages are `private`/`publish = false`. `LICENSE.md` is unchanged.
- Defaults and limits: enabled `true`, threshold `300 ms`, allowed `150–500 ms`, step `25 ms`, match condition strictly `elapsed < threshold`.
- Replacement is exactly one Backspace plus Unicode `. `, sent as one six-event `SendInput` batch. All injected events carry tag `0x4D5350`.
- App identity: id `com.zakagain.msp`, product `MSP`, version `0.2.0`, window label `main`. Tray ids: `open`, `enabled`, `quit`. IPC event: `msp-status`.
- IPC status fields are camelCase: `enabled`, `thresholdMs`, `launchAtLogin`, `hook` (`{state:"running"}` or `{state:"failed",message}`), `version`.
- Site: domain `msp.zakariyakhalid.dpdns.org`, download `https://github.com/zakagain/MSP/releases/latest/download/MSP-Setup.exe`, GitHub `https://github.com/zakagain/MSP`. No analytics or cookies.
- Desktop app: no network requests, no remote assets, no keystroke storage/logging. Core sees only `Space`/`Other`, never characters.
- No `unsafe` outside `crates/msp-windows`. Every `unsafe` call gets a comment naming its safety invariant.
- Hook callback must not allocate, lock, log, perform file/network I/O, or wait on another thread. Mutexes are forbidden on that path; use `Arc<RuntimeSettings>` atomics. Replacement is one synchronous six-event `SendInput` batch built in a stack array; this ordering is required, not optional.
- Latency budgets on the reference Windows machine: hook decision work ≤ 0.1 ms p95; second key-down to `SendInput` return ≤ 5 ms p95. Core engine benchmark averages < 1 µs per event in release mode. Task 12 measures and records these.
- Desktop CSP must allow Tauri IPC: `default-src 'self'; connect-src 'self' ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'`.
- Commands run from the repository root unless a step says otherwise.

## Progress Log

`docs/superpowers/plans/2026-12-22-msp-rust-rewrite-progress.md` is a small markdown log that agents share across sessions.

- Before any work: read the log's `Current state`, then the one plan step it names as next.
- After every plan step, before you move to the next step: append one entry to `Completed steps` in the log and tick the step checkbox in this plan.
- Commit the log entry and the checkbox with the step's own commit. If a step has no commit, commit the log entry with the next step's commit.
- Log entry format: heading `### YYYY-MM-DD — Task N, Step M — done`, then **Changed**, **Files**, **Checks**, **Next**. Five lines maximum.
- Update `Current state` to show the next unchecked step. Never edit or delete older entries.
- If a step fails or is skipped, add the entry anyway and say so in **Checks**.
- When the user asks for the next step, do not start work. Read `Current state` in the log, then reply with only the short summary defined in the log's `When the user asks for the next step` section.

## Review Focus

- A held Space or auto-repeat around a replaced tap must never fire or leave a stale pair armed. Task 1 tests repeats before and after replacement.
- Modified Space (`Ctrl`, `Alt`, `Shift`, `Win`) and MSP's own injected events must pass through untouched and never recurse. Task 1 tests modifiers; Task 3 tests injected flags and input tags.
- A window switch or an elevated foreground app between taps must not delete a space in the wrong window or lose a key. Task 1 tests window mismatch and non-injectable targets; Task 4 tests eligibility truth tables; Task 12 checks an elevated app on Windows.
- Corrupt, out-of-range, or unwritable settings and autostart failures must keep MSP running with truthful state. Task 2 tests recovery and failed writes; Task 5 tests service error paths.
- Hidden login launch, a second launch, and closing the window must leave one reachable instance and one hook. Task 5 tests launch visibility and lifecycle helpers; Task 12 verifies tray behavior on Windows.

---

## File Structure

```text
Cargo.toml, rust-toolchain.toml, .gitignore
crates/msp-core/
  Cargo.toml
  src/lib.rs, settings.rs, engine.rs, store.rs
  tests/engine.rs, tests/store.rs
crates/msp-windows/
  Cargo.toml
  src/lib.rs, translate.rs, inject.rs, foreground.rs, runtime.rs, hook.rs, controller.rs
apps/desktop/
  package.json, index.html, tsconfig.json, vite.config.ts, vitest.config.ts
  src/main.tsx, App.tsx, styles.css
  src/lib/ipc.ts, contract.ts
  src/hooks/useAppStatus.ts
  src/components/AppHeader.tsx, SettingSwitch.tsx, ThresholdSlider.tsx, TryItField.tsx, Notice.tsx
  src/App.test.tsx, src/lib/ipc.test.ts, src/test/setup.ts
  src-tauri/Cargo.toml, build.rs, tauri.conf.json, capabilities/default.json, icons/*
  src-tauri/src/main.rs, lib.rs, service.rs, runtime.rs, commands.rs, shell.rs, window.rs
apps/site/
  package.json, index.html, tsconfig.json, vite.config.ts, vitest.config.ts
  scripts/prerender.mjs
  public/CNAME, public/favicon.svg
  src/entry-client.tsx, entry-server.tsx, App.tsx, content.ts
  src/sections/SiteHeader.tsx, Hero.tsx, HowItWorks.tsx, Gestures.tsx, Download.tsx, SiteFooter.tsx
  src/components/Disclosure.tsx
  src/demo/demoMachine.ts, timeline.ts, useTypingDemo.ts, TypingDemo.tsx
  src/hero/heroField.ts, HeroField.tsx, HeroTitle.tsx
  src/hooks/useReveal.ts
  src/styles/base.css, sections.css, demo.css, hero.css
  src/App.ssr.test.tsx, src/App.test.tsx, src/demo/demoMachine.test.ts, src/hero/heroField.test.ts
packages/brand/package.json, tokens.css
.github/workflows/ci.yml, release.yml, deploy-site.yml
README.md, docs/superpowers/specs/..., docs/superpowers/plans/... (including the progress log `docs/superpowers/plans/2026-12-22-msp-rust-rewrite-progress.md`)
```

Each directory has one responsibility. Rust system code never lives in the desktop UI; site geometry and demo timing are pure modules outside React components.

---

### Task 1: Workspace and pure gesture engine

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `crates/msp-core/Cargo.toml`, `crates/msp-core/src/lib.rs`, `crates/msp-core/src/settings.rs`, `crates/msp-core/src/engine.rs`, `crates/msp-core/tests/engine.rs`

**Interfaces:**
- Consumes: nothing.
- Produces in `msp_core`:
  - Constants `MIN_THRESHOLD_MS: u16 = 150`, `MAX_THRESHOLD_MS: u16 = 500`, `DEFAULT_THRESHOLD_MS: u16 = 300`.
  - `Settings { pub enabled: bool, pub threshold_ms: u16 }`, `Default` = `(true, 300)`, `Settings::new(enabled, threshold_ms) -> Result<Settings, SettingsError>`, `Settings::threshold(&self) -> Duration`.
  - `SettingsError::ThresholdOutOfRange(u16)` (`thiserror::Error`).
  - `WindowId(pub u64)`; `Modifiers { pub ctrl: bool, pub alt: bool, pub shift: bool, pub win: bool }` with `NONE` and `is_empty()`.
  - `Key::{Space, Other}`, `Phase::{Down, Up}`.
  - `KeyEvent { pub key: Key, pub phase: Phase, pub now: Duration, pub modifiers: Modifiers, pub foreground: WindowId, pub target_injectable: bool }`.
  - `Replacement { pub erase_backspaces: u8, pub insert: &'static str }` with `Replacement::SENTENCE_END = { 1, ". " }`.
  - `Decision::{PassThrough, Suppress, Replace(Replacement)}`.
  - `GestureEngine::new()`, `GestureEngine::on_key(&mut self, settings: Settings, event: KeyEvent) -> Decision`.

- [x] **Step 1: Write failing engine and settings tests**

Create `tests/engine.rs` with a helper `ev(key, phase, ms)` returning an unmodified, injectable event in `WindowId(1)`, and `ON = Settings::default()`. Assert exactly these behaviors:

```rust
// single tap then second press 299 ms later (first at 100, second at 399)
assert_eq!(engine.on_key(ON, ev(Key::Space, Phase::Down, 100)), Decision::PassThrough);
assert_eq!(engine.on_key(ON, ev(Key::Space, Phase::Up, 140)), Decision::PassThrough);
assert_eq!(
    engine.on_key(ON, ev(Key::Space, Phase::Down, 399)),
    Decision::Replace(Replacement::SENTENCE_END)
);
// Replacement::SENTENCE_END == Replacement { erase_backspaces: 1, insert: ". " }
```

Add tests named and asserted as follows:

- `boundary_at_threshold_arms_instead_of_replacing`: press at 100, release, press at 400 returns `PassThrough`; release and press at 599 returns `Replace(SENTENCE_END)`.
- `other_key_between_taps_cancels`: Space down/up, `Other` down/up, Space down at +150 ms returns `PassThrough`.
- `held_space_repeats_pass_and_never_fire`: down 100 → Pass, repeat down 150 → Pass, repeat down 200 → Pass, up 220 → Pass; fresh down 250 → Pass (arms a new pair), up 270 → Pass, fresh down 300 → Replace.
- `repeats_after_replacement_are_suppressed_until_release`: down 0 Pass, up 50 Pass, down 100 → Replace, down 150 → Suppress, down 200 → Suppress, up 250 Pass, down 300 Pass, up 320 Pass, down 350 → Replace.
- `modifiers_prevent_arming_and_triggering`: each of ctrl/alt/shift/win alone on Space down returns `PassThrough`; a modified second tap passes through, clears the pair, and a following unmodified tap does not replace until a fresh pair is formed.
- `foreground_change_starts_new_pair`: Space in `WindowId(1)` at 0, release, Space in `WindowId(2)` at 100 → Pass; release, Space in `WindowId(2)` at 250 → Replace.
- `non_injectable_target_never_replaces`: both presses with `target_injectable: false` return `PassThrough`; a fresh injectable pair on the same window triggers.
- `disabled_passes_and_resets`: an armed pair followed by a disabled press passes and clears; after re-enabling, the next press arms a new pair.
- `enabled_mid_hold_does_not_arm`: Space down while disabled, enable, repeat keydown → Pass, release, then a fresh pair triggers.
- `rapid_five_taps_replace_in_pairs`: pass, replace, pass, replace, pass for five down/up tap pairs.
- `settings_reject_out_of_range_values`: `Settings::new(true, 149)` and `(true, 501)` are `Err(ThresholdOutOfRange(_))`; 150, 300, 500 succeed; `Settings::default()` is enabled with threshold 300.
- `hot_path_budget` (marked `#[ignore = "release-mode benchmark"]`): run 1,000,000 alternating synthetic taps through one engine with a synthetic clock and assert the average is `< 1 µs` per event; the ignored test is run with `--release` in Step 4 and Task 12.

- [x] **Step 2: Run tests to verify failure**

Run: `cargo test -p msp-core`
Expected: FAIL because the workspace/crate and engine do not exist yet.

- [x] **Step 3: Implement workspace, settings, and engine**

Root `Cargo.toml`: workspace resolver `"3"`, members `["crates/msp-core"]`, workspace package edition `2024`, rust-version `"1.85"`, version `"0.2.0"`. `rust-toolchain.toml` selects `stable` with `rustfmt` and `clippy`. `.gitignore` covers `/target`, `node_modules`, `dist`, `dist-ssr`, `.DS_Store`, and `*.log`.

`msp-core` has only `serde`, `serde_json`, `thiserror`; no Windows or async dependencies. Implement the engine with private fields: armed pair `Option<(Instant-like Duration, WindowId)>`, `space_down: bool`, and `swallow_repeats: bool`. Follow transitions 1–6 in spec §3.1 exactly; check physical-down/repeat handling before modifiers/target checks, and compute elapsed with `saturating_sub` against `settings.threshold()`.

- [x] **Step 4: Run tests and lints**

Run: `cargo test -p msp-core && cargo test -p msp-core --release hot_path_budget -- --ignored --nocapture && cargo clippy -p msp-core --all-targets -- -D warnings`
Expected: all engine/settings tests PASS; benchmark prints an average below 1 µs; clippy exits 0 with no warnings.

- [x] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock rust-toolchain.toml .gitignore crates/msp-core
git commit -m "add pure gesture engine and core settings"
```

---

### Task 2: Durable settings store

**Files:**
- Modify: `crates/msp-core/Cargo.toml`, `crates/msp-core/src/lib.rs`, `crates/msp-core/src/settings.rs`
- Create: `crates/msp-core/src/store.rs`, `crates/msp-core/tests/store.rs`

**Interfaces:**
- Consumes: `Settings`, `Settings::new`, `SettingsError`, `Settings::default`.
- Produces:
  - `SettingsStore::load(path: PathBuf) -> Self` (never fails; missing/corrupt/out-of-range → defaults, no file created).
  - `SettingsStore::path(&self) -> &Path`; `get(&self) -> Settings`.
  - `SettingsStore::set_enabled(&mut self, enabled: bool) -> Result<Settings, StoreError>`.
  - `SettingsStore::set_threshold_ms(&mut self, ms: u16) -> Result<Settings, StoreError>`.
  - `StoreError::{Invalid(#[from] SettingsError), Io(#[from] std::io::Error), Format(#[from] serde_json::Error)}`.

- [x] **Step 1: Write failing store tests**

Create `tests/store.rs` using `tempfile::tempdir()`. Cover these tests:

- `missing_file_loads_defaults_without_creating_it`: `load` returns defaults and `!path.exists()`.
- `enabled_change_round_trips_as_camel_case_json`: `set_enabled(false)` returns settings with `enabled == false`; reload equals it; parsed JSON has `"thresholdMs": 300` and `"enabled": false`.
- `threshold_change_persists_and_validates`: 450 persists and reloads; 149 and 501 return `StoreError::Invalid(_)` and leave settings and file unchanged.
- `corrupt_json_falls_back_to_defaults`: write `{not json`, load gives defaults; a later `set_enabled(false)` rewrites valid JSON and leaves no `settings.json.tmp`.
- `out_of_range_file_falls_back_to_defaults`: write `{"enabled":false,"thresholdMs":999}`, load gives defaults.
- `failed_write_leaves_memory_and_disk_unchanged`: create a regular file `blocker`, load `blocker/settings.json`, call `set_enabled(false)` → `Err(StoreError::Io(_))`, `get()` stays default, `blocker` is still a file.

- [x] **Step 2: Run tests to verify failure**

Run: `cargo test -p msp-core --test store`
Expected: FAIL because `SettingsStore` does not exist.

- [ ] **Step 3: Implement store**

Derive `Serialize, Deserialize` on `Settings` with `#[serde(rename_all = "camelCase")]`; keep unknown fields accepted. `load` reads and parses, then validates through `Settings::new`, falling back to `Settings::default()` on any error. Saves: create parent directories, write pretty JSON plus newline to `<path>.tmp` with `sync_all`, replace `<path>` using `std::fs::rename` (verify replacement works on Windows in the test), then update `self.settings`. Remove the temp file best-effort on failure. `set_threshold_ms` validates before writing.

- [ ] **Step 4: Run tests**

Run: `cargo test -p msp-core && cargo clippy -p msp-core --all-targets -- -D warnings`
Expected: PASS, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/msp-core
git commit -m "persist MSP settings atomically"
```

---

### Task 3: Windows translation and replacement input batch

**Files:**
- Modify: `Cargo.toml` (add `crates/msp-windows`)
- Create: `crates/msp-windows/Cargo.toml`, `crates/msp-windows/src/lib.rs`, `crates/msp-windows/src/translate.rs`, `crates/msp-windows/src/inject.rs`

**Interfaces:**
- Consumes: `msp_core::{Key, Phase, Modifiers, Replacement}`.
- Produces (crate-visible, re-exported only as needed by Task 4):
  - `MSP_INPUT_TAG: usize = 0x004D_5350`.
  - `decode_key(msg: u32, kb: &KBDLLHOOKSTRUCT) -> Option<(Key, Phase)>`: `None` for injected events or non-key messages.
  - `modifiers_from(is_down: impl Fn(i32) -> bool) -> Modifiers`, `current_modifiers() -> Modifiers`.
  - `build_inputs(replacement: Replacement) -> Result<[INPUT; 6], InjectError>` (fixed-size stack array; no heap allocation).
  - `send_inputs(inputs: &[INPUT; 6]) -> Result<(), InjectError>`; retries any unsent suffix once. `InjectError::{UnsupportedReplacement, Blocked { sent: usize, expected: usize }}` implements `Display + Error` and owns no heap data.
  - `translate_vk(vk: u32) -> Key` (Space only for `VK_SPACE`, otherwise `Other`).

- [ ] **Step 1: Write failing unit tests**

In `translate.rs` and `inject.rs` `#[cfg(test)]` modules, use `windows_sys::Win32::UI::Input::KeyboardAndMouse` and `Win32::UI::WindowsAndMessaging::{KBDLLHOOKSTRUCT, WM_KEYDOWN, ...}`. Assert:

```rust
let mut kb = zeroed::<KBDLLHOOKSTRUCT>();
kb.vkCode = VK_SPACE as u32;
assert_eq!(decode_key(WM_KEYDOWN, &kb), Some((Key::Space, Phase::Down)));
kb.flags = LLKHF_INJECTED as u32;
assert_eq!(decode_key(WM_KEYDOWN, &kb), None);
kb.flags = (LLKHF_INJECTED | LLKHF_LOWER_IL_INJECTED) as u32;
assert_eq!(decode_key(WM_KEYDOWN, &kb), None);
```

Additional tests:

- `decodes_space_and_other_key_messages`: `WM_KEYDOWN`/`WM_SYSKEYDOWN` → Down; `WM_KEYUP`/`WM_SYSKEYUP` → Up; `vkCode == VK_SPACE` → Space; `VK_BACK` → Other; unrelated message → None.
- `modifiers_map_every_side`: closure returns down only for each of `VK_CONTROL`, `VK_MENU`, `VK_SHIFT`, `VK_LWIN`, `VK_RWIN`; assert each resulting `Modifiers` field. `modifiers_from(|_| false)` equals `Modifiers::NONE`.
- `replacement_is_one_batch_with_expected_fields`: `build_inputs(Replacement::SENTENCE_END)` succeeds as a six-element array. Assert indexes 0 and 1 use `VK_BACK`, flags `0` then `KEYEVENTF_KEYUP`; index 2 and 3 use `wVk == 0`, `wScan == '.' as u16`, flags `KEYEVENTF_UNICODE` and `KEYEVENTF_UNICODE | KEYEVENTF_KEYUP`; index 4 and 5 are the same for `' '`. Every `INPUT` has `ki.dwExtraInfo == MSP_INPUT_TAG` and `type == INPUT_KEYBOARD`.
- `non_sentence_replacement_is_rejected`: `Replacement { erase_backspaces: 1, insert: "x" }` returns `InjectError::UnsupportedReplacement`. Only `Replacement::SENTENCE_END` is accepted by `build_inputs`.
- `send_inputs_reports_blocked_without_allocating`: factor the suffix loop into `send_batch(inputs, send_once: impl FnMut(&[INPUT]) -> usize) -> Result<(), InjectError>`; assert one retry of the unsent suffix on a `2, 0` result yields `Blocked { sent: 4, expected: 6 }`, and a `2, 4` result yields `Ok(())`.

- [ ] **Step 2: Run tests to verify failure**

Run on Windows: `cargo test -p msp-windows`
Expected: FAIL because the crate does not exist.

- [ ] **Step 3: Implement**

`windows-sys = "0.101"` features: `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_LibraryLoader`, `Win32_System_Threading`, `Win32_Security`. `translate.rs`: match key messages, filter flags via bitmask, map VK. `current_modifiers()` calls `GetAsyncKeyState(vk) < 0` only for Ctrl, Alt, Shift, LWin, RWin. `inject.rs`: reject anything except `Replacement::SENTENCE_END`; fill a fixed `[INPUT; 6]` initialized with `zeroed`; Backspace down/up plus Unicode `.` down/up and space down/up, tagging every event. `send_batch` loops at most twice, advancing over successfully inserted prefix events; `send_inputs` passes `SendInput(remaining.len(), ptr, size_of::<INPUT>() as i32)` as the sender. No `Vec`, `String`, or formatting on the send path. `#![cfg(windows)]` is not used; the crate is simply built on Windows only.

- [ ] **Step 4: Run tests**

Run on Windows: `cargo test -p msp-windows && cargo clippy -p msp-windows --all-targets -- -D warnings`
Expected: PASS, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock crates/msp-windows
git commit -m "add Windows key translation and input batch builder"
```

---

### Task 4: Hook controller, foreground safety, and synchronous injection

**Files:**
- Create: `crates/msp-windows/src/foreground.rs`, `runtime.rs`, `hook.rs`, `controller.rs`, `tests/controller.rs`
- Modify: `crates/msp-windows/src/lib.rs`, `Cargo.toml` (add `serde` with derive)

**Interfaces:**
- Consumes: `decode_key`, `modifiers_from`, `current_modifiers`, `build_inputs`, `send_inputs`, `GestureEngine`, `Settings`, `Replacement`, `Decision`.
- Produces:
  - `RuntimeSettings::new(initial: Settings) -> Arc<RuntimeSettings>`, `apply(&self, settings: Settings)`, `snapshot(&self) -> Settings` (atomics only).
  - `HookStatus::{Running, Degraded { message: String }, Failed { message: String }}` with `#[serde(tag = "state", rename_all = "camelCase")]`; degraded message is `Windows blocked the replacement. The active app may be protected.`
  - `HookError::{Install(String), Timeout}` (`thiserror::Error`).
  - `HookController::start(runtime: Arc<RuntimeSettings>) -> Result<HookController, HookError>`, `status(&self) -> HookStatus`, `shutdown(self)`.
  - `foreground::injection_allowed(self_elevated: bool, target_elevation: Result<bool, ()>) -> bool`.
  - `pub(crate) enum HookOutcome { PassThrough, Suppress }`; `pub(crate) struct HookProcessor` with `new(runtime, origin, inject_failed) -> Self` and `process(&mut self, msg: u32, kb: &KBDLLHOOKSTRUCT, now: Duration) -> HookOutcome` (test seam; owns engine, foreground cache, elevation flag, injection-failure flag).

- [ ] **Step 1: Write failing tests**

Unit tests in `foreground.rs`, `runtime.rs`, and `hook.rs`:

- `eligibility_truth_table`: `injection_allowed(false, Ok(false)) == true`; `(false, Ok(true)) == false`; `(true, Ok(true)) == true`; `(true, Ok(false)) == true`; `(false, Err(())) == false`; `(true, Err(())) == false`.
- `runtime_settings_are_visible_immediately`: apply `Settings { enabled: false, threshold_ms: 425 }` to a snapshot; assert snapshot equals it; apply default and assert again.
- `hook_status_serializes_contract`: `{"state":"running"}`, `{"state":"degraded","message":"..."}`, and `{"state":"failed","message":"boom"}`.
- `processor_rejects_injected_events_and_honors_disabled`: `HookProcessor::process` with `LLKHF_INJECTED` flags returns `PassThrough` without touching the engine; disabled runtime returns `PassThrough` for two synthetic Space taps.

Interactive tests, both marked `#[ignore = "requires an interactive Windows desktop session"]`:

- `tests/controller.rs` (uses only public crate API):
  ```rust
  let runtime = RuntimeSettings::new(Settings::default());
  let controller = HookController::start(runtime).expect("hook installs");
  assert_eq!(controller.status(), HookStatus::Running);
  controller.shutdown();
  ```
- `hook.rs` `#[cfg(test)]` unit test `callback_replaces_second_tap_in_focused_edit` (private seam access): create a Win32 `EDIT` child in a visible test window, focus it, run its message pump on a helper thread, set its text to `Hello`, then call `HookProcessor::process` with synthetic `KBDLLHOOKSTRUCT`s (flags `0`) for Space down/up at 0/40 ms and Space down/up at 250/290 ms. Pump messages until WM_GETTEXT stops changing; assert it equals `Hello. ` and the failure flag is false. This exercises real engine→synchronous `SendInput` ordering into the focused app without needing hardware input.
- `hook.rs` unit test `injected_flag_stops_recursion`: feed a synthetic Space with `LLKHF_INJECTED`; assert `PassThrough`.

- [ ] **Step 2: Run unit tests to verify failure**

Run on Windows: `cargo test -p msp-windows --lib`
Expected: FAIL because runtime/controller/foreground/processor do not exist.

- [ ] **Step 3a: Implement foreground and processor**

`foreground.rs`: query the current process token once for `TokenElevation`; for a target HWND use `GetForegroundWindow`, `GetWindowThreadProcessId`, `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`, `OpenProcessToken(TOKEN_QUERY)`, `GetTokenInformation(TokenElevation)`; pass the result into `injection_allowed`. Any failed lookup becomes `Err(())`, which is non-injectable. `HookProcessor` owns `GestureEngine`, `Arc<RuntimeSettings>`, `origin: Instant`, `self_elevated`, cached `(hwnd as usize, pid, bool)`, and `Arc<AtomicBool>` injection-failure flag. `process`: decode key; `None` → `PassThrough`; compute modifiers with `current_modifiers`; compute foreground/eligibility only for Space down (use cache); call the engine; `PassThrough`/`Suppress` map directly; `Replace(r)` calls `build_inputs(r)` then `send_inputs(&inputs)` synchronously. On success `inject_failed.store(false)`; on error `inject_failed.store(true)`; return `Suppress` either way. No `Vec`, `String`, formatting, or lock on this path. Never call `GetAsyncKeyState` on Space.

- [ ] **Step 3b: Implement hook callback and controller**

Hook thread: install `SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), GetModuleHandleW(null), 0)`; create the message queue with `PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE)` before signalling readiness; check an `Arc<AtomicBool>` abort flag before entering the loop (if set, unhook and exit); send `Ok(thread_id)` on a standard readiness channel; pump `GetMessageW` until `WM_QUIT`; unhook in a guard. `start` waits up to 2 seconds; on timeout set the abort flag, drop the readiness receiver, join the thread, return `HookError::Timeout` (no leaked thread or hook). `shutdown(mut self)` calls `PostThreadMessageW(thread_id, WM_QUIT, 0, 0)`, then joins the thread regardless of that call's result, and returns. `status()` returns `Failed` if not installed, `Degraded` when the injection-failure flag is set, else `Running`.

`hook_proc`: pass immediately when `code < 0`. Before touching the thread-local `RefCell<HookProcessor>`, read `KBDLLHOOKSTRUCT` flags and pass immediately if `LLKHF_INJECTED | LLKHF_LOWER_IL_INJECTED` is set; this makes the synchronous `SendInput` re-entry safe because it never borrows the processor. Otherwise wrap `HOOK.with(|cell| cell.borrow_mut().process(msg, kb, now))` in `catch_unwind`; on panic pass through with `CallNextHookEx`. `HookOutcome::Suppress` returns `1`; `PassThrough` calls `CallNextHookEx(null, code, wparam, lparam)`. `now = Instant::now().saturating_duration_since(origin)`.

- [ ] **Step 3c: Add integration tests**

Implement the EDIT-window harness and focused replacement test described in Step 1. Keep test helpers inside `tests/controller.rs`; no test-only behavior in production code.

- [ ] **Step 4: Run tests**

Run on Windows: `cargo test -p msp-windows && cargo test -p msp-windows -- --ignored --test-threads=1 && cargo clippy -p msp-windows --all-targets -- -D warnings`
Expected: unit tests and all three interactive tests PASS; clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/msp-windows
git commit -m "add ordered synchronous replacement hook and foreground guard"
```

---

### Task 5: Tauri host, service, desktop shell, and lifecycle

**Files:**
- Modify: `Cargo.toml` (add `apps/desktop/src-tauri`), `.gitignore`
- Create: `package.json`, `pnpm-workspace.yaml`, `packages/brand/package.json`, `packages/brand/tokens.css`
- Create: `apps/desktop/package.json`, `index.html`, `tsconfig.json`, `vite.config.ts`, `src/main.tsx`, `src/App.tsx`, `src/styles.css`, `src/lib/ipc.ts`, `src/lib/contract.ts`
- Create: `apps/desktop/src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `icons/*` (generated), `src/main.rs`, `src/lib.rs`, `src/service.rs`, `src/runtime.rs`, `src/commands.rs`, `src/shell.rs`, `src/window.rs`

**Interfaces:**
- Consumes: `msp_core::{Settings, SettingsStore, StoreError}`, `msp_windows::{HookController, HookStatus, RuntimeSettings}`.
- Produces (desktop IPC wrapper used by Task 6):
  - `AppStatus`, `HookStatusJson` (`running | degraded | failed`), `ipc.getStatus()`, `ipc.setEnabled(enabled)`, `ipc.setThresholdMs(ms)`, `ipc.setLaunchAtLogin(enabled)`, `ipc.onStatus(handler)` using command names and event `msp-status` from spec §3.6/§3.7.
  - `THRESHOLD_BOUNDS = { min: 150, max: 500, step: 25, default: 300 }` in `src/lib/contract.ts`.
  - Rust `AppService`:
    - `AutostartPort { fn is_enabled(&self) -> bool; fn set_enabled(&self, enabled: bool) -> Result<(), String> }`
    - `RuntimePort { fn apply_settings(&self, settings: Settings); fn hook_status(&self) -> HookStatus }`
    - `StatusSink { fn publish(&self, status: &AppStatus) }`
    - `AppService::new(store, autostart, runtime, sink, version)`, `status() -> AppStatus`, `refresh() -> AppStatus` (calls `status()` then `sink.publish`), `set_enabled(bool) -> Result<AppStatus, ServiceError>`, `set_threshold_ms(u16) -> Result<AppStatus, ServiceError>`, `set_launch_at_login(bool) -> Result<AppStatus, ServiceError>`. `ServiceError` wraps `StoreError` and `Autostart(String)`.
  - `shell::DesktopShell`: single owner of tray handles, tooltip/menu sync, window visibility, and `msp-status` emission. `DesktopShell::new(app: AppHandle) -> Arc<Self>`, `attach_tray(&self, initial: &AppStatus) -> tauri::Result<()>`, implements `StatusSink`, `show_main_window(&self)`, `hide_main_window(&self)`. Tray ids `open`, `enabled`, `quit`; tooltip `MSP — On`, `MSP — Off`, or `MSP — Needs attention`.
  - `window::should_show_window(args: &[String]) -> bool`: true unless an arg is `--autostart` or `--hidden`.
  - `runtime::WindowsRuntime::start(initial: Settings) -> Arc<WindowsRuntime>`, `shutdown(&self)`, implements `RuntimePort`.

- [ ] **Step 1: Scaffold and write failing service tests**

Create the pnpm root (`package.json` private, `pnpm-workspace.yaml` with `apps/*`, `packages/*`), Tauri Vite/React TS scaffold in `apps/desktop`, and Rust package `msp-app` (library `msp_app_lib`, `[[bin]] name = "msp"`, `main.rs`). Create `packages/brand/tokens.css` with the color/spacing/type/radius/elevation/motion/focus variables from legacy `index.html` `:root` (omit layout primitives and site-only tokens). Add `"@msp/brand": "workspace:*"` to desktop dependencies. Generate icons with `pnpm --filter @msp/desktop tauri icon ../../favicon.svg`; verify `src-tauri/icons/icon.ico` exists.

Add `#[cfg(test)] mod tests` in `service.rs` with fake ports and a temp `SettingsStore`. Assert:

- `status_reflects_defaults`: returned status has enabled true, threshold 300, launch-at-login false, hook `Running`, version `"0.2.0"`.
- `set_enabled_persists_applies_and_publishes`: disabling saves JSON, reloads disabled, runtime recorded the new settings, sink's last status equals the returned status, autostart untouched.
- `set_threshold_rejects_out_of_range_without_side_effects`: 149 and 501 return errors; store, runtime, sink unchanged.
- `set_threshold_valid_saves_and_publishes`: 450 round-trips through store and runtime.
- `autostart_success_and_failure`: success sets fake state and publishes; failure returns `ServiceError::Autostart("denied")`, keeps old status, does not publish.
- `status_reports_hook_failure_and_degraded`: fake runtime returns `Failed { message }` and `Degraded { message }`; status hook matches and `refresh()` publishes each.
- `status_json_contract`: serialize running, degraded, and failed statuses; assert exact object keys `enabled`, `thresholdMs`, `launchAtLogin`, `hook`, `version` and the three hook tags.

In `window.rs`, add tests for `should_show_window(&[]) == true`, `["msp", "--autostart"] == false`, `["msp", "--hidden"] == false`, `["msp", "--other"] == true`.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p msp-app`
Expected: FAIL because `msp-app`/service is not implemented.

- [ ] **Step 3a: Implement service and runtime**

`service.rs`: on successful mutations, save first, apply runtime second, publish, return fresh `status()`. `set_launch_at_login` calls the autostart port, publishes, and returns status. `refresh()` publishes current status and is called by `get_status` and by the tray `open` handler so degraded state becomes visible. `runtime.rs`: create `RuntimeSettings`, call `HookController::start`; on error retain the message and return `Failed` from `hook_status`; otherwise delegate `HookStatus` (including `Degraded`); `apply_settings` writes only atomics; `shutdown` calls the controller.

- [ ] **Step 3b: Implement `DesktopShell`, tray, and window lifecycle**

`DesktopShell` holds `AppHandle` and `OnceLock<TrayHandles { tray, enabled_item }>`. `attach_tray` builds `TrayIconBuilder` with the default window icon, a `CheckMenuItem` for `enabled`, `open` and `quit` items, right-click menu, left-click opening, and stores handles. `StatusSink::publish` calls `app.emit("msp-status", status)` then syncs check item and tooltip (`MSP — On` / `MSP — Off` / `MSP — Needs attention`). Tray `open` and left click call `app.state::<Arc<AppService>>().refresh()` then `show_main_window()`; `enabled` calls `set_enabled(next)` and on error restores the check item from `service.status()`; `quit` calls `app.exit(0)`. `show_main_window` unminimizes, shows, and focuses `main`; `hide_main_window` hides it. `CloseRequested` prevents close and calls hide. Autostart uses `app.autolaunch()` through `AutostartPort`; `tauri_plugin_autostart::Builder::new().arg("--autostart").build()` is registered in the builder. `single_instance` is registered first and its callback uses `DesktopShell::show_main_window` (fallback to the `main` window if state is not ready yet).

- [ ] **Step 3c: Wire Tauri config, commands, and thin React probe**

`commands.rs` exposes `get_status` (returns `service.refresh()`), `set_enabled`, `set_threshold_ms`, `set_launch_at_login`, mapping errors with `.to_string()`. `ipc.ts` invokes those names with `{ enabled }` or `{ ms }` and wraps `listen("msp-status", ...)` into an unlisten function. `lib.rs` setup loads `app.path().app_config_dir()?.join("settings.json")`, starts `WindowsRuntime::start(store.get())`, creates `DesktopShell`, creates `AppService` with it as sink, manages `Arc<DesktopShell>`, `Arc<WindowsRuntime>`, and `Arc<AppService>`, attaches tray, and shows the window only when `should_show_window` is true. `RunEvent::Exit` calls `runtime.shutdown()`.

`tauri.conf.json`: product `MSP`, version `0.2.0`, identifier `com.zakagain.msp`, `mainBinaryName: "msp"`, `devUrl` `http://localhost:1420`, `frontendDist` `../dist`, hidden 440×640 window (min 360×560, resizable, center), CSP `default-src 'self'; connect-src 'self' ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'`, NSIS only, `installMode: "currentUser"`, WebView2 `downloadBootstrapper` silent. `capabilities/default.json` grants only `core:default` to `main`. Vite config uses `strictPort: true` on port 1420, `clearScreen: false`, and ignores `src-tauri`. Scripts: `dev`, `build` (`tsc --noEmit && vite build`), `typecheck`, `test`, `tauri`. `App.tsx` is a thin status-aware shell (loading/error/Active/Paused/Unavailable plus degraded warning) that Task 6 extends with settings controls.

- [ ] **Step 4: Build and test**

Run: `pnpm install && pnpm --filter @msp/desktop build && cargo test -p msp-app && cargo clippy -p msp-app --all-targets -- -D warnings && cargo build -p msp-app`
Expected: all tests PASS, TypeScript/Vite build PASS, clippy clean, debug binary `target/debug/msp.exe` builds. Also run `cargo test -p msp-core --release hot_path_budget -- --ignored --nocapture` if not already run.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock package.json pnpm-workspace.yaml pnpm-lock.yaml packages/brand apps/desktop
git commit -m "add Tauri host with settings service and tray lifecycle"
```

---

### Task 6: Desktop settings UI

**Files:**
- Modify: `apps/desktop/package.json`, `apps/desktop/vite.config.ts` or add `vitest.config.ts`, `apps/desktop/src/App.tsx`, `src/styles.css`, `src/lib/ipc.ts`
- Create: `apps/desktop/src/hooks/useAppStatus.ts`, `src/components/AppHeader.tsx`, `SettingSwitch.tsx`, `ThresholdSlider.tsx`, `TryItField.tsx`, `Notice.tsx`, `src/test/setup.ts`, `src/App.test.tsx`, `src/lib/ipc.test.ts`

**Interfaces:**
- Consumes: `ipc`, `AppStatus`, `THRESHOLD_BOUNDS`, `@msp/brand/tokens.css` (add `"@msp/brand": "workspace:*"` to desktop dependencies).
- Produces:
  - `useAppStatus(): { status: AppStatus | null; loading: boolean; pending: boolean; error: string | null; retry(): void; setEnabled(v: boolean): Promise<void>; setThresholdMs(ms: number): Promise<void>; setLaunchAtLogin(v: boolean): Promise<void>; dismissError(): void }`. Mount fetches status and subscribes to `msp-status`; window `focus` refetches status; all successful fetches replace local status.
  - `SettingSwitchProps { id: string; label: string; description: string; checked: boolean; disabled?: boolean; onChange(checked: boolean): void }`.
  - `ThresholdSliderProps { value: number; disabled?: boolean; onCommit(ms: number): void }` (range from `THRESHOLD_BOUNDS`).
  - `TryItField()` with no backend dependency.

- [ ] **Step 1: Write failing UI tests**

Install `vitest`, `jsdom`, `@testing-library/react`, `@testing-library/user-event`, `@testing-library/jest-dom` as desktop dev dependencies and add a `vitest.config.ts` with jsdom, setup file, and React plugin. In `App.test.tsx`, mock `./lib/ipc` and assert:

- `shows_active_status_and_all_settings`: resolves running status `{enabled:true, thresholdMs:300, launchAtLogin:false, hook:{state:"running"}, version:"0.2.0"}`; sees heading `MSP`, `Active`, switches `Double-tap period` checked and `Start with Windows` unchecked, slider labelled `Double-tap speed` with value 300, `Try it` textarea, and version copy.
- `shows_unavailable_for_failed_hook`: failed hook renders `Unavailable` and the failure message in an alert.
- `degraded_hook_keeps_pill_and_shows_warning`: `{state:"degraded",message:"blocked"}` with enabled true renders `Active` plus a notice containing `blocked`; with enabled false renders `Paused`.
- `toggle_period_calls_backend_and_updates`: click `Double-tap period` calls `ipc.setEnabled(false)` once and uses returned disabled status.
- `slider_commits_only_on_release`: change slider to 350; `ipc.setThresholdMs` has not been called; pointer-up (or key-up) calls it once with 350; returned status shows `350 ms`.
- `slider_double_commit_sequence_calls_backend_once`: change to 350, pointer-up, then blur before the pending save resolves; resolve it; assert `ipc.setThresholdMs` was called once. After the resolved status is 350, blur again and assert still one call.
- `toggle_startup_calls_backend`: click `Start with Windows` calls `ipc.setLaunchAtLogin(true)` and updates the switch.
- `load_failure_shows_retry`: reject `getStatus`; alert appears; clicking `Retry` reloads and renders status.
- `tray_event_replaces_status`: invoke the handler captured by `ipc.onStatus` with disabled status and assert the header changes to `Paused` and the switch is off.
- `window_focus_refetches_status`: dispatch a window `focus` event after changing the mocked response and assert the new status is rendered.
- `action_failure_keeps_state`: reject `setEnabled`; old state remains and the error message appears in an alert.
- `try_it_is_local`: type `Hello` into the textarea; no IPC mutation is called.
- `ipc_wrapper_uses_exact_contract`: `ipc.setThresholdMs(325)` calls `invoke("set_threshold_ms", { ms: 325 })`; `setEnabled(false)` calls `invoke("set_enabled", { enabled: false })`; `onStatus` listens for `msp-status`.

- [ ] **Step 2: Run tests to verify failure**

Run: `pnpm --filter @msp/desktop test`
Expected: FAIL because the components/hook do not exist.

- [ ] **Step 3: Implement the window**

Import `@msp/brand/tokens.css` and local `styles.css` from `main.tsx` or `App.tsx`. App window uses system font stack, neutral background, a single column with compact cards, brand accent `#0099ff`, 44 px targets, and a `:focus-visible` ring. Implement `useAppStatus` with mount load, event subscription cleanup, window-focus refetch, stale-response guard, and error preservation. Serialize mutations: while `pending`, a second mutation is ignored, and `setThresholdMs(ms)` is also a no-op when `ms === status.thresholdMs`. This prevents pointer-up followed by blur from saving twice. Slider keeps a draft state, syncs when the status value changes, and calls `onCommit` only on `onPointerUp`, `onKeyUp`, or `onBlur` when draft differs. `AppHeader` renders `Active`/`Paused`/`Unavailable`; a degraded hook adds a warning `role="status"` notice, and failed hook adds an error `role="alert"` notice. `Notice` uses `role="alert"` for errors with optional dismiss and `role="status"` for warnings. Use the exact labels, help copy, and footer copy from spec §3.7. Disable mutation controls while `pending`; render `Loading…` until first status; render a retry card on initial failure. `TryItField` only keeps textarea state.

- [ ] **Step 4: Run tests and build**

Run: `pnpm --filter @msp/desktop typecheck && pnpm --filter @msp/desktop test && pnpm --filter @msp/desktop build`
Expected: typecheck PASS, all UI tests PASS, Vite build PASS.

- [ ] **Step 5: Commit**

```bash
git add apps/desktop
git commit -m "build React settings window for MSP"
```

---

### Task 7: Prerendered site shell and content

**Files:**
- Create: `apps/site/package.json`, `vite.config.ts`, `tsconfig.json`, `vitest.config.ts`, `index.html`, `scripts/prerender.mjs`
- Create: `apps/site/public/CNAME`, `public/favicon.svg`, `src/entry-client.tsx`, `src/entry-server.tsx`, `src/App.tsx`, `src/content.ts`
- Create: `apps/site/src/sections/SiteHeader.tsx`, `Hero.tsx`, `HowItWorks.tsx`, `Gestures.tsx`, `Download.tsx`, `SiteFooter.tsx`, `src/components/Disclosure.tsx`, `src/styles/base.css`, `src/styles/sections.css`
- Create: `apps/site/src/App.ssr.test.tsx`, `src/App.test.tsx`

**Interfaces:**
- Consumes: `@msp/brand/tokens.css` (add `"@msp/brand": "workspace:*"` to site dependencies), content/structure from legacy `index.html`.
- Produces:
  - `content.ts`: `DOWNLOAD_URL = "https://github.com/zakagain/MSP/releases/latest/download/MSP-Setup.exe"`, `GITHUB_URL = "https://github.com/zakagain/MSP"`, `DOWNLOAD_STEPS: readonly string[]` (three steps).
  - `App` named export; `entry-server.tsx` exports `render(): string` using `renderToString(<App />)`; `entry-client.tsx` uses `hydrateRoot`.
  - `Disclosure({ label, children })` renders a button with `aria-expanded`/`aria-controls` and toggles a panel; initial label `Show steps`, open label `Hide steps`.

- [ ] **Step 1: Write failing tests**

`App.ssr.test.tsx` uses `// @vitest-environment node` and `renderToString(<App />)`. Assert the HTML contains: `Type at the speed of thought.`, ids `top`, `how`, `gestures`, `download`, headings `Instinct, installed.` and `Tap tap. Done.`, `MSP-Setup.exe`, `Show steps`, and `© 2026 zakagain`. Assert it does not contain `undefined` or `NaN`. (Task 8 adds the demo sentence assertion once the demo exists.)

`App.test.tsx` uses jsdom. Assert: the download disclosure starts collapsed (`aria-expanded="false"`, panel hidden), clicking shows steps and changes label to `Hide steps`, clicking again restores; navigation links point to `#how`, `#gestures`, `#download`; GitHub links use `GITHUB_URL`; download links use `DOWNLOAD_URL`; the `Back to top` button calls `window.scrollTo` (spy).

- [ ] **Step 2: Run tests to verify failure**

Run: `pnpm --filter @msp/site test`
Expected: FAIL because the site package does not exist.

- [ ] **Step 3: Implement site shell**

Copy `CNAME` (without changing `msp.zakariyakhalid.dpdns.org`) and `favicon.svg` into `apps/site/public/`. Port the visual system and copy from legacy `index.html` into section components and CSS files, with these content changes:

- Header/nav/footer structure, skip link, section ids, `aria-label`s, GitHub icon, and copyright stay.
- Hero has the existing headline, lead, and `Get MSP for Windows` action. The demo window is intentionally added in Task 8 rather than building a throwaway placeholder.
- Gestures card four reads `One watcher at the keyboard — browser, editor, documents, terminal.` and `Elevated apps are left untouched, so nothing is lost.`
- Download heading `Your thumbs already know it.`; lead `Run the installer, open MSP, and tap the space bar twice. Start with Windows is one switch inside the app.`; build name `MSP for Windows`; meta `Windows 10 and 11 · 64-bit · native Rust app`; steps: (1) `Run MSP-Setup.exe. It installs for your user and needs no admin rights.` (2) `Open MSP and turn on Start with Windows. It stays in the tray.` (3) `Open any text field and tap the space bar twice.` Footnote mentions Windows 10 build 1809+/Windows 11, WebView2 installed by setup if missing, and elevated apps left untouched.

`index.html`: title `MSP — Double-tap space, on Windows`, existing meta description, favicon `/favicon.svg`, the existing preconnect/Google Sans stylesheet, `<div id="root"></div>`, and module script `/src/entry-client.tsx`. Root CSS imports `@msp/brand/tokens.css`. Site package scripts: `dev` (`vite --port 4173 --strictPort`), `build` (`pnpm build:client && pnpm build:ssr && node scripts/prerender.mjs`), `build:client` (`vite build`), `build:ssr` (`vite build --ssr src/entry-server.tsx --outDir dist-ssr`), `preview` (`vite preview --port 4173 --strictPort`), `test` (`vitest run`), `typecheck` (`tsc --noEmit`). Set `"type": "module"`. Prerender script must fail loudly if the root placeholder is missing, inject rendered markup, write `dist/index.html`, and remove `dist-ssr`. Components must not read `window`/`document` during render.

- [ ] **Step 4: Run tests and verify prerender**

```bash
pnpm --filter @msp/site typecheck && pnpm --filter @msp/site test && pnpm --filter @msp/site build
node -e "const fs=require('fs');const h=fs.readFileSync('apps/site/dist/index.html','utf8');for(const s of ['Type at the speed of thought.','Instinct, installed.','Tap tap. Done.','MSP-Setup.exe','Show steps'])if(!h.includes(s))throw Error('missing '+s);if(h.includes('<div id=\"root\"></div>'))throw Error('not prerendered');if(fs.readFileSync('apps/site/dist/CNAME','utf8').trim()!=='msp.zakariyakhalid.dpdns.org')throw Error('CNAME');console.log('prerender ok')"
```

Expected: tests PASS, typecheck PASS, build PASS, `prerender ok`.

- [ ] **Step 5: Commit**

```bash
git add apps/site pnpm-lock.yaml
git commit -m "add prerendered React marketing site shell"
```

---

### Task 8: Interactive typing demo

**Files:**
- Create: `apps/site/src/demo/demoMachine.ts`, `src/demo/timeline.ts`, `src/demo/useTypingDemo.ts`, `src/demo/TypingDemo.tsx`, `src/demo/demoMachine.test.ts`, `src/styles/demo.css`
- Modify: `apps/site/src/sections/Hero.tsx`, `apps/site/src/App.ssr.test.tsx` (add the demo sentence assertion)

**Interfaces:**
- Consumes: React, `hero` layout from Task 7.
- Produces:
  - `demoMachine.ts`:
    ```ts
    export const DEMO_TEXT = { first: "Tap space twice", tail: "and watch the period appear", full: "Tap space twice. And watch the period appear." } as const;
    export type DemoTone = "idle" | "busy" | "hit" | "done";
    export type DemoToken =
      | { kind: "word"; text: string; animate: boolean }
      | { kind: "space" }
      | { kind: "msp"; animate: boolean };
    export type DemoAction =
      | { type: "reset" }
      | { type: "char"; ch: string }
      | { type: "mspPeriod" }
      | { type: "eraseSpace" }
      | { type: "status"; text: string; tone: DemoTone }
      | { type: "tip"; text: string | null; hit?: boolean }
      | { type: "key"; down?: boolean; armed?: boolean; hit?: boolean; tap?: 0 | 1 }
      | { type: "done" }
      | { type: "finish" };
    export interface DemoState {
      tokens: DemoToken[]; lastChar: string; statusText: string; tone: DemoTone;
      tip: string | null; tipHit: boolean; keyDown: boolean; keyLit: boolean;
      keyArmed: boolean; keyHit: boolean; rippleA: number; rippleB: number; done: boolean;
    }
    export function emptyState(): DemoState; // tokens [], key flags false, tone "idle"
    export function finishedState(): DemoState; // static full sentence, done, tone "done"
    export function demoReducer(state: DemoState, action: DemoAction): DemoState;
    export function tokensToText(state: DemoState): string;
    ```
  - `timeline.ts`: `buildDemoTimeline(): DemoStep[]`, `DemoStep = { atMs: number; action: DemoAction }`.
  - `useTypingDemo()` with no parameters, returning `{ state, demoRef, windowRef, editorRef, replay, skip }` for internal use by `TypingDemo`.
  - `TypingDemoHandle { requestStart(): void }`; `TypingDemo` is `forwardRef<TypingDemoHandle>` with no props and owns its demo/window/editor refs. `Hero` holds the ref and renders the `See Demo` button (calls `requestStart()`), `<TypingDemo ref={demoRef} />`, and the caption.

- [ ] **Step 1: Write failing reducer and timeline tests**

In `demoMachine.test.ts`, assert:

```ts
expect(tokensToText(demoReducer(finishedState(), { type: "finish" }))).toBe(
  "Tap space twice. And watch the period appear.",
);
const afterPeriod = demoReducer(
  demoReducer(emptyState(), { type: "char", ch: "Tap" }),
  { type: "mspPeriod" },
);
expect(tokensToText(demoReducer(afterPeriod, { type: "char", ch: "and" }))).toContain("And");
```

Additional tests:

- `timeline_is_deterministic`: two `buildDemoTimeline()` calls are deep-equal; timestamps are nondecreasing and start at 0; there are exactly two `mspPeriod` actions and two `eraseSpace` actions.
- `erase_space_removes_only_trailing_space`: text `Tap ` → `eraseSpace` gives `Tap`; applying it to text without a trailing space changes nothing.
- `reducer_types_exact_final_sentence`: reducing every action from the built timeline in order yields text equal to `DEMO_TEXT.full`, `done === true`, tone `done`, status `Done — press Replay to watch it again`, and two MSP period tokens before `finish`.
- `finish_restores_static_finished_state`: any partial state → `{ type: "finish" }` gives `done`, static word tokens, no tip, no pressed key, status `Done — press Replay to watch it again`.
- `tail_is_lowercase_in_source`: `DEMO_TEXT.tail === "and watch the period appear"`; capitalization appears only after reducer input.
- `replay_reset_clears_text_and_flags`: reset produces empty tokens, empty `lastChar`, tone busy after status action, `done === false`.

- [ ] **Step 2: Run tests to verify failure**

Run: `pnpm --filter @msp/site test -- src/demo/demoMachine.test.ts`
Expected: FAIL because demo modules do not exist.

- [ ] **Step 3a: Implement reducer and timeline**

Port timing and action order from legacy `index.html`'s `buildTimeline` with spec §5 constants. `timeline.ts` uses a local fixed-seed LCG and contains no `Math.random`. `demoReducer` handles tokens, trailing-space erasure, capitalization of a lowercase ASCII letter after an `msp` period, status/tone, tip, key flags (`key` with `tap: 0|1` increments `rippleA`/`rippleB` and sets down/lit; `down: false` releases), and done. Only `finishedState()` produces static word tokens; reset starts empty. `finishedState()` concatenates to `DEMO_TEXT.full` and is the initial hook state so SSR matches hydration and no-JS users see the finished sentence.

- [ ] **Step 3b: Implement `useTypingDemo` and `TypingDemo`**

Initial state is `finishedState()`. On first client effect, install `prefers-reduced-motion` listeners and `IntersectionObserver` (threshold `0.3`, `rootMargin "0px 0px -8% 0px"`) on the demo container. First eligible intersection starts one run from empty; offscreen pauses the `requestAnimationFrame` clock; delta is clamped to 64 ms and negative delta becomes 0; finishing parks on the final frame and stops rAF. Clicking the editor while running calls finish only when `window.getSelection()?.toString()` is empty. Expose `replay()` and `skip()` to the component; `useImperativeHandle` exposes `{ requestStart() }`: under reduced motion or without IntersectionObserver it scrolls the window with `auto` and starts; if the window is already roughly visible it scrolls and starts after a 240 ms timeout; otherwise it scrolls, marks `wantDemo`, and starts on arrival, with a 2 s fallback timer. Reduced motion or a missing observer finishes immediately; cleanup removes timers, observers, listeners, and rAF. Never read browser globals during render.

`TypingDemo.tsx` renders only the window: title bar with three lights and `Replay` button (`aria-describedby="demo-hint"`), editor paragraph with token spans and caret, keys row (`alt`, spacebar with two ripple spans, `alt`), tip, hint, status row with dot, and screen-reader paragraph. `Hero.tsx` renders `See Demo`, `<TypingDemo ref={demoRef} />`, and the caption with id `demo-hint`. Style the demo from legacy CSS in `styles/demo.css`, including reduced-motion overrides. Do not auto-focus; buttons are `<button type="button">`.

- [ ] **Step 4: Run tests, build, and inspect prerender**

Run: `pnpm --filter @msp/site typecheck && pnpm --filter @msp/site test && pnpm --filter @msp/site build`, then rerun the Task 7 prerender check with `Tap space twice. And watch the period appear.` and `See Demo` added to the required snippets. Expected: PASS; prerendered HTML contains the finished sentence, `See Demo`, and `Replay`.

- [ ] **Step 5: Commit**

```bash
git add apps/site
git commit -m "add deterministic interactive typing demo"
```

---

### Task 9: Hero field, headline motion, and reveals

**Files:**
- Create: `apps/site/src/hero/heroField.ts`, `src/hero/HeroField.tsx`, `src/hero/HeroTitle.tsx`, `src/hooks/useReveal.ts`, `src/hero/heroField.test.ts`, `src/styles/hero.css`
- Modify: `apps/site/src/App.tsx`, `src/sections/Hero.tsx`, `src/styles/sections.css`, `src/App.ssr.test.tsx` if needed

**Interfaces:**
- Consumes: DOM layout from Hero, brand tokens.
- Produces:
  - `Rect { left: number; top: number; right: number; bottom: number }`.
  - `HeroFieldInput { bandWidth: number; bandHeight: number; floor: number; blocks: Rect[] }`.
  - `HeroCell { x: number; y: number; glyph: string; atMs: number }`.
  - `HeroFieldLayout { cells: HeroCell[]; rows: number; travel: number; maxAtMs: number; signature: string }`.
  - `computeHeroField(input: HeroFieldInput): HeroFieldLayout | null`.
  - `HeroField` component uses refs/effects to measure and imperatively build/flicker spans; it renders nothing when `computeHeroField` returns null.
  - `HeroTitle` renders split words with rising spans when motion is allowed; plain text under reduced motion.
  - `useReveal(root: RefObject<HTMLElement | null>)` adds `.reveal-pending` only after it has an active IntersectionObserver and marks `.reveal` elements `.is-in`; returns cleanup.

- [ ] **Step 1: Write failing geometry tests**

In `heroField.test.ts`, port the algorithm constants and assert:

- `deterministic_layout`: same input twice gives equal layouts including glyphs, cells, and `signature`.
- `returns_null_for_narrow_or_short_bands`: widths/blocks that leave margins under 34 px, `floor < 320`, or fewer than 120 cells return `null`.
- `cells_clear_every_protected_block_by_28px`: generate layouts for a desktop-like input (band 1440×900, headline/lead/actions blocks and demo block with free outer margins); for every cell and every protected rect, assert it is not inside the rect expanded by 28 px, accounting for the nominal glyph half-widths used by the algorithm.
- `cell_count_is_bounded`: very large bands return at most 2200 cells.
- `glyphs_are_printable_ascii_and_arrival_times_are_ordered`: every glyph code is 33–126; `atMs <= maxAtMs`; cells start at or after 120 ms.
- `wider_margins_allow_longer_travel`: increasing unobstructed margins never decreases `travel` and travel stays within 150–430 px.

- [ ] **Step 2: Run tests to verify failure**

Run: `pnpm --filter @msp/site test -- src/hero/heroField.test.ts`
Expected: FAIL because `heroField.ts` does not exist.

- [ ] **Step 3a: Implement pure geometry**

Move legacy `vBoundary`, density scaling, diagonal travel, and cell generation into `computeHeroField`; keep constants identical to spec §5. The returned `signature` is a stable string built from floor, band height, travel, row/cell counts, and rounded block rects; glyphs use a local deterministic PRNG seeded `0x5f3a91` over printable ASCII 33–126.

- [ ] **Step 3b: Implement `HeroField` and measurement**

Measure the band, the three hero copy blocks, demo, and `#how` with `getBoundingClientRect`, derive the floor and protected rects relative to the band, and pass them to `computeHeroField`. Set the band height to the floor. Build spans in a `DocumentFragment`, reveal cells with staggered `atMs`, and flicker active cells for 900 ms at 60 ms ticks only when motion is allowed; freeze each settled cell on its final glyph. On resize, rebuild settled if `signature` changed; after `document.fonts.ready`, recheck silently. Render nothing when measurement or geometry is null. Use `aria-hidden="true"`, no `will-change` on cells, and clear timers/observers/listeners on cleanup.

- [ ] **Step 3c: Implement title motion, reveals, and CSS**

`HeroTitle` splits non-empty words only when motion is allowed, wrapping each in a span with `--wi`; plain heading remains with JS or motion disabled. `useReveal` must never hide content before its observer exists; under `prefers-reduced-motion`, CSS resolves reveals and title words immediately. Add Hero markup using `HeroTitle`, `HeroField`, and `.reveal` wrappers; add remaining hero CSS from legacy `index.html`.

- [ ] **Step 4: Run tests and build**

Run: `pnpm --filter @msp/site typecheck && pnpm --filter @msp/site test && pnpm --filter @msp/site build`
Expected: PASS; production HTML still has all content and prerenders without browser globals.

- [ ] **Step 5: Commit**

```bash
git add apps/site
git commit -m "add measured ASCII hero field and motion with reduced-motion fallbacks"
```

---

### Task 10: Documentation and legacy cutover

**Files:**
- Modify: `README.md`
- Delete: `mac-space-period.ahk`, `index.html`, `favicon.svg`, `CNAME`
- Modify: `.gitignore` if needed

**Interfaces:**
- Consumes: finished site public assets (already copied in Task 7), scripts and commands from Tasks 1–9.
- Produces: final repository layout and user/developer documentation.

- [ ] **Step 1: Verify moved assets are tracked before deleting originals**

Run: `git ls-files apps/site/public/CNAME apps/site/public/favicon.svg && cmp CNAME apps/site/public/CNAME && cmp favicon.svg apps/site/public/favicon.svg`
Expected: both files listed and both `cmp` commands exit 0.

- [ ] **Step 2: Rewrite README**

Include: what MSP does; four feature points (double-tap, safe single tap and hold, works in standard apps, tray-only footprint); install from `releases/latest`; use; settings (enable, 150–500 ms speed, Start with Windows, try-it field); privacy (no network, no telemetry, no keystroke content, local settings path); requirements/limits (Windows 10 1809+/11 x64, WebView2, elevated apps untouched, modified Space untouched, unsigned builds may show SmartScreen); development prerequisites; commands `pnpm install`, `pnpm --filter @msp/desktop tauri dev`, the CI commands (`cargo test -p msp-core`, `cargo test -p msp-core --release hot_path_budget -- --ignored --nocapture`, `cargo test --workspace` on Windows, `cargo test -p msp-windows -- --ignored --test-threads=1` on an interactive Windows desktop, `pnpm -r typecheck`, `pnpm -r test`, `pnpm --filter @msp/site build`, `pnpm --filter @msp/desktop build`); release steps (`v*` tag, wait for draft, verify `MSP-Setup.exe`, publish); project layout; license statement and link to `LICENSE.md`.

- [ ] **Step 3: Delete legacy files**

Run: `git rm mac-space-period.ahk index.html favicon.svg CNAME`
Expected: files removed; `git ls-files` still shows `apps/site/public/CNAME`, `apps/site/public/favicon.svg`, and the new workspace files.

- [ ] **Step 4: Check for stale references**

Run: `git grep -nE "AutoHotkey|mac-space-period\.ahk|MSP-v0\.1\.0\.zip|shell:startup" -- README.md apps .github`
Expected: exit 1 with no output (docs under `docs/superpowers/` are intentionally excluded). Then run `pnpm --filter @msp/site build && pnpm --filter @msp/desktop build`.
Expected: both builds PASS.

- [ ] **Step 5: Commit**

```bash
git add -A README.md apps packages CNAME favicon.svg index.html mac-space-period.ahk
git commit -m "document native MSP and remove legacy AutoHotkey app"
```

---

### Task 11: CI, site deployment, and release workflows

**Files:**
- Create: `.github/workflows/ci.yml`, `.github/workflows/deploy-site.yml`, `.github/workflows/release.yml`

**Interfaces:**
- Consumes: all workspace scripts from Tasks 1–10.
- Produces: automated checks, Pages deployment, and draft GitHub releases with stable `MSP-Setup.exe` asset.

- [ ] **Step 1: Write `ci.yml`**

Triggers: `push` to `main`, `pull_request`, `workflow_dispatch`. Jobs:

1. `web` (`ubuntu-latest`): checkout (`actions/checkout@v7`), `pnpm/action-setup@v4` with version 10, `actions/setup-node@v6` with Node 24 and pnpm cache, `pnpm install --frozen-lockfile`, `pnpm -r typecheck`, `pnpm -r test`, `pnpm --filter @msp/site build`.
2. `core` (`ubuntu-latest`): checkout, Rust stable via `dtolnay/rust-toolchain@stable` with clippy/rustfmt, `swatinem/rust-cache@v2`, `cargo test -p msp-core`, `cargo clippy -p msp-core --all-targets -- -D warnings`.
3. `windows` (`windows-latest`): checkout, pnpm 10, Node 24 with pnpm cache, Rust stable, rust cache, `pnpm install --frozen-lockfile`, `pnpm --filter @msp/desktop build` (the embedded frontend must exist before `msp-app` compiles), `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm -r typecheck`, `pnpm -r test`, `pnpm --filter @msp/desktop tauri build --debug --no-bundle`.

- [ ] **Step 2: Write `deploy-site.yml`**

Triggers: `push` to `main`, `workflow_dispatch`. Permissions: `contents: read`, `pages: write`, `id-token: write`. Concurrency group `pages`, `cancel-in-progress: false`. One deploy job on `ubuntu-latest` with environment `github-pages`: checkout, pnpm 10, Node 24 + pnpm cache, install frozen, `pnpm --filter @msp/site build`, `actions/configure-pages@v5`, `actions/upload-pages-artifact@v4` with path `apps/site/dist`, `actions/deploy-pages@v4` with id `deployment`; job URL from `steps.deployment.outputs.page_url`.

- [ ] **Step 3: Write `release.yml`**

Trigger: tags `v*`. Permissions: `contents: write`. One Windows job:

- Checkout, pnpm 10, Node 24 + pnpm cache, Rust stable, rust cache, `pnpm install --frozen-lockfile`.
- Verify tag equals `v` plus the version in `apps/desktop/src-tauri/tauri.conf.json` (fail if not).
- Run `pnpm --filter @msp/desktop build` first so `msp-app` can embed the frontend; then `cargo test --workspace`, `pnpm -r test`, `pnpm -r typecheck`.
- `tauri-apps/tauri-action@v1` with `projectPath: apps/desktop`, `args: --bundles nsis`, `tagName: v__VERSION__`, `releaseName: MSP v__VERSION__`, `releaseDraft: true`, `prerelease: false`, `GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}`.
- Read `VERSION` from `apps/desktop/src-tauri/tauri.conf.json` (write it to `$GITHUB_ENV`), locate `apps/desktop/src-tauri/target/release/bundle/nsis/*-setup.exe`, copy it to `dist/MSP-Setup.exe`, and upload with `gh release upload "v${VERSION}" dist/MSP-Setup.exe --clobber` (`GH_TOKEN` set). Keep the versioned setup attached by `tauri-action` too.
- No signing secrets; do not set certificate inputs.

- [ ] **Step 4: Validate YAML and mirror local checks**

Run: `pnpm dlx js-yaml .github/workflows/ci.yml > /dev/null && pnpm dlx js-yaml .github/workflows/deploy-site.yml > /dev/null && pnpm dlx js-yaml .github/workflows/release.yml > /dev/null`
Expected: exit 0 (all three parse as YAML). Then run each local check listed for the `windows` CI job that applies to the current OS. Expected: local checks PASS. GitHub-hosted execution cannot be verified locally; note that first push/manual `workflow_dispatch` run is pending.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows
git commit -m "add CI, Pages deployment, and draft release workflows"
```

---

### Task 12: Release-candidate acceptance on Windows

**Files:**
- Modify only files needed to fix failures found here; add or extend the owning task's automated test when a bug is logic-related.

**Interfaces:**
- Consumes: full app, installer, site build, workflows.
- Produces: signed-off release candidate and notes for any environment limitation.

- [ ] **Step 1: Build candidate on Windows**

Run from a clean checkout on Windows 10 or 11 x64:

```bash
pnpm install --frozen-lockfile
pnpm --filter @msp/desktop build
cargo test --workspace
cargo test -p msp-core --release hot_path_budget -- --ignored --nocapture
cargo test -p msp-windows -- --ignored --test-threads=1
pnpm -r typecheck
pnpm -r test
pnpm --filter @msp/desktop tauri build --bundles nsis
```

Expected: all checks PASS, including both interactive hook tests; the core benchmark prints an average below 1 µs per event; an NSIS `*-setup.exe` exists under `apps/desktop/src-tauri/target/release/bundle/nsis/`.

- [ ] **Step 2: Check gesture behavior by hand**

Install the candidate as the current user; launch MSP. With Notepad, Edge (plain HTML textarea), VS Code or another editor, Windows Terminal/PowerShell, and Word if installed, check:

1. Type `Hello`, pause, tap Space twice quickly → exactly `Hello. ` (one period, one trailing space, no extra space).
2. Single tap → one normal space. Hold Space for two seconds → repeated spaces, no period. Release and double-tap fresh → period works.
3. Tap Space, press `x`, tap Space within 300 ms → no replacement.
4. `Ctrl+Space`, `Alt+Space`, `Win+Space`, and `Shift+Space` (at least one in an app where it has a shortcut) behave as normal shortcuts; no MSP replacement even when tapped twice quickly.
5. Tap Space in Notepad, click into Edge within 300 ms, tap Space → normal space only; MSP did not alter Edge.
6. Open Notepad as administrator (or elevated PowerShell), type `Test`, double-tap Space quickly → two normal spaces, second tap not lost, no crash. Repeat non-elevated afterward to confirm MSP still works.
7. Type a full sentence at normal speed, double-tap, and keep typing the next sentence immediately without pausing → `sentence. Next` with no missing, duplicated, or reordered character (this checks ordering of synchronous injection against the next key).
8. Latency measurement: in a local release build only, add a temporary `QueryPerformanceCounter` probe around the second-tap decision and around the synchronous `SendInput` call; trigger 50 double-taps in Notepad, record the p50/p95, and remove the probe before committing. Acceptance: hook decision work p95 ≤ 0.1 ms and second key-down to `SendInput` return p95 ≤ 5 ms on the reference machine. Record the numbers in the release notes draft; if either misses, profile and fix before proceeding.

- [ ] **Step 3: Check app lifecycle and settings by hand**

1. Change speed to `400 ms`, disable and re-enable `Double-tap period`, toggle `Start with Windows`; close and relaunch MSP → settings persist; registry Run entry exists only when enabled; tray check item, tooltip, and open window agree after each tray toggle.
2. With `Start with Windows` on, launch the installed executable with `--autostart` (make a temporary shortcut to the installed exe and add the argument, or sign out/in): no window appears, tray icon appears, double-tap works; opening the app from the Start menu focuses the existing instance instead of adding a second tray icon. The installed exe is the `msp` binary bundled by NSIS; confirm its exact filename in the NSIS install directory before testing.
3. Click the window close button → window hides, tray remains, gesture works; tray `Open MSP` restores; left-click tray restores; `Quit` exits and removes tray icon and hook.
4. Corrupt `%APPDATA%\com.zakagain.msp\settings.json` (`{bad`) and restart → defaults (300 ms, enabled) load, app usable, next setting save writes valid JSON.
5. Open the UI at 360 px width and with keyboard only (Tab/Shift+Tab/Enter/Space/arrow keys) → every control reachable, labels read, focus visible, errors announced. Use the `Try it` box for a live double-tap.

- [ ] **Step 4: Check site and installer by hand**

Run `pnpm --filter @msp/site build && pnpm --filter @msp/site preview`. In a browser check desktop (~1440 px), tablet (~900 px), and phone (~390 px): content readable, demo autoplays when scrolled into view, `Replay` works, clicking the editor mid-run finishes it, `See Demo` scrolls and runs, `Show steps` toggles accessibly, hero field stays clear of copy and disappears on narrow screens, no horizontal scrolling. Enable OS reduced motion → demo and field resolve immediately without animation. Disable JavaScript → finished paragraph and all content remain. Confirm download link points at the release asset URL and no external requests fail besides optional font CDN.

- [ ] **Step 5: Record result and commit fixes**

If any check fails, add a regression test at the owning task, fix the cause, and rerun Steps 1–4. When all pass, record the Windows version, browser/WebView2 version, tested editors, hook decision and second-tap-to-SendInput p95 numbers, and any skipped app in the release notes draft. Commit any fixes; do not tag or publish a release without the user's approval.

```bash
git status --short
git add -A
git commit -m "prepare MSP native release candidate"
```

---

## Self-Review Notes

- **Progress log:** Every task ends with a commit step, and every step adds one entry to `docs/superpowers/plans/2026-12-22-msp-rust-rewrite-progress.md`, so the next agent always sees what was done and what comes next.
- **Spec coverage:** Every spec section maps to a task: gesture engine → 1, settings → 2, Windows input → 3–4, Tauri/tray/IPC/lifecycle → 5, settings window → 6, site content/prerender → 7, demo → 8, hero field/motion → 9, docs/removal → 10, CI/release/deploy → 11, manual Windows acceptance → 12.
- **Type consistency:** `Replacement::SENTENCE_END`, `Decision`, `Settings`, `HookStatus` (running/degraded/failed), `AppStatus`, `ipc` method names, `THRESHOLD_BOUNDS`, `DOWNLOAD_URL`, `msp-status`, `emptyState`/`finishedState`, and `TypingDemoHandle` are used with the same names and shapes in every task that consumes them.
- **Audit corrections applied:** synchronous ordered `SendInput` replaces the injector worker; the hook processor has a test seam with focused-EDIT integration coverage; hook start/shutdown creates the queue before ready and aborts cleanly on timeout; CSP allows `ipc:` and `http://ipc.localhost`; `DesktopShell` owns tray/window/status; the binary name is `msp`; desktop frontend builds before workspace Rust tests embed it; latency budgets and measurement are pinned.
- **Review focus:** Each of the five items has an owning automated test and, where hardware/desktop behavior is involved, a Task 12 manual check.
- **Proportion:** The plan pins decisions and tests; task bodies describe responsibilities and invariants, leaving routine Rust/React code to the implementer.
