#!/usr/bin/env python3
"""Summarize Galaxy S7 boot and shell resource measurement CSVs cleanly."""

from __future__ import annotations

import argparse
import csv
import json
import math
import statistics
import sys
from pathlib import Path
from typing import Any

BOOT_HEADER = [
    "trial_number",
    "timestamp_utc",
    "method",
    "boot_completion_definition",
    "system_config",
    "kernel_s",
    "userspace_s",
    "graphical_target_s",
    "total_s",
    "failed_units",
    "anomalies",
]

SHELL_HEADER = [
    "trial_number",
    "timestamp_utc",
    "state",
    "sample_duration_s",
    "pid",
    "vm_rss_kb",
    "pss_kb",
    "cpu_pct",
    "soc_temp_c",
    "notes",
]

BOOT_NUMERIC_COLS = [
    "kernel_s",
    "userspace_s",
    "graphical_target_s",
    "total_s",
    "failed_units",
]

SHELL_NUMERIC_COLS = [
    "sample_duration_s",
    "vm_rss_kb",
    "pss_kb",
    "cpu_pct",
    "soc_temp_c",
]

MISSING_TOKENS = {"", "na", "n/a", "none", "null"}


def parse_optional_float(raw: str, col: str, row_idx: int, path: Path) -> float | None:
    cleaned = raw.strip()
    if cleaned.lower() in MISSING_TOKENS:
        return None
    try:
        val = float(cleaned)
    except ValueError as exc:
        raise ValueError(
            f"{path}:{row_idx}: invalid numeric value {raw!r} in column {col!r}"
        ) from exc
    if not math.isfinite(val):
        raise ValueError(
            f"{path}:{row_idx}: non-finite numeric value {raw!r} in column {col!r}"
        )
    return val


def load_validated_csv(path: Path, expected_header: list[str]) -> list[dict[str, str]]:
    if not path.is_file():
        raise FileNotFoundError(f"Missing CSV file: {path}")

    with path.open("r", encoding="utf-8", newline="") as fh:
        reader = csv.reader(fh)
        try:
            header = next(reader)
        except StopIteration as exc:
            raise ValueError(f"{path}: CSV file is empty (missing header)") from exc

        normalized_header = [col.strip() for col in header]
        if normalized_header != expected_header:
            raise ValueError(
                f"{path}: header mismatch.\n"
                f"  Expected: {expected_header}\n"
                f"  Found   : {normalized_header}"
            )

        rows: list[dict[str, str]] = []
        for row_idx, raw_row in enumerate(reader, start=2):
            if not raw_row or all(cell.strip() == "" for cell in raw_row):
                continue
            if len(raw_row) != len(expected_header):
                raise ValueError(
                    f"{path}:{row_idx}: expected {len(expected_header)} columns, got {len(raw_row)}"
                )
            rows.append(dict(zip(expected_header, [c.strip() for c in raw_row])))
    return rows


def compute_stats(values: list[float]) -> dict[str, Any]:
    n = len(values)
    if n == 0:
        return {
            "n": 0,
            "mean": None,
            "median": None,
            "stddev": None,
            "min": None,
            "max": None,
        }
    return {
        "n": n,
        "mean": statistics.mean(values),
        "median": statistics.median(values),
        "stddev": statistics.stdev(values) if n >= 2 else None,
        "min": min(values),
        "max": max(values),
    }


def classify_status(row_count: int, min_trials: int) -> str:
    if row_count == 0:
        return "PENDING"
    if row_count == 1:
        return "PRELIMINARY (n=1)"
    if row_count < min_trials:
        return f"IN_PROGRESS (n={row_count}<{min_trials})"
    return f"COMPLETE (n={row_count})"


def summarize_boot(path: Path, min_trials: int) -> dict[str, Any]:
    rows = load_validated_csv(path, BOOT_HEADER)
    series: dict[str, list[float]] = {col: [] for col in BOOT_NUMERIC_COLS}
    anomalies_count = 0

    for idx, row in enumerate(rows, start=2):
        _ = parse_optional_float(row["trial_number"], "trial_number", idx, path)
        for col in BOOT_NUMERIC_COLS:
            val = parse_optional_float(row[col], col, idx, path)
            if val is not None:
                series[col].append(val)
        anom = row["anomalies"].strip().lower()
        if anom not in {"", "none", "n/a", "na"}:
            anomalies_count += 1

    return {
        "file": str(path),
        "rows": len(rows),
        "status": classify_status(len(rows), min_trials),
        "rows_with_anomalies": anomalies_count,
        "metrics": {col: compute_stats(series[col]) for col in BOOT_NUMERIC_COLS},
    }


def summarize_shell_subset(
    rows: list[dict[str, str]], path: Path, row_indices: list[int]
) -> dict[str, Any]:
    series: dict[str, list[float]] = {col: [] for col in SHELL_NUMERIC_COLS}
    for row_idx, row in zip(row_indices, rows):
        for col in SHELL_NUMERIC_COLS:
            val = parse_optional_float(row[col], col, row_idx, path)
            if val is not None:
                series[col].append(val)
    return {col: compute_stats(series[col]) for col in SHELL_NUMERIC_COLS}


