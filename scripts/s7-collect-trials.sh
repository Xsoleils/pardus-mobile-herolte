#!/usr/bin/env bash
# Controlled reboot & boot/resource trial collector for Samsung Galaxy S7 (herolte)
# SAFETY: NEVER reboots autonomously. Requires BOTH --approve-reboot AND CONFIRM_REBOOT=YES.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

S7_SSH_TARGET="${S7_SSH_TARGET:-root@10.15.19.82}"
TRIALS="${TRIALS:-10}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/results}"
SAMPLE_DURATION_S="${SAMPLE_DURATION_S:-10}"
BOOT_TIMEOUT_S="${BOOT_TIMEOUT_S:-180}"
SETTLE_S="${SETTLE_S:-5}"
BOOT_METHOD="${BOOT_METHOD:-ssh-reboot}"
SYSTEM_CONFIG="${SYSTEM_CONFIG:-}"
SSH_CONNECT_TIMEOUT="${SSH_CONNECT_TIMEOUT:-5}"
APPROVE_REBOOT=0

BOOT_CSV_HEADER="trial_number,timestamp_utc,method,boot_completion_definition,system_config,kernel_s,userspace_s,graphical_target_s,total_s,failed_units,anomalies"
SHELL_CSV_HEADER="trial_number,timestamp_utc,state,sample_duration_s,pid,vm_rss_kb,pss_kb,cpu_pct,soc_temp_c,notes"
BOOT_DEF="systemd graphical.target reached + systemctl is-system-running"

usage() {
  cat <<'EOF'
Usage: CONFIRM_REBOOT=YES s7-collect-trials.sh --approve-reboot [OPTIONS]

Executes independent reboot trials on Samsung Galaxy S7 (herolte) and appends
real measured rows to boot_trials.csv and shell_resource_trials.csv.

Safety Guardrail (MANDATORY):
  Both --approve-reboot AND environment variable CONFIRM_REBOOT=YES must be set.
  Without both, this script refuses to reboot and exits non-zero.

Options:
  --approve-reboot         Explicitly authorize device reboot cycles
  --trials <N>             Number of boot trials to collect (default: 10)
  --target <user@host>     SSH target (default: $S7_SSH_TARGET or root@10.15.19.82)
  --out-dir <dir>          Output directory for CSVs (default: <repo>/results)
  --sample-duration <s>    Post-boot idle shell sample window in seconds (default: 10)
  --boot-timeout <s>       Max wait per boot for SSH + graphical.target (default: 180)
  --settle-s <s>           Post-graphical settle delay before telemetry (default: 5)
  --method <label>         Method column label (default: ssh-reboot)
  --system-config <label>  Override system_config column label
  -h, --help               Show this help message
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --approve-reboot)
      APPROVE_REBOOT=1
      shift 1
      ;;
    --trials)
      [ "$#" -ge 2 ] || { echo "Error: --trials requires an argument" >&2; exit 2; }
      TRIALS="$2"
      shift 2
      ;;
    --target)
      [ "$#" -ge 2 ] || { echo "Error: --target requires an argument" >&2; exit 2; }
      S7_SSH_TARGET="$2"
      shift 2
      ;;
    --out-dir)
      [ "$#" -ge 2 ] || { echo "Error: --out-dir requires an argument" >&2; exit 2; }
      OUT_DIR="$2"
      shift 2
      ;;
    --sample-duration)
      [ "$#" -ge 2 ] || { echo "Error: --sample-duration requires an argument" >&2; exit 2; }
      SAMPLE_DURATION_S="$2"
      shift 2
      ;;
    --boot-timeout)
      [ "$#" -ge 2 ] || { echo "Error: --boot-timeout requires an argument" >&2; exit 2; }
      BOOT_TIMEOUT_S="$2"
      shift 2
      ;;
    --settle-s)
      [ "$#" -ge 2 ] || { echo "Error: --settle-s requires an argument" >&2; exit 2; }
      SETTLE_S="$2"
      shift 2
      ;;
    --method)
      [ "$#" -ge 2 ] || { echo "Error: --method requires an argument" >&2; exit 2; }
      BOOT_METHOD="$2"
      shift 2
      ;;
    --system-config)
      [ "$#" -ge 2 ] || { echo "Error: --system-config requires an argument" >&2; exit 2; }
      SYSTEM_CONFIG="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: Unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

