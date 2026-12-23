# MSP Rust Rewrite — Progress Log

Companion to `docs/superpowers/plans/2026-12-22-msp-rust-rewrite.md` and `docs/superpowers/specs/2026-12-22-msp-rust-rewrite-design.md`.

An agent reads this file first, before the plan. It shows what is done, what changed in the last step, and what to do next.

## How to use this log

- Read `Current state` before you start any work.
- After you finish one plan step (one `- [ ]` checkbox), add one entry at the bottom of `Completed steps`.
- Also tick that checkbox in the plan file in the same change.
- Put the log entry and the plan checkbox in the same commit as the step.
- Never edit or delete older entries. If a correction is needed, add a new entry.
- Keep each entry to five lines. Use the exact field names below.
- If a step fails or is skipped, still add an entry and say so in `Result`.

Entry template:

```md
### YYYY-MM-DD — Task N, Step M — done
- **Changed:** one sentence on what is different now.
- **Files:** files added or changed.
- **Checks:** the command you ran and its result.
- **Next:** the next unchecked plan step.
```

## When the user asks for the next step

- Do NOT start the work.
- Read `Current state`. Then write only the reply below. Do not edit files or run commands.
- Keep the reply short. Use simple English and short sentences. Do not use jargon.

The reply has these parts, in this order:

1. **Overview** — What is done. The next step in 1–3 short sentences. What comes after it. Any blocker.
2. **Effort** — Pick ONE word from the scale below. Give the word, one sentence that says why, and the level of the step that comes after the next step. Do not use a table.
   - Instant: run a command or read a file, 1–5 minutes. No code changes.
   - Balanced: one small, clear change. 10–20 minutes.
   - High: several files or a bigger change. 30–60 minutes.
   - Max: a whole task with tests and many moving parts. 1–3 hours.
   - Ultra: very large or risky work, or work that needs Windows or manual checks. Half a day or more.
3. **Time** — One short line with a range in minutes or hours for the next step. One line for the rest of the task. One line for the rest of the plan (rough).
4. **Plan** — The steps that follow, one line each, no detail.

## Current state

- **Last updated:** 2026-12-23
- **Last completed:** Task 11, Step 5 — Commit (`add CI, Pages deployment, and draft release workflows`). Task 11 is done.
- **Next step:** Task 3, Step 1 — Write failing unit tests (`crates/msp-windows`, `translate.rs` and `inject.rs` tests).
- **Blocked on:** Windows machine. Task 3 is on hold at the user's request (2026-12-23) because its tests link Windows system libraries and cannot build or run in this Linux VM. Task 11 was done ahead of Tasks 3–10 on the user's request: the user keeps the existing static site at the repo root for now, so `ci.yml` has only the `core` job and `deploy-site.yml` stages the root files instead of `apps/site/dist`.
- **Branch:** `freebuff/db07caea391e6ac1a26d0ea7` (based on `rewrite/rust-native`; PR target is `rewrite/rust-native`)

## Next step in detail

1. When the user says to start Task 3 on Windows, open the plan file and go to `Task 3: Windows translation and replacement input batch`.
2. Do Step 1: add `crates/msp-windows` to the workspace `Cargo.toml`, create its `Cargo.toml` and `src/lib.rs`, and write `src/translate.rs` and `src/inject.rs` with the `#[cfg(test)]` modules from the plan. This crate uses `windows-sys` and is built on Windows only, so `cargo test -p msp-windows` cannot run in this Linux VM.
3. Add a log entry for each step you finish and tick its checkbox in the plan.

## Completed steps

### 2026-12-22 — Planning (before Task 1) — done
- **Changed:** Added the design spec and this 12-task implementation plan. One audit pass ran and its findings were applied to both documents.
- **Files:** `docs/superpowers/specs/2026-12-22-msp-rust-rewrite-design.md`, `docs/superpowers/plans/2026-12-22-msp-rust-rewrite.md`, `docs/superpowers/plans/2026-12-22-msp-rust-rewrite-progress.md`.
- **Checks:** No build or test was possible. No product code exists yet.
- **Next:** Task 1, Step 1.

### 2026-12-23 — Task 1, Step 1 — done
- **Changed:** Added the failing engine and settings tests that define the gesture state machine behavior.
- **Files:** `crates/msp-core/tests/engine.rs`.
- **Checks:** Not run. The `msp-core` crate does not exist yet; the tests cannot compile until Task 1, Step 3.
- **Next:** Task 1, Step 2 — Run tests to verify failure.

### 2026-12-23 — Task 1, Step 2 — done
- **Changed:** Ran the test command before the workspace and crate existed.
- **Files:** none.
- **Checks:** `cargo test -p msp-core` failed with exit 101: no `Cargo.toml` found. Rust was missing in the VM, so stable 1.100.1 with rustfmt and clippy was installed first.
- **Next:** Task 1, Step 3 — Implement workspace, settings, and engine.

### 2026-12-23 — Task 1, Step 3 — done
- **Changed:** Added the Rust workspace and the `msp-core` settings and gesture engine.
- **Files:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`, `crates/msp-core/Cargo.toml`, `crates/msp-core/src/lib.rs`, `crates/msp-core/src/settings.rs`, `crates/msp-core/src/engine.rs`.
- **Checks:** Not run in this step. `serde` and `serde_json` are left out for now because Cargo warns about unused dependencies; Task 2 adds them with the store.
- **Next:** Task 1, Step 4 — Run tests and lints.

### 2026-12-23 — Task 1, Step 4 — done
- **Changed:** Ran tests, the release benchmark, clippy, and rustfmt; all pass.
- **Files:** `crates/msp-core/src/lib.rs`, `crates/msp-core/src/settings.rs`, `crates/msp-core/tests/engine.rs` (rustfmt only).
- **Checks:** `cargo test -p msp-core` 12 passed, 1 ignored; `cargo test -p msp-core --release hot_path_budget -- --ignored --nocapture` ok; `cargo clippy -p msp-core --all-targets -- -D warnings` exit 0; `cargo fmt --check` exit 0.
- **Next:** Task 1, Step 5 — Commit.

### 2026-12-23 — Task 1, Step 5 — done
- **Changed:** Committed the Task 1 workspace, settings, and engine with these log entries.
- **Files:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`, `crates/msp-core`.
- **Checks:** Commit created; `git status` clean after the commit.
- **Next:** Task 2, Step 1 — Write failing store tests.

