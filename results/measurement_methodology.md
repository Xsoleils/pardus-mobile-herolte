# Galaxy S7 (`herolte`) Performance Measurement Methodology

## 1. Current Trial Status

- **Cold-Boot Trials (`results/boot_trials.csv`):** **COMPLETE (`n = 10`)** (`2026-12-25T15:21:35Z`–`15:31:06Z`, user-approved `ssh-reboot` trials on `herolte-pardus23-3.18.140-g71309f857e27-dirty`, `0` failed units across all 10 trials). `total_s` mean `26.288s`, median `27.474s`, stddev `4.056s`, min `14.762s`, max `28.125s` (`kernel_s` mean `2.744s`, `userspace_s` mean `23.544s`, `graphical_target_s` mean `23.182s`), exhibiting bimodal behavior between Trial 2 (`14.762s` total, `11.337s` `graphical.target`, `anomalies=none`) and Trials 1 and 3–10 (`27.356–28.125s` total, `24.245–25.031s` `graphical.target`, `herolte-bluetooth=activating` at sample time). Historical single-trial values (such as `14.258s` in `docs/DURUM.md` or `23.819s` from the pre-edit probe in `AUDIT/BASELINE.md`) remain excluded from `boot_trials.csv`.
- **Shell Resource Trials (`results/shell_resource_trials.csv`):** **COMPLETE `idle` series (`n = 15`); `interaction` state skipped by user choice (`n = 0`)**. Across 15 `idle` `10s` windows (`5` read-only probe trials `15:05:11Z`–`15:06:05Z` + `10` post-boot trials `15:22:39Z`–`15:32:09Z`): `VmRSS` mean `115,738.7 kB` (median `111,656.0 kB`, stddev `15,670.2 kB`, range `111,500.0–172,380.0 kB`), `PSS` mean `88,142.4 kB` (median `86,561.0 kB`, stddev `8,214.3 kB`, range `80,197.0–117,241.0 kB`, all via `smaps`), `CPU` mean `1.40%` (median `0.80%`, stddev `2.21%`, range `0.20–9.19%`), and `SoC` mean `43.3 °C` (median `45.0 °C`, stddev `3.5 °C`, range `39.0–48.0 °C`). Telemetry rows are appended solely by `scripts/s7-probe-readonly.sh --append-csv` or `scripts/s7-collect-trials.sh` when real measurements succeed on the live device.

---

## 2. Target Environment & Transport

- **Device:** Samsung Galaxy S7 Exynos (`SM-G930F` / `herolte`), Halium 11 (`Linux 3.18.140`), Pardus GNU/Linux 23 (`arm64`), `phoc 0.28.0` Wayland compositor, `pardus-pure-shell` (GTK3).
- **Primary SSH Target:** `S7_SSH_TARGET` defaults to `root@10.15.19.82` (USB RNDIS interface; `ssh s7` in local SSH client configurations may point to Wi-Fi `192.168.1.18`).
- **Locale Normalization:** Remote measurement commands execute under `LC_ALL=C` so decimal separators (`.` vs `,`) and `systemctl` column headers remain invariant across device locales.

---

## 3. Cold-Boot Completion Definition & Protocol

1. **Pre-Reboot Verification:** Record `/proc/sys/kernel/random/boot_id` and UTC timestamp before initiating reboot.
2. **Reboot Trigger (Gated):** `scripts/s7-collect-trials.sh` enforces a mandatory dual safety gate (`--approve-reboot` CLI flag **and** `CONFIRM_REBOOT=YES` environment variable) and exits non-zero without either.
3. **Boot Completion Criteria:** A trial is considered booted only when all three hold:
   - SSH responds (`BatchMode=yes`) and `/proc/sys/kernel/random/boot_id` differs from the pre-reboot `boot_id`.
   - `systemctl is-active graphical.target` reports `active`.
   - `systemd-analyze` finishes boot accounting (`Startup finished in ...`).
