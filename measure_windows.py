#!/usr/bin/env python3
"""Measure GUI startup and process-tree memory on Windows.

The apps write BENCH_READY_FILE when their first frame/UI is ready.
Memory is sampled after a short settle period. Working set can double-count
shared pages across processes; private bytes are recorded as the second view.
"""

import argparse
import json
import os
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def powershell_json(script: str):
    completed = subprocess.run(
        [
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
    )
    return json.loads(completed.stdout)


def process_tree_memory(root_pid: int):
    script = f"""
$rootPid = {root_pid}
$all = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name)
$children = @{{}}
foreach ($p in $all) {{
    $parent = [int]$p.ParentProcessId
    if (-not $children.ContainsKey($parent)) {{ $children[$parent] = @() }}
    $children[$parent] += $p
}}
$found = @()
$stack = @($all | Where-Object {{ [int]$_.ProcessId -eq $rootPid }})
while ($stack.Count -gt 0) {{
    $current = $stack[-1]
    if ($stack.Count -eq 1) {{ $stack = @() }} else {{ $stack = @($stack[0..($stack.Count - 2)]) }}
    $found += $current
    $pidValue = [int]$current.ProcessId
    if ($children.ContainsKey($pidValue)) {{ $stack += @($children[$pidValue]) }}
}}
$rows = @()
foreach ($item in $found) {{
    try {{
        $proc = Get-Process -Id ([int]$item.ProcessId) -ErrorAction Stop
        $rows += [pscustomobject]@{{
            pid = [int]$item.ProcessId
            parent_pid = [int]$item.ParentProcessId
            name = [string]$item.Name
            working_set_bytes = [int64]$proc.WorkingSet64
            private_bytes = [int64]$proc.PrivateMemorySize64
        }}
    }} catch {{}}
}}
@($rows) | ConvertTo-Json -Compress -Depth 4
"""
    rows = powershell_json(script)
    if isinstance(rows, dict):
        rows = [rows]
    return rows


def take_screenshot(path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    escaped = str(path.resolve()).replace("'", "''")
    script = f"""
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
try {{
    $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
    $bitmap.Save('{escaped}', [System.Drawing.Imaging.ImageFormat]::Png)
}} finally {{
    $graphics.Dispose()
    $bitmap.Dispose()
}}
"""
    subprocess.run(
        [
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
    )


def stop_process_tree(proc: subprocess.Popen):
    if proc.poll() is not None:
        return
    subprocess.run(
        ["taskkill.exe", "/PID", str(proc.pid), "/T", "/F"],
        capture_output=True,
        text=True,
        timeout=30,
    )
    try:
        proc.wait(timeout=10)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait(timeout=10)


def one_run(binary: Path, timeout: float, settle: float, screenshot: Path | None):
    with tempfile.TemporaryDirectory(prefix="gui-bench-") as td:
        ready = Path(td) / "ready"
        env = os.environ.copy()
        env["BENCH_READY_FILE"] = str(ready)
        start = time.perf_counter()
        proc = subprocess.Popen(
            [str(binary)],
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        ready_ms = None
        try:
            deadline = start + timeout
            while time.perf_counter() < deadline:
                if ready.exists():
                    ready_ms = (time.perf_counter() - start) * 1000
                    break
                if proc.poll() is not None:
                    break
                time.sleep(0.002)
            if ready_ms is None:
                output = ""
                try:
                    output = proc.communicate(timeout=1)[0] or ""
                except Exception:
                    pass
                raise RuntimeError(
                    f"not ready within {timeout}s; exit={proc.poll()}; "
                    f"output={output[-4000:]}"
                )
            time.sleep(settle)
            if screenshot is not None:
                take_screenshot(screenshot)
            rows = process_tree_memory(proc.pid)
            return {
                "startup_ms": ready_ms,
                "working_set_mb": sum(r["working_set_bytes"] for r in rows) / 1024 / 1024,
                "private_mb": sum(r["private_bytes"] for r in rows) / 1024 / 1024,
                "process_count": len(rows),
                "processes": rows,
            }
        finally:
            stop_process_tree(proc)


def summarize(values):
    return {
        "median": statistics.median(values),
        "min": min(values),
        "max": max(values),
        "mean": statistics.mean(values),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=10)
    parser.add_argument("--warmups", type=int, default=2)
    parser.add_argument("--timeout", type=float, default=30.0)
    parser.add_argument("--settle", type=float, default=0.5)
    parser.add_argument("--out", default="results-windows.json")
    parser.add_argument("--screenshot-dir", default="screenshots")
    parser.add_argument("apps", nargs="+", help="name=/path/to/binary.exe")
    args = parser.parse_args()

    apps = []
    for spec in args.apps:
        name, path = spec.split("=", 1)
        binary = Path(path).resolve()
        if not binary.is_file():
            raise FileNotFoundError(binary)
        apps.append((name, binary))

    results = {
        name: {
            "binary": str(binary),
            "size_bytes": binary.stat().st_size,
            "warmups": [],
            "runs": [],
        }
        for name, binary in apps
    }

    for name, binary in apps:
        print(f"== warmup {name}: {binary} ({binary.stat().st_size} bytes)", flush=True)
        for i in range(args.warmups):
            result = one_run(binary, args.timeout, args.settle, None)
            results[name]["warmups"].append(result)
            print(
                f"warmup {i + 1}: startup={result['startup_ms']:.1f}ms "
                f"working_set={result['working_set_mb']:.1f}MB "
                f"private={result['private_mb']:.1f}MB "
                f"processes={result['process_count']}",
                flush=True,
            )

    # Rotate the order each round so slow drift in the shared cloud VM does
    # not systematically disadvantage the app measured last.
    for round_index in range(args.runs):
        ordered = apps[round_index % len(apps) :] + apps[: round_index % len(apps)]
        for name, binary in ordered:
            screenshot = None
            if round_index == 0:
                screenshot = Path(args.screenshot_dir) / f"{name}.png"
            result = one_run(binary, args.timeout, args.settle, screenshot)
            results[name]["runs"].append(result)
            print(
                f"round {round_index + 1} {name}: "
                f"startup={result['startup_ms']:.1f}ms "
                f"working_set={result['working_set_mb']:.1f}MB "
                f"private={result['private_mb']:.1f}MB "
                f"processes={result['process_count']}",
                flush=True,
            )

    for name, _ in apps:
        runs = results[name]["runs"]
        results[name]["summary"] = {
            "startup_ms": summarize([r["startup_ms"] for r in runs]),
            "working_set_mb": summarize([r["working_set_mb"] for r in runs]),
            "private_mb": summarize([r["private_mb"] for r in runs]),
            "process_count": summarize([r["process_count"] for r in runs]),
        }

    Path(args.out).write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v["summary"] for k, v in results.items()}, indent=2))


if __name__ == "__main__":
    main()