# Mandatory double-confirmation safety gate
if [ "$APPROVE_REBOOT" -ne 1 ] || [ "${CONFIRM_REBOOT:-}" != "YES" ]; then
  cat >&2 <<EOF
REFUSED: Autonomous device reboot is blocked by safety policy.
Both explicit controls are required to run reboot trials on '$S7_SSH_TARGET':
  1. CLI flag: --approve-reboot
  2. Env var : CONFIRM_REBOOT=YES
Example:
  CONFIRM_REBOOT=YES bash scripts/s7-collect-trials.sh --approve-reboot --trials 10
No reboot command was sent and no CSV files were modified.
EOF
  exit 2
fi

for num_name in TRIALS SAMPLE_DURATION_S BOOT_TIMEOUT_S SETTLE_S; do
  num_val="${!num_name}"
  case "$num_val" in
    ''|*[!0-9]*)
      echo "Error: $num_name must be a non-negative integer (got '$num_val')" >&2
      exit 2
      ;;
  esac
done

if [ "$TRIALS" -lt 1 ] || [ "$SAMPLE_DURATION_S" -lt 1 ] || [ "$BOOT_TIMEOUT_S" -lt 10 ]; then
  echo "Error: require TRIALS >= 1, SAMPLE_DURATION_S >= 1, BOOT_TIMEOUT_S >= 10" >&2
  exit 2
fi

sanitize_csv() {
  printf '%s' "$1" | tr '\r\n,' '   ' | sed 's/[[:space:]]\+/ /g; s/^ //; s/ $//'
}

SSH_OPTS=(
  -n
  -o BatchMode=yes
  -o "ConnectTimeout=$SSH_CONNECT_TIMEOUT"
)

if ! ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" "true" >/dev/null 2>&1; then
  echo "Error: Target '$S7_SSH_TARGET' is unreachable over SSH. Aborting without changes." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
BOOT_CSV="$OUT_DIR/boot_trials.csv"
SHELL_CSV="$OUT_DIR/shell_resource_trials.csv"

ensure_csv_header() {
  local path="$1"
  local expected="$2"
  if [ ! -f "$path" ] || [ ! -s "$path" ]; then
    printf '%s\n' "$expected" >"$path"
  else
    local current
    current="$(head -n 1 "$path" | tr -d '\r')"
    if [ "$current" != "$expected" ]; then
      echo "Error: Header mismatch in $path" >&2
      echo "Expected: $expected" >&2
      echo "Found   : $current" >&2
      exit 1
    fi
  fi
}

ensure_csv_header "$BOOT_CSV" "$BOOT_CSV_HEADER"
ensure_csv_header "$SHELL_CSV" "$SHELL_CSV_HEADER"

if [ -z "$SYSTEM_CONFIG" ]; then
  SYSTEM_CONFIG="$(ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" \
    "LC_ALL=C uname -r | awk '{printf \"herolte-pardus23-%s\", \$1}'" 2>/dev/null || echo "herolte-pardus23")"
fi
CLEAN_SYSTEM_CONFIG="$(sanitize_csv "$SYSTEM_CONFIG")"
CLEAN_METHOD="$(sanitize_csv "$BOOT_METHOD")"
CLEAN_BOOT_DEF="$(sanitize_csv "$BOOT_DEF")"

parse_systemd_analyze() {
  awk '
    function to_secs(str,    n, i, tok, total) {
      total = 0.0
      gsub(/^[[:space:]]+|[[:space:]]+$/, "", str)
      n = split(str, tok, /[[:space:]]+/)
      for (i = 1; i <= n; i++) {
        if (tok[i] ~ /min$/) { gsub(/min$/, "", tok[i]); total += tok[i] * 60.0 }
        else if (tok[i] ~ /m$/) { gsub(/m$/, "", tok[i]); total += tok[i] * 60.0 }
        else if (tok[i] ~ /ms$/) { gsub(/ms$/, "", tok[i]); total += tok[i] / 1000.0 }
        else if (tok[i] ~ /s$/) { gsub(/s$/, "", tok[i]); total += tok[i] + 0.0 }
      }
      return total
    }
    /Startup finished in/ {
      line = $0
      sub(/^.*Startup finished in[[:space:]]+/, "", line)
      k_str = line; sub(/[[:space:]]*\(kernel\).*$/, "", k_str)
      u_str = line; sub(/^.*\+[[:space:]]*/, "", u_str); sub(/[[:space:]]*\(userspace\).*$/, "", u_str)
      t_str = line; sub(/^.*=[[:space:]]*/, "", t_str)
      kernel_s = to_secs(k_str)
      userspace_s = to_secs(u_str)
      total_s = to_secs(t_str)
      have_startup = 1
    }
    /graphical\.target reached after/ {
      g_str = $0
      sub(/^.*graphical\.target reached after[[:space:]]+/, "", g_str)
      sub(/[[:space:]]+in userspace.*$/, "", g_str)
      graphical_s = to_secs(g_str)
      have_graphical = 1
    }
    END {
      if (have_startup) {
        printf "%.3f %.3f %.3f %.3f\n", kernel_s, userspace_s, (have_graphical ? graphical_s : userspace_s), total_s
      } else {
        print "NA NA NA NA"
      }
    }
  '
}

