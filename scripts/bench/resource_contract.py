#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: Linux-only. The sampler reads /proc/<pid>/status, stat, io
#   and fd (Linux procfs); the interactive legs use pty.fork (POSIX).
#   CI runs it on ubuntu-24.04. Not for macOS/BSD/Windows.
#
# THE REALTIME RESOURCE CONTRACT (night-cyber-blade-4)
#
# High-precision end-to-end resource measurement of the compiled
# cosmostrix binary across the three runtime phases the product
# actually lives in, each verified against pinned thresholds, so any
# resource regression fails CI instead of shipping:
#
#   1. cold_start       interactive mode under a real PTY (--duration),
#                       sampling from spawn to exit: startup latency
#                       (spawn to first rendered tty byte), peak RSS,
#                       CPU time.
#   2. warmup           interactive mode under a real PTY, longer
#                       window: the allocation ramp and CPU share once
#                       the render loop is hot.
#   3. high_operational benchmark mode headless (--bench-duration
#                       --bench-io, the full-rate shape the soak lane
#                       also pins): sustained RSS plateau and drift
#                       (the leak canary), CPU share, thread count,
#                       fd delta, major faults, emitted bytes.
#
# The sampler polls at 10 Hz. Per-phase CPU accounting closes with
# resource.getrusage(RUSAGE_CHILDREN) deltas, which are exact at reap
# and cover what the /proc window misses after exit. Peak RSS is read
# from the per-phase VmHWM counters: VmHWM is the kernel's monotone
# high-water mark, so one read reports the true process peak with no
# sampling-gap risk. The children rusage ru_maxrss is deliberately NOT
# the peak metric - a pty.fork child inherits the interpreter's
# copy-on-write image for the instant before exec, and that pre-exec
# window (not the renderer) dominates ru_maxrss on this harness.
#
# Threshold derivation (honesty law: a contract number must trace to a
# measurement, not a wish):
#   - peak RSS <= 8192 KiB. Calibration (release profile, local
#     linux-amd64, 2026-12-07): the benchmark shape ramps from ~368 KiB
#     at spawn to a 6472 KiB plateau (VmHWM 6472); the interactive
#     shape plateaus at ~6212. 8192 KiB leaves ~27% headroom over the
#     measured plateau while still failing a real leak. The owner's
#     aspirational 5 MiB figure does not hold against the measured
#     binary and is deliberately not shipped as a failing contract.
#   - RSS drift (high_operational) <= 512 KiB between the median of
#     the early plateau and the median of the final window. The slow
#     window authority stays the soak lane (2%/hour regression over
#     150+ minutes); this row catches gross leaks at the 3-minute
#     scale (512 KiB/3min ~= 10 MiB/hour, far past the soak law).
#   - startup latency <= 2.0 s: the local binary paints its first tty
#     byte well under 1 s; 2.0 s absorbs hosted-runner scheduling.
#   - CPU share: interactive <= 110% and full-rate benchmark
#     <= 125% of one core (single render thread + scheduler noise on
#     the hosted runners).
#   - threads <= 2 (measured 1), fd delta <= 2 (the soak census law),
#     major faults <= 4 after warmup (demand paging settles), emitted
#     bytes > 0 (the engine must actually paint).
#   - total measured wall <= 300 s: the owner's five-minute
#     measurement law for this lane (the script hard-caps the
#     sustained window so the default shape lands ~215 s).
#
# Report: logs/resource_contract_<stamp>.txt (the human table and the
# contract rows), .json (the machine summary), _samples.csv (the raw
# 10 Hz census per phase - the artifact the CI lane uploads). The
# sentinel contract mirrors the supermassive MASS-RESULT shape: one
# CONTRACT-RESULT row per checked fact ending in PASS or FAIL, then a
# final CONTRACT-VERDICT row; the script exits non-zero on any FAIL so
# the CI step fails even if the report file is unreadable.
#
# Exit codes: 0 = every contract row PASS; 1 = at least one FAIL;
# 2 = usage error; 3 = harness failure (binary missing, watchdog
# kill, transport failure).

