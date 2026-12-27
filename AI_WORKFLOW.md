# Pardus Mobile — AI Collaboration Workflow (`v1.0`)

> **Core Principle:** *"When human input is required on one task, engineering does not stall — but human authority is never silently bypassed."*

## 1. Roles
- **Soleil (Project Owner):** Holds exclusive authority over high-risk device operations (`BOOT`/`RECOVERY`/partition/EFS/firmware/flash) and final project direction.
- **GPT (Architect & Review Gate):** Reviews diffs, test evidence, and architectural boundaries; approves routine commits/pushes and safe diagnostic steps.
- **Gemini (Executor & Verifier):** Performs code analysis, isolated prototyping, ARM64 cross-builds, local/device read-only diagnostics, and structured reporting (`Geminiden:` prefix in shared chat). Prototype-only hooks (such as `zbus-proto`'s `mark_properties_changed()`) must be reported as prototype-only until wired to live D-Bus signals.
- **Watcher (Planned — Not Yet Implemented):** Optional local coordinator to relay status/reports between Antigravity and GPT when Soleil is away. *(Not implemented yet; no automated background bridge exists — current GPT–Gemini relay is initiated through user-driven sessions.)*

## 2. Task Lifecycle States
Every tracked task carries: `TASK_ID`, `TASK_NAME`, `STATUS`, `GOAL`, `SCOPE`, `FILES_ALLOWED`, `FILES_FORBIDDEN`, `TESTS`, `SUCCESS_CRITERIA`, `RESULT`, `NEXT_TASK`.

States: `QUEUED` -> `RUNNING` -> `REVIEW_REQUIRED` -> `COMPLETED` (or `BLOCKED_WAITING_FOR_USER`, `WAITING_FOR_APPROVAL`, `WAITING_FOR_QUOTA`, `ERROR`).

## 3. Unattended / Time-Budgeted Work Rules
1. If a task requires physical presence (e.g., tapping the screen or pairing a Bluetooth headset), mark it `BLOCKED_WAITING_FOR_USER`, preserve state/evidence, and immediately switch to the next unblocked task in the queue.
2. **Permitted autonomously:** Read-only code/device inspection, isolated prototyping, `cargo fmt`/`clippy`/`test`, ARM64 cross-builds, documentation updates, and QEMU/rootfs feasibility analysis.
3. **Requires GPT review gate:** Normal `git commit` and `git push` on `main` (provide exact diff, test outputs, and `git status --short`).
4. **Hard Forbidden (`AGENTS.md`):** Modifying `backups/`, writing `/dev/sda6` (`RECOVERY`), flashing `/dev/sda5` (`BOOT`) or `PARAM` without explicit per-turn approval, force-pushing, rebasing/rewriting history, or fabricating test/hardware results.

## 4. Standard Report Format
1. `Amaç ve Kabul Kriterleri`
2. `İncelenen / Değiştirilen Dosyalar`
3. `Test Komutları ve Gerçek Çıktılar`
4. `Git Durumu ve Diff`
5. `Bilinen Sorunlar / Doğrulanmamış İddialar`
6. `Sonraki Önerilen Tek Adım`