REMOTE_POSTBOOT_TELEMETRY="$(cat <<'REMOTE_EOF'
set -u
export LC_ALL=C
SAMPLE_DURATION_S="${1:-10}"

echo "boot_id=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null || echo unknown)"
echo "sys_running=$(systemctl is-system-running 2>/dev/null || echo unknown)"
echo "graphical_active=$(systemctl is-active graphical.target 2>/dev/null || echo unknown)"
echo "failed_count=$(systemctl --failed --no-legend --plain 2>/dev/null | awk 'NF>0{c++} END{print c+0}')"
failed_list="$(systemctl --failed --no-legend --plain 2>/dev/null | awk 'NF>0{printf "%s ", $1}' | sed 's/ $//')"
echo "failed_list=${failed_list:-none}"

for svc in pardus-mobile lxc@android android-mount herolte-bluetooth bluetooth ofono ssh; do
  st="$(systemctl is-active "$svc" 2>/dev/null || true)"
  echo "svc_${svc}=${st:-unknown}"
done

analyze_out="$(systemd-analyze 2>&1 || true)"
printf 'analyze_line=%s\n' "$(printf '%s' "$analyze_out" | tr '\n' '|' | sed 's/|$//')"

SHELL_PID="$(pgrep -f '/usr/bin/pardus-pure-shell' 2>/dev/null | head -n 1 || true)"
if [ -z "$SHELL_PID" ] && command -v pidof >/dev/null 2>&1; then
  SHELL_PID="$(pidof pardus-pure-shell 2>/dev/null | awk '{print $1}' || true)"
fi

if [ -z "$SHELL_PID" ] || [ ! -r "/proc/$SHELL_PID/stat" ]; then
  echo "pid=NOT_FOUND"
  exit 0
fi

CLK_TCK="$(getconf CLK_TCK 2>/dev/null || echo 100)"
STAT_1="$(cat "/proc/$SHELL_PID/stat" 2>/dev/null || true)"
UPTIME_1="$(awk '{print $1}' /proc/uptime 2>/dev/null || echo 0)"
sleep "$SAMPLE_DURATION_S"
if [ ! -r "/proc/$SHELL_PID/stat" ]; then
  echo "pid=$SHELL_PID"
  echo "shell_err=exited_during_sample"
  exit 0
fi
STAT_2="$(cat "/proc/$SHELL_PID/stat" 2>/dev/null || true)"
UPTIME_2="$(awk '{print $1}' /proc/uptime 2>/dev/null || echo 0)"

VM_RSS_KB="$(awk '/^VmRSS:/ {print $2}' "/proc/$SHELL_PID/status" 2>/dev/null || echo NA)"
PSS_SOURCE="NA"
PSS_KB="NA"
if [ -r "/proc/$SHELL_PID/smaps_rollup" ]; then
  PSS_KB="$(awk '/^Pss:/ {print $2}' "/proc/$SHELL_PID/smaps_rollup" 2>/dev/null || echo NA)"
  [ -n "$PSS_KB" ] && [ "$PSS_KB" != "NA" ] && PSS_SOURCE="smaps_rollup"
elif [ -r "/proc/$SHELL_PID/smaps" ]; then
  PSS_KB="$(awk '/^Pss:/ {s+=$2; found=1} END {if (found) print s; else print "NA"}' "/proc/$SHELL_PID/smaps" 2>/dev/null || echo NA)"
  [ -n "$PSS_KB" ] && [ "$PSS_KB" != "NA" ] && PSS_SOURCE="smaps"