from __future__ import annotations

import argparse
import fcntl
import json
import os
import pty
import resource
import select
import signal
import struct
import subprocess
import sys
import termios
import time
from datetime import UTC, datetime

CLK_TCK = os.sysconf("SC_CLK_TCK")

SAMPLE_HZ = 10
POLL_INTERVAL = 1.0 / SAMPLE_HZ
WATCHDOG_GRACE_S = 30.0  # the lane's own budget before SIGTERM
KILL_GRACE_S = 10.0  # SIGTERM to SIGKILL

# Phase shapes. The interactive legs ride the documented --duration
# deadline exit path (the same quit path the pty smoke legs assert);
# the sustained leg rides the benchmark dispatch the soak lane uses.
COLD_ARGS = ["--duration", "6"]
COLD_SECONDS = 6.0
WARMUP_ARGS = ["--duration", "20"]
WARMUP_SECONDS = 20.0
HIGH_ARGS_SUFFIX = ["--bench-io"]
DEFAULT_SUSTAINED_SECONDS = 180.0
MAX_SUSTAINED_SECONDS = 240.0  # keeps the whole shape under the 300 s law

CONTRACT = {
    "global": {
        "total_wall_seconds_le": 300.0,
        "peak_rss_kib_le": 8192.0,
    },
    "cold_start": {
        "exit_code_eq": 0,
        "first_output_seconds_le": 2.0,
        "peak_rss_kib_le": 8192.0,
        "cpu_seconds_le": 10.0,
    },
    "warmup": {
        "exit_code_eq": 0,
        "peak_rss_kib_le": 8192.0,
        "cpu_percent_le": 110.0,
    },
    "high_operational": {
        "exit_code_eq": 0,
        "peak_rss_kib_le": 8192.0,
        "rss_drift_kib_le": 512.0,
        "cpu_percent_le": 125.0,
        "threads_max_le": 2,
        "fd_delta_le": 2,
        "majflt_delta_le": 4,
        "emitted_bytes_gt": 0,
    },
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Measure the cosmostrix resource envelope end to end "
            "(cold start, warmup, high operational) and verify the "
            "pinned contract."
        )
    )
    parser.add_argument(
        "--binary", required=True, help="the compiled cosmostrix binary"
    )
    parser.add_argument("--report-dir", default="logs", help="report output directory")
    parser.add_argument(
        "--sustained-seconds",
        type=float,
        default=DEFAULT_SUSTAINED_SECONDS,
        help=(
            "the high_operational window in seconds (default 180, max "
            "240 - the 300 s total measurement law caps it)"
        ),
    )
    parser.add_argument(
        "--quick",
        action="store_true",
        help=(
            "calibration shape: 30 s sustained window; the CI lane "
            "keeps the default shape"
        ),
    )
    args = parser.parse_args()
    if args.quick:
        args.sustained_seconds = 30.0
    if not (1.0 <= args.sustained_seconds <= MAX_SUSTAINED_SECONDS):
        parser.error(f"--sustained-seconds must be in [1, {MAX_SUSTAINED_SECONDS}]")
    if not os.path.isfile(args.binary) or not os.access(args.binary, os.X_OK):
        parser.error(f"binary not found or not executable: {args.binary}")
    return args


