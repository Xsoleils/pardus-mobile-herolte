#!/usr/bin/env bash
# Read-only diagnostics and resource sampling for Samsung Galaxy S7 (herolte)
# Strictly read-only: never modifies device files, services, or power state.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

S7_SSH_TARGET="${S7_SSH_TARGET:-root@10.15.19.82}"
ADB_SERIAL="${ADB_SERIAL:-ce0217122b96852c05}"
SAMPLE_DURATION_S="${SAMPLE_DURATION_S:-10}"
SHELL_STATE="${SHELL_STATE:-idle}"
APPEND_CSV="${APPEND_CSV:-0}"
CSV_PATH="${CSV_PATH:-$REPO_ROOT/results/shell_resource_trials.csv}"
NOTES="${NOTES:-readonly-probe}"
SSH_CONNECT_TIMEOUT="${SSH_CONNECT_TIMEOUT:-5}"

SHELL_CSV_HEADER="trial_number,timestamp_utc,state,sample_duration_s,pid,vm_rss_kb,pss_kb,cpu_pct,soc_temp_c,notes"

usage() {
  cat <<'EOF'
Usage: s7-probe-readonly.sh [OPTIONS]

Strictly read-only probe for Samsung Galaxy S7 (Pardus Mobile 23).

Options:
  --target <user@host>     SSH target (default: $S7_SSH_TARGET or root@10.15.19.82)
  --adb-serial <serial>    Optional ADB serial to check (default: ce0217122b96852c05)
  --duration <seconds>     CPU sampling interval in seconds (default: 10)
  --state <idle|interaction>
                           Shell state label for resource telemetry (default: idle)
  --append-csv [path]      Append real measured row to shell_resource_trials.csv
                           (or specified path) ONLY when live measurements succeed
  --notes <text>           Optional notes column value (commas/newlines stripped)
  -h, --help               Show this help message
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --target)
      [ "$#" -ge 2 ] || { echo "Error: --target requires an argument" >&2; exit 2; }
      S7_SSH_TARGET="$2"
      shift 2
      ;;
    --adb-serial)
      [ "$#" -ge 2 ] || { echo "Error: --adb-serial requires an argument" >&2; exit 2; }
      ADB_SERIAL="$2"
      shift 2
      ;;
    --duration)
      [ "$#" -ge 2 ] || { echo "Error: --duration requires an argument" >&2; exit 2; }
      SAMPLE_DURATION_S="$2"
      shift 2
      ;;
    --state)
      [ "$#" -ge 2 ] || { echo "Error: --state requires an argument" >&2; exit 2; }
      SHELL_STATE="$2"
      shift 2
      ;;
    --append-csv)
      APPEND_CSV=1
      if [ "$#" -ge 2 ] && [ "${2#-}" = "$2" ]; then
        CSV_PATH="$2"
        shift 2
      else
        shift 1
      fi
      ;;
    --notes)
      [ "$#" -ge 2 ] || { echo "Error: --notes requires an argument" >&2; exit 2; }
      NOTES="$2"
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

case "$SAMPLE_DURATION_S" in
  ''|*[!0-9]*)
    echo "Error: --duration must be a positive integer (got '$SAMPLE_DURATION_S')" >&2
    exit 2
    ;;
esac
if [ "$SAMPLE_DURATION_S" -lt 1 ]; then
  echo "Error: --duration must be >= 1" >&2
  exit 2
fi

case "$SHELL_STATE" in
  idle|interaction) ;;
  *)
    echo "Error: --state must be 'idle' or 'interaction' (got '$SHELL_STATE')" >&2
    exit 2
    ;;
esac

sanitize_csv_field() {
  printf '%s' "$1" | tr '\r\n,' '   ' | sed 's/[[:space:]]\+/ /g; s/^ //; s/ $//'
}

echo "=== Galaxy S7 Read-Only Probe ==="
echo "SSH Target        : $S7_SSH_TARGET"
echo "Sample Duration   : ${SAMPLE_DURATION_S}s"
echo "Shell State       : $SHELL_STATE"
echo "Append CSV        : $APPEND_CSV ($CSV_PATH)"

if command -v adb >/dev/null 2>&1; then
  adb_out="$(adb devices -l 2>/dev/null | grep -F "$ADB_SERIAL" || true)"
  if [ -n "$adb_out" ]; then
    echo "ADB Status        : ONLINE ($adb_out)"
  else
    echo "ADB Status        : NOT PRESENT ($ADB_SERIAL not listed)"
  fi