def summarize_shell(path: Path, min_trials: int) -> dict[str, Any]:
    rows = load_validated_csv(path, SHELL_HEADER)
    by_state_rows: dict[str, list[dict[str, str]]] = {}
    by_state_idx: dict[str, list[int]] = {}
    all_indices: list[int] = []

    for idx, row in enumerate(rows, start=2):
        _ = parse_optional_float(row["trial_number"], "trial_number", idx, path)
        _ = parse_optional_float(row["pid"], "pid", idx, path)
        all_indices.append(idx)
        st = row["state"] or "unknown"
        by_state_rows.setdefault(st, []).append(row)
        by_state_idx.setdefault(st, []).append(idx)

    return {
        "file": str(path),
        "rows": len(rows),
        "status": classify_status(len(rows), min_trials),
        "overall": summarize_shell_subset(rows, path, all_indices),
        "by_state": {
            st: {
                "rows": len(st_rows),
                "metrics": summarize_shell_subset(st_rows, path, by_state_idx[st]),
            }
            for st, st_rows in sorted(by_state_rows.items())
        },
    }


def fmt_num(val: float | None, decimals: int = 3) -> str:
    if val is None:
        return "N/A"
    return f"{val:.{decimals}f}"


def render_metrics_table(metrics: dict[str, dict[str, Any]], decimals_map: dict[str, int]) -> list[str]:
    lines = [
        "| Metric | n | Mean | Median | StdDev (s) | Min | Max |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]
    for metric, st in metrics.items():
        dec = decimals_map.get(metric, 3)
        lines.append(
            f"| `{metric}` | {st['n']} | {fmt_num(st['mean'], dec)} | "
            f"{fmt_num(st['median'], dec)} | {fmt_num(st['stddev'], dec)} | "
            f"{fmt_num(st['min'], dec)} | {fmt_num(st['max'], dec)} |"
        )
    return lines


def render_markdown(summary: dict[str, Any]) -> str:
    boot = summary["boot_trials"]
    shell = summary["shell_resource_trials"]

    boot_dec = {
        "kernel_s": 3,
        "userspace_s": 3,
        "graphical_target_s": 3,
        "total_s": 3,
        "failed_units": 2,
    }
    shell_dec = {
        "sample_duration_s": 1,
        "vm_rss_kb": 1,
        "pss_kb": 1,
        "cpu_pct": 2,
        "soc_temp_c": 1,
    }

    out: list[str] = [
        "# Galaxy S7 (`herolte`) Measurement Summary",
        "",
        f"## 1. Cold-Boot Trials (`{Path(boot['file']).name}`)",
        f"- **Status:** `{boot['status']}` (`rows={boot['rows']}`, `rows_with_anomalies={boot['rows_with_anomalies']}`)",
        "",
    ]
    if boot["rows"] == 0:
        out.append("> **PENDING:** Zero cold-boot trial rows recorded. Run `CONFIRM_REBOOT=YES bash scripts/s7-collect-trials.sh --approve-reboot --trials 10` only after explicit user reboot approval.")
        out.append("")
    out.extend(render_metrics_table(boot["metrics"], boot_dec))
    out.extend(
        [
            "",
            f"## 2. Shell Resource Telemetry (`{Path(shell['file']).name}`)",
            f"- **Status:** `{shell['status']}` (`rows={shell['rows']}`)",
            "",
        ]
    )
    if shell["rows"] == 0:
        out.append("> **PENDING:** Zero shell resource telemetry rows recorded. Run `bash scripts/s7-probe-readonly.sh --append-csv` against a reachable live device or run controlled trials.")
        out.append("")

    out.append("### Overall")
    out.append("")
    out.extend(render_metrics_table(shell["overall"], shell_dec))
    out.append("")

    if shell["by_state"]:
        for state_name, state_data in shell["by_state"].items():
            out.append(f"### State: `{state_name}` (`n={state_data['rows']}`)")
            out.append("")
            out.extend(render_metrics_table(state_data["metrics"], shell_dec))
            out.append("")

    return "\n".join(out)


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(
        description="Validate and summarize Galaxy S7 boot and shell resource CSV files."
    )
    parser.add_argument(
        "--results-dir",
        type=Path,
        default=repo_root / "results",
        help="Directory containing boot_trials.csv and shell_resource_trials.csv",
    )
    parser.add_argument("--boot-csv", type=Path, default=None, help="Override boot_trials.csv path")
    parser.add_argument(
        "--shell-csv", type=Path, default=None, help="Override shell_resource_trials.csv path"
    )
    parser.add_argument(
        "--min-trials",
        type=int,
        default=10,
        help="Minimum trial target for COMPLETE status (default: 10)",
    )
    parser.add_argument("--json", action="store_true", help="Emit JSON summary instead of Markdown")
    args = parser.parse_args()

    boot_csv = args.boot_csv or (args.results_dir / "boot_trials.csv")
    shell_csv = args.shell_csv or (args.results_dir / "shell_resource_trials.csv")

    try:
        summary = {
            "min_trials_target": args.min_trials,
            "boot_trials": summarize_boot(boot_csv, args.min_trials),
            "shell_resource_trials": summarize_shell(shell_csv, args.min_trials),
        }
    except (FileNotFoundError, ValueError) as exc:
        print(f"Error: {exc}", file=sys.stderr)
        return 1

    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        print(render_markdown(summary))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