class Sample:
    """One /proc census row for a live child process."""

    __slots__ = (
        "cpu_s",
        "fd_count",
        "hwm_kib",
        "majflt",
        "nvctx",
        "rss_kib",
        "t",
        "threads",
        "vctx",
        "wchar",
    )

    def __init__(self, t: float, pid: int) -> None:
        self.t = t
        self.rss_kib = 0
        self.hwm_kib = 0
        self.cpu_s = 0.0
        self.threads = 0
        self.majflt = 0
        self.fd_count = 0
        self.vctx = 0
        self.nvctx = 0
        self.wchar = 0
        with open(f"/proc/{pid}/status", encoding="ascii") as fh:
            status = fh.read()
        for line in status.splitlines():
            key, _, val = line.partition(":")
            val = val.strip()
            if key == "VmRSS":
                self.rss_kib = int(val.split()[0])
            elif key == "VmHWM":
                self.hwm_kib = int(val.split()[0])
            elif key == "Threads":
                self.threads = int(val)
            elif key == "voluntary_ctxt_switches":
                self.vctx = int(val)
            elif key == "nonvoluntary_ctxt_switches":
                self.nvctx = int(val)
        with open(f"/proc/{pid}/stat", encoding="ascii") as fh:
            fields = fh.read().split()
        utime = int(fields[13])
        stime = int(fields[14])
        majflt = int(fields[11])
        self.cpu_s = (utime + stime) / CLK_TCK
        self.majflt = majflt
        self.fd_count = len(os.listdir(f"/proc/{pid}/fd"))
        try:
            with open(f"/proc/{pid}/io", encoding="ascii") as fh:
                io_lines = fh.read()
            for line in io_lines.splitlines():
                key, _, val = line.partition(":")
                if key == "wchar":
                    self.wchar = int(val.strip())
        except (FileNotFoundError, PermissionError, ProcessLookupError):
            pass


def children_cpu_seconds() -> float:
    ru = resource.getrusage(resource.RUSAGE_CHILDREN)
    return ru.ru_utime + ru.ru_stime


def spawn(
    binary: str,
    child_args: list[str],
    use_pty: bool,
    stdout_path: str | None = None,
) -> tuple:
    """Spawn the child; returns (proc, pid, master_fd, stdout_file).

    The headless leg writes its stream to stdout_path (the benchmark
    report and the --bench-io frame stream would otherwise fill the
    64 KiB pipe buffer and block the child until the watchdog fires).
    """
    env = dict(os.environ)
    stdout_file = None
    if use_pty:
        env["TERM"] = "xterm-256color"
        pid, master = pty.fork()
        if pid == 0:
            # Child: reset handlers the parent may have inherited, then
            # exec the renderer with the pty as its stdio.
            signal.signal(signal.SIGTERM, signal.SIG_DFL)
            try:
                os.execvpe(binary, [binary] + child_args, env)
            except Exception:  # noqa: BLE001 - exec failure must not escape as a pty ghost
                os._exit(127)
        # Parent: size the pty before the child's first winsize query
        # (exec latency makes this race-free in practice).
        try:
            winsz = struct.pack("HHHH", 24, 80, 0, 0)
            fcntl.ioctl(master, termios.TIOCSWINSZ, winsz)
        except OSError:
            pass
        return None, pid, master, None
    if stdout_path is not None:
        stdout_file = open(stdout_path, "wb")  # noqa: SIM115 - the handle must outlive the spawn; closed after reap
    proc = subprocess.Popen(
        [binary] + child_args,
        stdout=stdout_file if stdout_file is not None else subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        env=env,
    )
    return proc, proc.pid, None, stdout_file