4. **Post-Graphical Settle Window:** Wait `SETTLE_S` (default `5s`), then extract:
   - `kernel_s`, `userspace_s`, `total_s` from `Startup finished in <K> (kernel) + <U> (userspace) = <T>`.
   - `graphical_target_s` from `graphical.target reached after <G> in userspace.`.
   - `failed_units` count from `systemctl --failed --no-legend --plain`.
   - `anomalies`: non-zero failed units, core service non-`active` states (`pardus-mobile`, `lxc@android`, `android-mount`, `herolte-bluetooth`, `bluetooth`, `ofono`, `ssh`), missing `pardus-pure-shell`, or unchanged `boot_id` (otherwise `none`).

---

## 4. `pardus-pure-shell` Resource & Thermal Methodology

### 4.1 Process Discovery (`15`-Character `comm` Truncation)
On Linux, `/proc/<PID>/comm` is truncated to `15` bytes (`TASK_COMM_LEN - 1`), so `pardus-pure-shell` (`17` chars) appears as `pardus-pure-she` and `pgrep -x pardus-pure-shell` fails to match. Both measurement scripts therefore match the full command line via `pgrep -f '/usr/bin/pardus-pure-shell'` with fallback `pidof pardus-pure-shell`.

### 4.2 Memory Footprint (`VmRSS` and `Pss` on Linux `3.18.140`)
- **`vm_rss_kb`:** Read directly from `VmRSS:` in `/proc/<PID>/status` (reported in KiB, labeled `kB` by procfs).
- **`pss_kb`:** Linux `3.18.140` lacks `/proc/<PID>/smaps_rollup` (introduced in Linux `4.14`). The scripts check `/proc/<PID>/smaps_rollup` first for portability, and fall back to summing all `^Pss:` entries in `/proc/<PID>/smaps` (`NA` only if neither is readable). The source used (`smaps_rollup`, `smaps`, or `NA`) is recorded in `notes`.

### 4.3 CPU Utilization (`cpu_pct` over `SAMPLE_DURATION_S`)
- Across a fixed sampling window `SAMPLE_DURATION_S` (default `10s`):
  - Read process ticks `T = utime + stime` (fields 14 and 15 of `/proc/<PID>/stat`, parsed after stripping `^.*\) ` so process names with spaces/parentheses cannot shift indices) at `t1` and `t2`.
  - Read monotonic system uptime `U` from `/proc/uptime` at `t1` and `t2`, and kernel tick rate `HZ = getconf CLK_TCK` (typically `100`).
  - Compute single-core Irix-mode CPU percentage:
    $$\text{cpu\_pct} = \frac{100 \cdot (T_2 - T_1)}{\text{HZ} \cdot (U_2 - U_1)}$$

### 4.4 Thermal Zone Separation (`soc_temp_c`)
On `herolte`, `/sys/class/thermal/thermal_zone0` is `max77854-fuelgauge` (~30–32 °C) and `thermal_zone7` is `battery`, whereas Exynos 8890 SoC temperatures reside on `thermal_zone1..5` (`type = therm_zone0..4`, typically 38–42 °C at idle). Scripts record the peak temperature across `therm_zone*` in °C (converting millidegrees when `|raw| > 200`), falling back to `thermal_zone0` only on hardware lacking `therm_zone*`.

### 4.5 Shell States (`idle` vs. `interaction`)
- **`idle`:** Display unlocked or locked, shell undisturbed for the full `SAMPLE_DURATION_S` window (no touch input, no drawer/shade/recents animation).
- **`interaction`:** Continuous operator touch interaction during `SAMPLE_DURATION_S` (opening/closing app drawer, typing search query, pulling notification shade, switching recents cards).

---

## 5. Statistical Aggregation (`scripts/summarize-trials.py`)

`scripts/summarize-trials.py` validates CSV headers and numeric cells without fabricating missing entries, computing per-metric:
- `n`: count of valid numeric observations (`PENDING` when `n = 0`; `PRELIMINARY` when `n = 1`).
- `mean`: arithmetic mean for `n >= 1`.
- `median`: median for `n >= 1`.
- `stddev`: sample standard deviation $s$ (`ddof = 1`, `statistics.stdev`) for `n >= 2`, rendered as `N/A` (`null` in JSON) when `n < 2`.
- `min`, `max`: extrema for `n >= 1`.