else
  echo "ADB Status        : SKIPPED (adb not installed in this environment)"
fi

SSH_OPTS=(
  -n
  -o BatchMode=yes
  -o "ConnectTimeout=$SSH_CONNECT_TIMEOUT"
)

ssh_rc=0
ssh_err="$(ssh "${SSH_OPTS[@]}" "$S7_SSH_TARGET" "true" 2>&1)" || ssh_rc=$?
if [ "$ssh_rc" -ne 0 ]; then
  echo "SSH Status        : UNREACHABLE (exit=$ssh_rc)"
  if [ -n "$ssh_err" ]; then
    echo "SSH Detail        : $ssh_err"
  fi
  echo "Hint              : Ensure Galaxy S7 is booted into Pardus Mobile with USB RNDIS (root@10.15.19.82)"
  echo "                    or pass --target <user@host>. No device changes made; no CSV rows written."
  exit 0
fi

echo "SSH Status        : REACHABLE"

REMOTE_SCRIPT="$(cat <<'REMOTE_EOF'
set -u
export LC_ALL=C

SAMPLE_DURATION_S="${1:-10}"

echo "@@UNAME@@"
uname -a

echo "@@UPTIME@@"
uptime

echo "@@SYSTEM_RUNNING@@"
systemctl is-system-running || true

echo "@@SYSTEMD_ANALYZE@@"
systemd-analyze || true

echo "@@SYSTEMCTL_FAILED@@"
systemctl --failed --no-pager || true

echo "@@SERVICES@@"
for unit in pardus-mobile ssh sshd android-mount lxc@android herolte-bluetooth bluetooth ofono pulseaudio; do
  st="$(systemctl is-active "$unit" 2>/dev/null || true)"
  printf '%s=%s\n' "$unit" "${st:-unknown}"
done

echo "@@SSHD_T@@"
if command -v sshd >/dev/null 2>&1; then
  sshd -T 2>/dev/null | grep -E '^(permitrootlogin|passwordauthentication|pubkeyauthentication|usepam) ' || true
else
  echo "sshd_binary=missing"
fi

echo "@@WAYLAND@@"
if command -v wayland-info >/dev/null 2>&1; then
  echo "tool=wayland-info"
  XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 timeout 4 wayland-info 2>/dev/null | grep -E 'interface:|zwlr_|ext_session_lock|xdg_wm_base' | head -n 40 || echo "wayland_info_unavailable"
elif command -v weston-info >/dev/null 2>&1; then
  echo "tool=weston-info"
  XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 timeout 4 weston-info 2>/dev/null | grep -E 'interface:|zwlr_|ext_session_lock|xdg_wm_base' | head -n 40 || echo "weston_info_unavailable"
elif command -v wlr-randr >/dev/null 2>&1; then
  echo "tool=wlr-randr (wayland-info/weston-info not installed)"
  XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 timeout 4 wlr-randr 2>/dev/null | head -n 20 || echo "wlr_randr_unavailable"
else
  echo "tool=none"
fi

echo "@@THERMAL_PRE@@"
for z in /sys/class/thermal/thermal_zone*; do
  [ -d "$z" ] || continue
  zname="$(basename "$z")"
  ztype="$(cat "$z/type" 2>/dev/null || echo unknown)"
  ztemp="$(cat "$z/temp" 2>/dev/null || echo NA)"
  printf '%s:%s:%s\n' "$zname" "$ztype" "$ztemp"
done

echo "@@SHELL_SAMPLE@@"
# Note: /proc/<pid>/comm truncates pardus-pure-shell to 15 chars (pardus-pure-she),
# so pgrep -x pardus-pure-shell fails; match full cmdline first.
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
  echo "error=process_exited_during_sample"
  exit 0
fi

STAT_2="$(cat "/proc/$SHELL_PID/stat" 2>/dev/null || true)"
UPTIME_2="$(awk '{print $1}' /proc/uptime 2>/dev/null || echo 0)"

