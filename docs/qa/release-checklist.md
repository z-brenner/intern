# Intern v0.1.0-alpha.22 release checklist

**QA automation: PASS, including the update over alpha.14. Capture acceptance: PASS, by Claude Code under the maintainer's instruction to sign off on its own for this release only (no person looked at the capture). Publication and post-publication verification: pending/blocked until the release workflow and independent verification complete.**

- Commit: `2e6753ca9795b60ce612c23050854d3b776bb34d`
- Runner: `Windows/X64`
- Run: `52487148240` attempt `1`

| Status | Command | Exit code | Exact count/result |
|---|---|---:|---|
| pass | `npm run fixtures` | 0 | 21 gold fixtures |
| pass | `npm run check` | 0 | 103 Vitest files / 1304 passed, 1 skipped; TypeScript and Vite build passed |
| pass | `npm run test:e2e` | 0 | 109 Playwright tests; 1536x1024 capture written |
| pass | `cargo fmt --all -- --check` | 0 | workspace formatting |
| pass | `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 | workspace/all targets |
| pass | `cargo test --locked --workspace --all-targets` | 0 | 2217 Rust tests |
| pass | `npm run assets:verify -- --require-bundled` | 0 | 54 runtime files / 27 license files |
| pass | native `generated_fixtures` | 0 | 4 native fixture tests |
| pass | `npm run tauri build -- --bundles nsis -- --locked` | 0 | one NSIS installer |
| pass | `scripts/smoke-installer.ps1` | 0 | install, packaged worker PDF/OCR, uninstall, user-data retention |
| pass | `scripts/smoke-installer.ps1 -PreviousInstallerPath` | 0 | update over v0.1.0-alpha.14 with /UPDATE, its root llama.cpp build removed, empty folder after uninstall |
| pass | `scripts/run-model-evaluation.ps1` | 0 | 19 documents scored on Qwen3.5-9B-Q4_K_M.gguf; peak model RSS 5492 MB |
| pass | `scripts/validate-model-evaluation.mjs` | 0 | date/type/party/description accuracy and trap-date gates |

This QA workflow has read-only repository permissions and does not tag, push, or publish.

## Source and review evidence

Release PR #107 moves every version surface to alpha.22 and adds its notes; the one app change it ships since alpha.21 is the review reason "Party side unconfirmed" (#92). The recipient-as-sender check (PR #103) is not included: it changed no filed name on held-out set 13 (`bench/reports/heldout-real13-2026-12`). PR #107 merged after every check on its final head passed (`f2de853`).
QA artifact `intern-whole-product-qa-52487148240-1` (ID `18134501236`) was downloaded; its digest matched the one GitHub reports and all twelve manifest file SHA-256 digests were checked.
The original artifact correctly records rendered fidelity as pending; the review is recorded in `rendered-fidelity-signoff.json` and `fidelity-ledger.md`.
This checklist is a post-run review record, not a byte-for-byte replacement for the checklist bound by that original artifact manifest; its blank Vitest counts are filled from the run's log.

The release-input digest is `876fbb964907e2850f77d235f631512eb1a0f0b7f83ea46280882800bc3a648c`, recomputed on main with `scripts/hash-release-inputs.mjs` and equal to the one the run recorded.
Only files under `docs/qa/` change after that QA run.

## Model evaluation limits

The generated corpus passed its acceptance gates: 19 documents evaluated, 11 named, zero forbidden dates or parties. Date accuracy was 16/18, date-role accuracy 16/16, parties 15/19 and exact filenames 9/18: every count the same as alpha.21's QA, as expected with no engine change. QA scores the model's own readiness, not the app's 0.70 token gate.
The whole evaluation took 747.9 seconds on this runner, against 690.6 seconds in alpha.21's QA and 539.9 in alpha.20's, with the same engine and model; mean inference per document was 39.0 seconds against 36.1. The runner's CPU is not recorded, so this is most likely runner speed but is not confirmed.
Peak model RSS was 5,492 MB, against 5,494 MB in alpha.21's QA.
These checks do not reproduce a user's own documents or establish improved model accuracy.

## Installed upgrade

QA's own step, "Smoke test an update over v0.1.0-alpha.14", passed; its log is `logs/update-smoke.log` in the artifact.

## Capture review

Claude Code opened the fresh capture at full size and accepted it under the maintainer's instruction to sign off on its own for this release only; no person looked at it. It is byte for byte the accepted alpha.21 capture, which is expected since the one app change is not in this frame; that was checked from this run's image, and no previous release acceptance was carried forward.

## Remaining publication checks

- [ ] Release preflight after the QA-only record is committed.
- [ ] Release workflow, dispatched with `qa_run=52487148240`, verifies that run and publishes alpha.22 as latest.
- [ ] Downloaded assets, checksums, updater signature and provenance verified.
- [ ] Download page deployment verified.