fi

TICKS_1="$(printf '%s\n' "$STAT_1" | awk '{sub(/^.*\) /, ""); print $12 + $13}')"
TICKS_2="$(printf '%s\n' "$STAT_2" | awk '{sub(/^.*\) /, ""); print $12 + $13}')"
CPU_PCT="$(awk -v t1="$TICKS_1" -v t2="$TICKS_2" -v u1="$UPTIME_1" -v u2="$UPTIME_2" -v hz="$CLK_TCK" \
  'BEGIN { du = u2 - u1; if (du <= 0 || hz <= 0) { print "NA" } else { printf "%.2f", 100.0 * (t2 - t1) / (hz * du) } }')"

SOC_TEMP_C="$(
  for z in /sys/class/thermal/thermal_zone*; do
    [ -d "$z" ] || continue
    t="$(cat "$z/type" 2>/dev/null || echo unknown)"
    v="$(cat "$z/temp" 2>/dev/null || echo NA)"
    printf '%s %s\n' "$t" "$v"
  done | awk '
    $2 ~ /^[0-9-]+$/ {
      val = ($2 > 200 || $2 < -200) ? $2 / 1000.0 : $2 + 0.0
      if ($1 ~ /^therm_zone/) {
        if (!has_soc || val > soc_max) soc_max = val
        has_soc = 1
      }
      if (!has_any) { first_val = val; has_any = 1 }
    }
    END {
      if (has_soc) printf "%.1f", soc_max
      else if (has_any) printf "%.1f", first_val
      else print "NA"
    }'
)"

echo "pid=$SHELL_PID"
echo "vm_rss_kb=${VM_RSS_KB:-NA}"
echo "pss_kb=${PSS_KB:-NA}"
echo "pss_source=$PSS_SOURCE"
echo "cpu_pct=$CPU_PCT"
echo "soc_temp_c=$SOC_TEMP_C"
REMOTE_EOF
)"

echo "=== Starting $TRIALS controlled reboot trial(s) on $S7_SSH_TARGET ==="