VM_RSS_KB="$(awk '/^VmRSS:/ {print $2}' "/proc/$SHELL_PID/status" 2>/dev/null || echo NA)"
VM_SIZE_KB="$(awk '/^VmSize:/ {print $2}' "/proc/$SHELL_PID/status" 2>/dev/null || echo NA)"
THREADS="$(awk '/^Threads:/ {print $2}' "/proc/$SHELL_PID/status" 2>/dev/null || echo NA)"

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
ELAPSED_S="$(awk -v u1="$UPTIME_1" -v u2="$UPTIME_2" 'BEGIN { printf "%.2f", u2 - u1 }')"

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
echo "clk_tck=$CLK_TCK"
echo "elapsed_s=$ELAPSED_S"
echo "vm_rss_kb=${VM_RSS_KB:-NA}"
echo "vm_size_kb=${VM_SIZE_KB:-NA}"
echo "threads=${THREADS:-NA}"
echo "pss_kb=${PSS_KB:-NA}"
echo "pss_source=$PSS_SOURCE"
echo "cpu_pct=$CPU_PCT"
echo "soc_temp_c=$SOC_TEMP_C"
REMOTE_EOF
)"

PROBE_OUTPUT="$(
  printf '%s\n' "$REMOTE_SCRIPT" | ssh -o BatchMode=yes -o "ConnectTimeout=$SSH_CONNECT_TIMEOUT" "$S7_SSH_TARGET" "bash -s -- '$SAMPLE_DURATION_S'"
)"

echo ""
printf '%s\n' "$PROBE_OUTPUT"

# Parse @@SHELL_SAMPLE@@ key=value pairs safely
SHELL_SECTION="$(printf '%s\n' "$PROBE_OUTPUT" | awk '/^@@SHELL_SAMPLE@@$/{flag=1; next} /^@@/{flag=0} flag')"
get_kv() {
  printf '%s\n' "$SHELL_SECTION" | awk -F= -v k="$1" '$1 == k {print $2; exit}'
}

PID="$(get_kv pid)"
VM_RSS_KB="$(get_kv vm_rss_kb)"
PSS_KB="$(get_kv pss_kb)"
PSS_SOURCE="$(get_kv pss_source)"
CPU_PCT="$(get_kv cpu_pct)"
SOC_TEMP_C="$(get_kv soc_temp_c)"
ELAPSED_S="$(get_kv elapsed_s)"
ERR_MSG="$(get_kv error)"

if [ "$APPEND_CSV" = "1" ]; then
  if [ -z "$PID" ] || [ "$PID" = "NOT_FOUND" ] || [ -n "$ERR_MSG" ]; then
    echo "CSV Append        : SKIPPED (pardus-pure-shell not running or exited during sample)" >&2
    exit 1
  fi
  if ! printf '%s' "$VM_RSS_KB" | grep -Eq '^[0-9]+$' || ! printf '%s' "$CPU_PCT" | grep -Eq '^[0-9]+(\.[0-9]+)?$'; then
    echo "CSV Append        : SKIPPED (incomplete numeric telemetry: vm_rss_kb=$VM_RSS_KB cpu_pct=$CPU_PCT)" >&2
    exit 1
  fi

  mkdir -p "$(dirname "$CSV_PATH")"
  if [ ! -f "$CSV_PATH" ] || [ ! -s "$CSV_PATH" ]; then
    printf '%s\n' "$SHELL_CSV_HEADER" >"$CSV_PATH"
  else
    existing_header="$(head -n 1 "$CSV_PATH" | tr -d '\r')"
    if [ "$existing_header" != "$SHELL_CSV_HEADER" ]; then
      echo "Error: CSV header mismatch in $CSV_PATH" >&2
      echo "Expected: $SHELL_CSV_HEADER" >&2
      echo "Found   : $existing_header" >&2
      exit 1
    fi
  fi

  existing_rows="$(awk 'NR > 1 && NF > 0 {c++} END {print c+0}' "$CSV_PATH")"
  trial_num=$((existing_rows + 1))
  ts_utc="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  clean_notes="$(sanitize_csv_field "$NOTES; pss_source=$PSS_SOURCE; elapsed_s=${ELAPSED_S:-$SAMPLE_DURATION_S}")"

  printf '%s,%s,%s,%s,%s,%s,%s,%s,%s,%s\n' \
    "$trial_num" "$ts_utc" "$SHELL_STATE" "$SAMPLE_DURATION_S" \
    "$PID" "$VM_RSS_KB" "${PSS_KB:-NA}" "$CPU_PCT" "${SOC_TEMP_C:-NA}" "$clean_notes" >>"$CSV_PATH"
  echo "CSV Appended      : $CSV_PATH (trial_number=$trial_num)"
fi