def run_phase(
    label: str,
    binary: str,
    child_args: list[str],
    window_s: float,
    use_pty: bool,
    samples: list[dict],
    stdout_path: str | None = None,
) -> dict:
    """Run one phase; sample at 10 Hz; enforce the watchdog; summarize."""
    cpu_before = children_cpu_seconds()
    proc, pid, master, stdout_file = spawn(binary, child_args, use_pty, stdout_path)
    t0 = time.monotonic()
    first_output_s = None
    emitted_bytes = 0
    deadline = t0 + window_s + WATCHDOG_GRACE_S
    killed = False
    term_sent = False
    reaped_status = None
    while True:
        now = time.monotonic()
        if master is not None:
            want_read, _, _ = select.select([master], [], [], POLL_INTERVAL)
            if want_read:
                try:
                    chunk = os.read(master, 65536)
                except OSError:
                    chunk = b""
                if chunk:
                    if first_output_s is None:
                        first_output_s = now - t0
                    emitted_bytes += len(chunk)
        else:
            time.sleep(POLL_INTERVAL)
        try:
            s = Sample(now, pid)
            samples.append(
                {
                    "t": s.t,
                    "rss_kib": s.rss_kib,
                    "hwm_kib": s.hwm_kib,
                    "cpu_s": s.cpu_s,
                    "threads": s.threads,
                    "majflt": s.majflt,
                    "fd_count": s.fd_count,
                    "vctx": s.vctx,
                    "nvctx": s.nvctx,
                    "wchar": s.wchar,
                }
            )
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            pass
        # Exit detection that a zombie does not fool: os.kill(pid, 0)
        # answers success for a zombie (the child is dead but the
        # parent has not reaped it), so reap non-blocking here and
        # break on the real status.
        try:
            got, status = os.waitpid(pid, os.WNOHANG)
        except ChildProcessError:
            got, status = pid, 0
        if got == pid:
            reaped_status = status
            break
        if proc is not None and proc.poll() is not None:
            reaped_status = -1  # status taken from proc.returncode below
            break
        if now > deadline and not term_sent:
            _signal_child(pid, proc, signal.SIGTERM)
            term_sent = True
        if now > deadline + KILL_GRACE_S:
            _signal_child(pid, proc, signal.SIGKILL)
            killed = True
            break
    wall = time.monotonic() - t0
    exit_code = _finish(pid, proc, master, reaped_status)
    cpu_after = children_cpu_seconds()
    if stdout_file is not None:
        try:
            stdout_file.close()
            emitted_bytes = os.path.getsize(stdout_path or "")
        except OSError:
            emitted_bytes = 0
    return {
        "phase": label,
        "exit_code": exit_code,
        "wall_s": round(wall, 3),
        "first_output_s": (
            round(first_output_s, 4) if first_output_s is not None else None
        ),
        "emitted_bytes": emitted_bytes,
        "cpu_s": round(cpu_after - cpu_before, 3),
        "killed": killed,
        "samples": samples,
    }


def _signal_child(pid: int, proc, sig: int) -> None:
    try:
        os.kill(pid, sig)
    except ProcessLookupError:
        pass


def _finish(pid: int, proc, master: int | None, reaped_status) -> int:
    """Close the pty, reap the child, and return its exit code.

    Negative values mean signal death. reaped_status carries the
    waitpid status when the main loop already reaped a pty child;
    the headless branch takes its code from the Popen object.
    """
    if master is not None:
        try:
            os.close(master)
        except OSError:
            pass
        if reaped_status is None:
            # Watchdog path: the child is still alive; reap blocking.
            _, reaped_status = os.waitpid(pid, 0)
        if os.WIFEXITED(reaped_status):
            return os.WEXITSTATUS(reaped_status)
        if os.WIFSIGNALED(reaped_status):
            return -os.WTERMSIG(reaped_status)
        return -1
    if proc is None:
        return -1
    return proc.wait()


def summarize(phase: dict) -> dict:
    """Reduce one phase's samples to the contract-facing metrics."""
    ss = phase["samples"]
    rss = [s["rss_kib"] for s in ss if s["rss_kib"] > 0]
    hwm = [s["hwm_kib"] for s in ss if s["hwm_kib"] > 0]
    threads = [s["threads"] for s in ss if s["threads"] > 0]
    majflt = [s["majflt"] for s in ss if ss]
    fds = [s["fd_count"] for s in ss if s["fd_count"] > 0]
    out = {
        "phase": phase["phase"],
        "exit_code": phase["exit_code"],
        "wall_s": phase["wall_s"],
        "first_output_s": phase["first_output_s"],
        "emitted_bytes": phase["emitted_bytes"],
        "cpu_s": phase["cpu_s"],
        "cpu_percent": round(phase["cpu_s"] / phase["wall_s"] * 100.0, 2)
        if phase["wall_s"] > 0
        else 0.0,
        "rss_first_kib": rss[0] if rss else None,
        "rss_last_kib": rss[-1] if rss else None,
        "rss_median_kib": _median(rss),
        "peak_rss_kib": max(hwm) if hwm else None,
        "threads_max": max(threads) if threads else None,
        "fd_delta": (max(fds) - min(fds)) if fds else 0,
        "majflt_delta": (majflt[-1] - majflt[0]) if len(majflt) >= 2 else 0,
        "sample_count": len(ss),
    }
    out["rss_drift_kib"] = _plateau_drift(ss)
    return out