### 2026-12-23 — Task 2, Step 1 — done
- **Changed:** Added six failing store tests for settings persistence, and the `serde`, `serde_json`, and `tempfile` dependencies.
- **Files:** `crates/msp-core/tests/store.rs`, `crates/msp-core/Cargo.toml`, `Cargo.lock`.
- **Checks:** `cargo test -p msp-core --test store` fails as expected: unresolved imports `msp_core::SettingsStore` and `msp_core::StoreError`.
- **Next:** Task 2, Step 2 — Run tests to verify failure.

### 2026-12-23 — Task 2, Step 3 — done
- **Changed:** Added the durable settings store with atomic temp-file save, validation before write, and defaults fallback on load; `Settings` now has camelCase serde derives.
- **Files:** `crates/msp-core/src/store.rs`, `crates/msp-core/src/settings.rs`, `crates/msp-core/src/lib.rs`.
- **Checks:** `cargo test -p msp-core` 18 passed (12 + 6 store), 1 ignored; `cargo clippy -p msp-core --all-targets -- -D warnings` exit 0; `cargo fmt --check` exit 0.
- **Next:** Task 2, Step 4 — Run tests and clippy.

### 2026-12-23 — Task 2, Step 5 — done
- **Changed:** Confirmed Task 2 is committed; the store code and its log entries were already in `2070629` (`persist MSP settings atomically`), so only the checkbox and this log entry were added. Task 2 is done.
- **Files:** none new; `crates/msp-core` was already committed.
- **Checks:** `git status` clean; `2070629` and `bf512ab` are on `origin/rewrite/rust-native`.
- **Next:** Task 3, Step 1 — Write failing unit tests.

### 2026-12-23 — Task 2, Step 2 — done
- **Changed:** Ran the store tests and confirmed they fail before the store exists.
- **Files:** none.
- **Checks:** `cargo test -p msp-core --test store` exits 101 with unresolved imports `msp_core::SettingsStore` and `msp_core::StoreError`.
- **Next:** Task 2, Step 3 — Implement store.

### 2026-12-23 — Task 2, Step 4 — done
- **Changed:** Ran the core tests and clippy again after the store implementation; all pass.
- **Files:** none.
- **Checks:** `cargo test -p msp-core` exit 0: 18 passed (12 engine + 6 store), 1 ignored; `cargo clippy -p msp-core --all-targets -- -D warnings` exit 0, no warnings.
- **Next:** Task 2, Step 5 — Commit.

### 2026-12-23 — Task 11, Step 1 — done
- **Changed:** Added `ci.yml` with the `core` job only; the planned `web` and `windows` jobs are left out for now because the pnpm workspace and `apps/` does not exist yet.
- **Files:** `.github/workflows/ci.yml`.
- **Checks:** YAML parses with `pnpm dlx js-yaml` (exit 0). Not run on GitHub yet.
- **Next:** Task 11, Step 2 — Write `deploy-site.yml`.

### 2026-12-23 — Task 11, Step 2 — done
- **Changed:** Added `deploy-site.yml` to deploy the existing static site at the repo root; it stages `index.html`, `favicon.svg`, and `CNAME` into `_site` instead of the planned `apps/site/dist`, which does not exist.
- **Files:** `.github/workflows/deploy-site.yml`.
- **Checks:** YAML parses with `pnpm dlx js-yaml` (exit 0). Not run on GitHub; the Pages source must be set to GitHub Actions.
- **Next:** Task 11, Step 3 — Write `release.yml`.

### 2026-12-23 — Task 11, Step 3 — done
- **Changed:** Added `release.yml` with the tag/version check, frontend build, tests, `tauri-action` draft release, and stable `MSP-Setup.exe` asset copy, per plan.
- **Files:** `.github/workflows/release.yml`.
- **Checks:** YAML parses with `pnpm dlx js-yaml` (exit 0). It runs only on `v*` tags and cannot run until `apps/desktop` exists.
- **Next:** Task 11, Step 4 — Validate YAML and mirror local checks.

### 2026-12-23 — Task 11, Step 4 — done
- **Changed:** Validated all three workflow files and ran the local `core` job checks on this Linux VM.
- **Files:** none.
- **Checks:** `pnpm dlx js-yaml` exit 0 for all three; `cargo test -p msp-core` passed; `cargo clippy -p msp-core --all-targets -- -D warnings` exit 0. GitHub-hosted runs are still pending.
- **Next:** Task 11, Step 5 — Commit.

### 2026-12-23 — Task 11, Step 5 — done
- **Changed:** Committed the three workflows with the Task 11 log entries and checkboxes; the commit is pushed to `freebuff/db07caea391e6ac1a26d0ea7`. Task 11 is done.
- **Files:** `.github/workflows/ci.yml`, `.github/workflows/deploy-site.yml`, `.github/workflows/release.yml`, plan, progress log.
- **Checks:** Commit created; push to `freebuff/db07caea391e6ac1a26d0ea7` done; `git status` clean.
- **Next:** Task 3, Step 1 — Write failing unit tests, on hold until a Windows machine is available.