for ((i = 1; i <= TRIALS; i++)); do
  prev_boot_id="$(ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" "cat /proc/sys/kernel/random/boot_id" 2>/dev/null || echo "unknown")"
  trial_ts_utc="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "[Trial $i/$TRIALS] Triggering reboot (prev_boot_id=$prev_boot_id) at $trial_ts_utc ..."

  ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" "systemctl reboot || reboot" >/dev/null 2>&1 || true

  # Wait briefly for disconnect/reboot initiation
  sleep 6

  deadline=$(($(date +%s) + BOOT_TIMEOUT_S))
  ready=0
  new_boot_id=""
  while [ "$(date +%s)" -lt "$deadline" ]; do
    probe_state="$(ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" \
      'LC_ALL=C; bid=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null || echo unknown); g=$(systemctl is-active graphical.target 2>/dev/null || echo inactive); a=$(systemd-analyze 2>&1 | head -n1 || true); printf "%s|%s|%s\n" "$bid" "$g" "$a"' \
      2>/dev/null || true)"
    if [ -n "$probe_state" ]; then
      IFS='|' read -r new_boot_id g_state analyze_head <<<"$probe_state"
      if [ -n "$new_boot_id" ] && [ "$new_boot_id" != "$prev_boot_id" ] && [ "$g_state" = "active" ] \
         && printf '%s' "$analyze_head" | grep -q "Startup finished in"; then
        ready=1
        break
      fi
    fi
    sleep 3
  done

  if [ "$ready" -ne 1 ]; then
    echo "Error: Trial $i/$TRIALS timed out waiting for SSH + graphical.target within ${BOOT_TIMEOUT_S}s" >&2
    exit 1
  fi

  if [ "$SETTLE_S" -gt 0 ]; then
    sleep "$SETTLE_S"
  fi

  telemetry_out="$(
    printf '%s\n' "$REMOTE_POSTBOOT_TELEMETRY" | ssh -o BatchMode=yes -o "ConnectTimeout=$SSH_CONNECT_TIMEOUT" "$S7_SSH_TARGET" "bash -s -- '$SAMPLE_DURATION_S'"
  )"

  get_tval() {
    printf '%s\n' "$telemetry_out" | awk -F= -v k="$1" '$1 == k {sub(/^[^=]*=/, ""); print; exit}'
  }

  analyze_joined="$(get_tval analyze_line | tr '|' '\n')"
  read -r kernel_s userspace_s graphical_s total_s <<<"$(printf '%s\n' "$analyze_joined" | parse_systemd_analyze)"
  failed_units="$(get_tval failed_count)"
  failed_list="$(get_tval failed_list)"

  anomalies=()
  if [ "$new_boot_id" = "$prev_boot_id" ]; then
    anomalies+=("boot_id_unchanged")
  fi
  if [ "${failed_units:-0}" -gt 0 ]; then
    anomalies+=("failed_units:${failed_list}")
  fi
  for svc in pardus-mobile lxc@android android-mount herolte-bluetooth bluetooth ofono ssh; do
    st="$(get_tval "svc_${svc}")"
    if [ "$st" != "active" ]; then
      anomalies+=("${svc}=${st}")
    fi
  done

  pid="$(get_tval pid)"
  if [ -z "$pid" ] || [ "$pid" = "NOT_FOUND" ]; then
    anomalies+=("pardus-pure-shell_missing")
  fi

  if [ "${#anomalies[@]}" -eq 0 ]; then
    anomaly_str="none"
  else
    anomaly_str="$(sanitize_csv "${anomalies[*]}")"
  fi

  boot_existing="$(awk 'NR > 1 && NF > 0 {c++} END {print c+0}' "$BOOT_CSV")"
  boot_trial_num=$((boot_existing + 1))
  printf '%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s\n' \
    "$boot_trial_num" "$trial_ts_utc" "$CLEAN_METHOD" "$CLEAN_BOOT_DEF" "$CLEAN_SYSTEM_CONFIG" \
    "$kernel_s" "$userspace_s" "$graphical_s" "$total_s" "${failed_units:-0}" "$anomaly_str" >>"$BOOT_CSV"
  echo "[Trial $i/$TRIALS] Boot recorded: kernel=${kernel_s}s userspace=${userspace_s}s graphical=${graphical_s}s total=${total_s}s failed=${failed_units} anomalies=${anomaly_str}"

  vm_rss_kb="$(get_tval vm_rss_kb)"
  pss_kb="$(get_tval pss_kb)"
  pss_source="$(get_tval pss_source)"
  cpu_pct="$(get_tval cpu_pct)"
  soc_temp_c="$(get_tval soc_temp_c)"
  shell_err="$(get_tval shell_err)"

  if [ -n "$pid" ] && [ "$pid" != "NOT_FOUND" ] && [ -z "$shell_err" ] \
     && printf '%s' "$vm_rss_kb" | grep -Eq '^[0-9]+$' \
     && printf '%s' "$cpu_pct" | grep -Eq '^[0-9]+(\.[0-9]+)?$'; then
    shell_existing="$(awk 'NR > 1 && NF > 0 {c++} END {print c+0}' "$SHELL_CSV")"
    shell_trial_num=$((shell_existing + 1))
    shell_notes="$(sanitize_csv "post-boot-trial-${boot_trial_num}; pss_source=${pss_source}")"
    shell_ts_utc="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    printf '%s,%s,%s,%s,%s,%s,%s,%s,%s,%s\n' \
      "$shell_trial_num" "$shell_ts_utc" "idle" "$SAMPLE_DURATION_S" \
      "$pid" "$vm_rss_kb" "${pss_kb:-NA}" "$cpu_pct" "${soc_temp_c:-NA}" "$shell_notes" >>"$SHELL_CSV"
    echo "[Trial $i/$TRIALS] Shell telemetry recorded: pid=$pid VmRSS=${vm_rss_kb}kB PSS=${pss_kb}kB CPU=${cpu_pct}% SoC=${soc_temp_c}C"
  else
    echo "[Trial $i/$TRIALS] Warning: skipped shell_resource_trials.csv row (pid=${pid:-missing} err=${shell_err:-none})" >&2
  fi
done

if [ -f "$SCRIPT_DIR/summarize-trials.py" ] && command -v python3 >/dev/null 2>&1; then
  echo ""
  python3 "$SCRIPT_DIR/summarize-trials.py" --results-dir "$OUT_DIR"
fi
