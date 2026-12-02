#!/usr/bin/env python3
"""Summarises one perf-plan test run: the game log's 5 s `stats: frame`
windows and 1 s `stats: clock` lines, and the sampler's CSV, between `start`
(the user's signal, UTC) and the end of gameplay (last frame window with
draws > 1000). Usage: analyze.py <log> <samples.csv> <start UTC>"""
import csv
import re
import statistics as st
import sys

log, samples, start = sys.argv[1], sys.argv[2], sys.argv[3]
ansi = re.compile(r"\x1b\[[0-9;]*m")
kv = re.compile(r"(\w+)=([-0-9.]+)")

frames, clocks, residency = [], [], []
with open(log, errors="replace") as f:
    for line in f:
        line = ansi.sub("", line)
        ts = line[:26]
        if ts < start:
            continue
        if "INFO stats: frame " in line:
            frames.append((ts, {k: float(v) for k, v in kv.findall(line)}))
        elif "INFO stats: clock " in line:
            clocks.append((ts, {k: float(v) for k, v in kv.findall(line)}))
        elif "page residency:" in line:
            residency.append(line.strip())

frames = [(t, d) for t, d in frames if d.get("draws", 0) > 1000]
if not frames:
    sys.exit("no gameplay frame windows after the start")
end = frames[-1][0]
clocks = [(t, d) for t, d in clocks if t <= end]


def pct(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))]


fps = [d["fps"] for _, d in frames]
print(f"window {start} .. {end}  ({len(frames)} frame windows of 5 s)")
print(f"fps mean {st.mean(fps):.1f}  median {st.median(fps):.1f}  worst-10% window {pct(fps, 0.1):.1f}")
for k in ("frame_ms", "gpu_wait_ms", "preparing_ms", "copy_ms", "draws", "dropped"):
    v = [d[k] for _, d in frames]
    print(f"{k:13s} mean {st.mean(v):8.2f}  median {st.median(v):8.2f}")
busy = [d["busy_percent"] for _, d in clocks]
print(f"card busy (log clock) mean {st.mean(busy):.1f} %")

rows = []
with open(samples) as f:
    for r in csv.DictReader(f):
        u = r["utc"]
        if start[:23] <= u <= end[:23]:
            rows.append({k: float(v) for k, v in r.items() if k != "utc"})
for k in ("gpu_busy", "mem_busy", "power_w", "sclk_mhz", "mclk_mhz"):
    v = [r[k] for r in rows]
    print(f"sysfs {k:9s} mean {st.mean(v):7.1f}  median {st.median(v):7.1f}  ({len(v)} samples)")

print("fps by draws per frame:")
bands = {}
for _, d in frames:
    b = int(d["draws"] // 2000) * 2
    bands.setdefault(b, []).append(d["fps"])
for b in sorted(bands):
    print(f"  {b}-{b + 2}k draws: {st.median(bands[b]):5.1f} fps ({len(bands[b])} windows)")
print("per window: time fps gpu_wait_ms draws")
for t, d in frames:
    print(f"  {t[11:19]} {d['fps']:6.1f} {d['gpu_wait_ms']:6.2f} {d['draws']:8.0f}")
if residency:
    print("last page residency:", residency[-1][:400])