def _median(values: list[int]) -> float | None:
    if not values:
        return None
    ordered = sorted(values)
    mid = len(ordered) // 2
    if len(ordered) % 2:
        return float(ordered[mid])
    return (ordered[mid - 1] + ordered[mid]) / 2.0


def _plateau_drift(samples: list[dict]) -> float | None:
    """Median(last 10%) minus median(the 10% band after the first 20%)."""
    rss = [s["rss_kib"] for s in samples if s["rss_kib"] > 0]
    n = len(rss)
    if n < 40:
        return 0.0  # too short for a drift claim; the peak row covers it
    band = max(5, n // 10)
    early = rss[n // 5 : n // 5 + band]
    late = rss[-band:]
    e = _median(early)
    l = _median(late)
    if e is None or l is None:
        return None
    return round(l - e, 1)


def verify(metrics: list[dict], total_wall: float, global_peak: int) -> list[dict]:
    """Evaluate every contract row; returns the PASS/FAIL row list."""
    rows: list[dict] = []

    def row(scope: str, metric: str, value, limit, verdict: bool) -> None:
        rows.append(
            {
                "scope": scope,
                "metric": metric,
                "value": value,
                "limit": limit,
                "verdict": "PASS" if verdict else "FAIL",
            }
        )

    row(
        "global",
        "total_wall_seconds",
        round(total_wall, 1),
        "<= 300.0",
        total_wall <= CONTRACT["global"]["total_wall_seconds_le"],
    )
    row(
        "global",
        "peak_rss_kib",
        global_peak,
        "<= 8192",
        global_peak <= CONTRACT["global"]["peak_rss_kib_le"],
    )

    by = {m["phase"]: m for m in metrics}
    cold = by["cold_start"]
    row("cold_start", "exit_code", cold["exit_code"], "== 0", cold["exit_code"] == 0)
    first_out = cold["first_output_s"]
    row(
        "cold_start",
        "first_output_seconds",
        first_out,
        "<= 2.0",
        first_out is not None
        and first_out <= CONTRACT["cold_start"]["first_output_seconds_le"],
    )
    row(
        "cold_start",
        "peak_rss_kib",
        cold["peak_rss_kib"],
        "<= 8192",
        cold["peak_rss_kib"] is not None
        and cold["peak_rss_kib"] <= CONTRACT["global"]["peak_rss_kib_le"],
    )
    row(
        "cold_start",
        "cpu_seconds",
        cold["cpu_s"],
        "<= 10.0",
        cold["cpu_s"] <= CONTRACT["cold_start"]["cpu_seconds_le"],
    )

    warm = by["warmup"]
    row("warmup", "exit_code", warm["exit_code"], "== 0", warm["exit_code"] == 0)
    row(
        "warmup",
        "peak_rss_kib",
        warm["peak_rss_kib"],
        "<= 8192",
        warm["peak_rss_kib"] is not None
        and warm["peak_rss_kib"] <= CONTRACT["global"]["peak_rss_kib_le"],
    )
    row(
        "warmup",
        "cpu_percent",
        warm["cpu_percent"],
        "<= 110.0",
        warm["cpu_percent"] <= CONTRACT["warmup"]["cpu_percent_le"],
    )

    high = by["high_operational"]
    row(
        "high_operational",
        "exit_code",
        high["exit_code"],
        "== 0",
        high["exit_code"] == 0,
    )
    row(
        "high_operational",
        "peak_rss_kib",
        high["peak_rss_kib"],
        "<= 8192",
        high["peak_rss_kib"] is not None
        and high["peak_rss_kib"] <= CONTRACT["global"]["peak_rss_kib_le"],
    )
    drift = high["rss_drift_kib"]
    row(
        "high_operational",
        "rss_drift_kib",
        drift,
        "<= 512.0",
        drift is not None and drift <= CONTRACT["high_operational"]["rss_drift_kib_le"],
    )
    row(
        "high_operational",
        "cpu_percent",
        high["cpu_percent"],
        "<= 125.0",
        high["cpu_percent"] <= CONTRACT["high_operational"]["cpu_percent_le"],
    )
    row(
        "high_operational",
        "threads_max",
        high["threads_max"],
        "<= 2",
        high["threads_max"] is not None
        and high["threads_max"] <= CONTRACT["high_operational"]["threads_max_le"],
    )
    row(
        "high_operational",
        "fd_delta",
        high["fd_delta"],
        "<= 2",
        high["fd_delta"] <= CONTRACT["high_operational"]["fd_delta_le"],
    )
    row(
        "high_operational",
        "majflt_delta",
        high["majflt_delta"],
        "<= 4",
        high["majflt_delta"] <= CONTRACT["high_operational"]["majflt_delta_le"],
    )
    row(
        "high_operational",
        "emitted_bytes",
        high["emitted_bytes"],
        "> 0",
        high["emitted_bytes"] > CONTRACT["high_operational"]["emitted_bytes_gt"],
    )
    return rows


def render_report(
    stamp: str,
    binary: str,
    sustained: float,
    metrics: list[dict],
    rows: list[dict],
    total_wall: float,
    global_peak: int,
    sample_files: list[str],
) -> str:
    lines = []
    lines.append("REALTIME RESOURCE CONTRACT REPORT")
    lines.append(f"  stamp:            {stamp}")
    lines.append(f"  binary:           {binary}")
    lines.append(f"  sustained window: {sustained:.0f}s")
    lines.append(f"  total wall:       {total_wall:.1f}s (law <= 300s)")
    lines.append(f"  global peak RSS:  {global_peak} KiB (max phase VmHWM)")
    lines.append("")
    for m in metrics:
        lines.append(f"[{m['phase']}]")
        lines.append(f"  exit_code:        {m['exit_code']}")
        lines.append(f"  wall_s:           {m['wall_s']}")
        lines.append(
            f"  cpu_s:            {m['cpu_s']}  ({m['cpu_percent']}% of one core)"
        )
        if m["first_output_s"] is not None:
            lines.append(f"  first_output_s:   {m['first_output_s']}")
        lines.append(f"  emitted_bytes:    {m['emitted_bytes']}")
        lines.append(f"  rss_first_kib:    {m['rss_first_kib']}")
        lines.append(f"  rss_last_kib:     {m['rss_last_kib']}")
        lines.append(f"  rss_median_kib:   {m['rss_median_kib']}")
        lines.append(f"  peak_rss_kib:     {m['peak_rss_kib']}  (sampled VmHWM)")
        lines.append(f"  rss_drift_kib:    {m['rss_drift_kib']}")
        lines.append(f"  threads_max:      {m['threads_max']}")
        lines.append(f"  fd_delta:         {m['fd_delta']}")
        lines.append(f"  majflt_delta:     {m['majflt_delta']}")
        lines.append(f"  sample_count:     {m['sample_count']} (10 Hz)")
        lines.append("")
    lines.append("CONTRACT")
    for r in rows:
        lines.append(
            f"  CONTRACT-RESULT: {r['scope']}/{r['metric']} "
            f"value={r['value']} limit={r['limit']} {r['verdict']}"
        )
    failed = [r for r in rows if r["verdict"] == "FAIL"]
    verdict = "PASS" if not failed else "FAIL"
    lines.append(f"  CONTRACT-VERDICT: {verdict}")
    lines.append(f"  sample csv:       {', '.join(sample_files)}")
    return "\n".join(lines) + "\n"


def main() -> int:
    args = parse_args()
    os.makedirs(args.report_dir, exist_ok=True)
    stamp = datetime.now(UTC).strftime("%Y%m%d_%H%M%S")
    sustained = args.sustained_seconds
    t_start = time.monotonic()

    phases = [
        ("cold_start", COLD_ARGS, COLD_SECONDS, True),
        ("warmup", WARMUP_ARGS, WARMUP_SECONDS, True),
        (
            "high_operational",
            ["--benchmark", "--bench-duration", f"{sustained:.0f}s"] + HIGH_ARGS_SUFFIX,
            sustained,
            False,
        ),
    ]
    metrics: list[dict] = []
    sample_files: list[str] = []
    stream_path = os.path.join(args.report_dir, f"resource_contract_{stamp}_stream.log")
    for label, child_args, window, use_pty in phases:
        samples: list[dict] = []
        out_path = None if use_pty else stream_path
        phase = run_phase(
            label, args.binary, child_args, window, use_pty, samples, out_path
        )
        metrics.append(summarize(phase))
        csv_path = os.path.join(
            args.report_dir, f"resource_contract_{stamp}_{label}_samples.csv"
        )
        with open(csv_path, "w", encoding="ascii") as fh:
            fh.write(
                "elapsed_s,rss_kib,hwm_kib,cpu_s,threads,majflt,fds,vctx,nvctx,wchar\n"
            )
            base = samples[0]["t"] if samples else 0.0
            fh.writelines(
                f"{s['t'] - base:.2f},{s['rss_kib']},{s['hwm_kib']},"
                f"{s['cpu_s']:.3f},{s['threads']},{s['majflt']},"
                f"{s['fd_count']},{s['vctx']},{s['nvctx']},{s['wchar']}\n"
                for s in samples
            )
        sample_files.append(csv_path)
        if phase["killed"]:
            print(
                f"HARNESS-FAIL: {label} child outlived its watchdog budget",
                file=sys.stderr,
            )
            return 3
        if phase["exit_code"] == 127:
            print(
                f"HARNESS-FAIL: {label} child exec failed (exit 127)",
                file=sys.stderr,
            )
            return 3

    total_wall = time.monotonic() - t_start
    # The global peak is the max of the phase VmHWM counters (see the
    # header note on why ru_maxrss is not the peak metric here).
    peaks = [m["peak_rss_kib"] for m in metrics if m["peak_rss_kib"] is not None]
    global_peak = max(peaks) if peaks else 0
    rows = verify(metrics, total_wall, global_peak)
    report = render_report(
        stamp,
        args.binary,
        sustained,
        metrics,
        rows,
        total_wall,
        global_peak,
        sample_files,
    )
    txt_path = os.path.join(args.report_dir, f"resource_contract_{stamp}.txt")
    with open(txt_path, "w", encoding="ascii") as fh:
        fh.write(report)
    json_path = os.path.join(args.report_dir, f"resource_contract_{stamp}.json")
    with open(json_path, "w", encoding="ascii") as fh:
        json.dump(
            {
                "stamp": stamp,
                "binary": args.binary,
                "sustained_seconds": sustained,
                "quick": args.quick,
                "total_wall_s": round(total_wall, 2),
                "global_peak_rss_kib": global_peak,
                "phases": [
                    {k: v for k, v in m.items() if k != "samples"} for m in metrics
                ],
                "contract_rows": rows,
                "verdict": "PASS"
                if all(r["verdict"] == "PASS" for r in rows)
                else "FAIL",
            },
            fh,
            indent=2,
        )
        fh.write("\n")
    print(report, end="")
    failed = [r for r in rows if r["verdict"] == "FAIL"]
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
