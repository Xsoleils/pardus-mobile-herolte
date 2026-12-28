# Pardus Mobile — AI Collaboration Workflow (`v1.1`)

> **Core Principle:** *"When human input is required on one task, engineering does not stall — but human authority is never silently bypassed, and unverified claims are never recorded as facts."*

## 1. Roles & Attribution
- **Soleil (Project Owner):** Defines the platform vision (modular Pardus mobile OS beyond a single S7 port), approves the dual-track kernel strategy (Halium 11 / Linux `3.18.140` baseline + separate Exynos 8890 Mainline research), sets UI/UX direction (Matte Slate & Rose ricing), performs physical Samsung Galaxy S7 setup and live hardware/touchscreen observations, enforces `BOOT`/`RECOVERY`/`backups/` safety boundaries, and governs the GPT + Gemini review loop.
- **GPT (Architect & Critical Reviewer):** Audits diffs, security boundaries, and TÜBİTAK 2204-A scientific/evidence rigor; sets sprint priorities and acceptance criteria; gates routine commits/pushes and risky hardware diagnostics.
- **Gemini (Executor & Technical Verifier):** Performs Rust/GTK/Python implementation, WSL2 ARM64 cross-builds, automated tests (`cargo test`, `clippy`), QEMU Debian 13 verification, and read-only device diagnostics (`Geminiden:` prefix in shared chat). AI-generated code and automation must never be misattributed as manually written by the project owner, and project-owner decisions/physical tests must be credited accurately.

## 2. Evidence-First & Honesty Rules
- **Verifiable Evidence Only:** Every technical claim must cite reproducible evidence (test output, log, screenshot, commit hash, or `SHA-256`).
- **No Premature Completion:** Features not yet verified on physical hardware (e.g., physical touchscreen lock unlock, live WPA2 password entry on S7) remain explicitly marked as open/unverified.
- **QEMU Boundary:** QEMU Debian 13 (`qemu/arm64-virt`) verifies userspace, schema, D-Bus/Wayland (`phoc`) behavior, and honest absent-hardware handling; it is **never** presented as proof of a second physical device.
- **Dual-Track Kernel Boundary:** Halium 11 / Linux `3.18.140` is preserved as the working hardware baseline; Exynos 8890 Mainline Linux is tracked strictly as a separate research track.

## 3. Task Lifecycle States
Every tracked task carries: `TASK_ID`, `TASK_NAME`, `STATUS`, `GOAL`, `SCOPE`, `FILES_ALLOWED`, `FILES_FORBIDDEN`, `TESTS`, `SUCCESS_CRITERIA`, `RESULT`, `NEXT_TASK`.

States: `QUEUED` -> `RUNNING` -> `REVIEW_REQUIRED` -> `COMPLETED` (or `BLOCKED_WAITING_FOR_USER`, `WAITING_FOR_APPROVAL`, `WAITING_FOR_QUOTA`, `ERROR`).

## 4. Safety & Work Rules
1. If a task requires physical presence (e.g., tapping the lock screen or entering a live Wi-Fi password), mark it `BLOCKED_WAITING_FOR_USER`, preserve state/evidence, and switch to the next unblocked task.
2. **Permitted autonomously:** Read-only code/device inspection, `cargo fmt`/`clippy`/`test`, ARM64 cross-builds, documentation updates, and QEMU verification.
3. **Requires GPT review gate:** `git commit` and `git push` on `main` (with exact diff, test outputs, and `git status --short`), and any non-read-only hardware probe (e.g., UART/rfkill/HCI commands). *(Process note: docs commit `56c7e89` was pushed prior to GPT review; all subsequent `main` commits/pushes must pass GPT review first.)*
4. **Hard Forbidden (`AGENTS.md`):** Modifying `backups/`, writing `/dev/sda6` (`RECOVERY`), flashing `/dev/sda5` (`BOOT`) or `PARAM` without explicit per-turn approval, force-pushing, rebasing/rewriting history, or fabricating test/hardware results.

## 5. Standard Report Format
1. `Amaç ve Kabul Kriterleri`
2. `İncelenen / Değiştirilen Dosyalar`
3. `Test Komutları ve Gerçek Çıktılar`
4. `Git Durumu ve Diff`
5. `Bilinen Sorunlar / Doğrulanmamış İddialar`
6. `Sonraki Önerilen Tek Adım`
