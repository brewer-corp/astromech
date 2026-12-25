#!/usr/bin/env python3
"""The app's window lifecycle and what it costs: the core windowless, with its Electron window
open, and closed again (mission astromech-p6lu, success criterion electron-window-lifecycle).

    python scripts/app_cost.py --app target/release/astromech-core.exe --out app-cost-report
    python scripts/app_cost.py --app "<install>/astromech-core.exe" --out <dir> --checks-only
    python scripts/app_cost.py --app target/debug/astromech-core.exe --page app/dist --out <dir> --checks-only

Runs `astromech-core` (the core and the tray icon; the window is `shell/astromech-window.exe`
beside it, Electron, started on demand) in a scratch profile, as a player uses it:

1. Windowless: started with `--background` (Start with Windows) and measured idle. It is the
   profile's one app process, no process of the window's shell runs, and a key sent with
   SendInput reaches the core's Raw Input (the `input` stream of its HTTP server).
2. Open: with another window in front, a second start with `--route keybinds` opens the window
   there, in front (the right to take the foreground is passed along with
   `AllowSetForegroundWindow`: second start, core, shell). The run's token is in no command
   line, Chromium's DevTools port answers, the window can't be made smaller than DESIGN.md's
   1100 x 700 and its title bar is dark. Measured idle on that page, then over page changes: a
   second start with `--route <page>` every 2 s, each of which must reach the same window.
3. Five cycles of open, focus and close. Each cycle after the first reopens the window by a
   second start, timed to its page load. With another window in front again, a second start
   with `--route` must bring the open window to the front at that page (the first cycle also
   from minimised, and through `astromech-shell.exe`, the forwarder old shortcuts run). Then
   WM_CLOSE, as a click on X: the window is reported closed, the core runs on, and no process
   of the shell's is left within 15 s. The core's memory is read 30 s after each close, so a
   leak would show.
4. Window crash: the shell's main process killed with the window open. The core, its control
   API and the tray icon live, Raw Input still hears a key (on the stream opened before the
   kill), no process of the shell's is left, and the next second start opens a new window in
   front.
5. Quit with the window open: exit code 0 and no process of the shell's left.
6. The app not running: a start with no arguments, timed to the window's page load.

A process is the shell's when its executable is in the `shell` folder beside the app. So run
it with no other astromech using that folder.

Gates (exit status 1 if one fails): windowless with no shell process; the open, in front; the
token, DevTools, minimum size and title bar; every page change reaching the window; each
reopen loading in front, each focus, and no shell process within 15 s of each close; the core
alive after each close and the crash; the crash survived (tray, Raw Input, a clean reopen);
quit; the median window open under 2 s (five opens in the core running windowless); idle CPU
at most 1% of the machine, windowless and open. The tray is read after each step: its icon in
the notification area passes; an icon built with no rectangle there at every reading (a
session with no notification area) is DEGRADED, which is shown but doesn't fail the run; a
rectangle that later goes fails. Memory is reported, with no pass mark (decision
astromech-01ft).

`--checks-only` (CI's Windows job on a debug build, Release's installer job on the installed
app) skips the idle stretches, the page changes, the 30 s waits after each close and step 6,
and doesn't judge CPU or the open time. `--page` serves the built page from a folder
(`--assets-dir`), for a build without the page embedded. The foreground, the window's size,
WM_CLOSE, Raw Input and the tray icon need Windows; elsewhere the report says they didn't run. Frame-time
impact next to Elite needs the game (astromech-7ck3). Needs psutil.
"""

from __future__ import annotations

import argparse
import http.client
import json
import os
import platform
import queue
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

IDLE_CPU_MAX = 1.0  # % of the machine
OPEN_MAX_S = 2.0  # the median window open
CLOSE_MAX_S = 15.0  # from WM_CLOSE, a kill or quit to no process of the shell's
AFTER_CLOSE_S = 30.0  # the core's memory is read this long after each close
CYCLES = 5
LIST_PAGE = "keybinds"
# Pages of the app (module ids, app/src/modules/*/manifest.ts): a name that is none is redirected.
PAGES = ["keybinds", "materials", "engineering", "trade", "logbook", "exploration", "places", "settings"]
TITLE = "astromech"  # shell/src/main.js
MINIMUM = (1100, 700)  # DESIGN.md Frame; shell/src/window-size.js
VK_F15 = 0x7E  # a key that does nothing anywhere

PASS, FAIL, DEGRADED, REPORTED, NOT_RUN = "pass", "fail", "degraded", "reported", "not run"


# --- Judging ------------------------------------------------------------------------------------


def close_ok(c: dict | None) -> bool:
    """A close passes when the window went and no process of the shell's was left within
    CLOSE_MAX_S."""
    return bool(c) and c.get("window_closed_s") is not None and c.get("shell_gone_s") is not None \
        and c["shell_gone_s"] <= CLOSE_MAX_S and not c.get("shell_left")


def open_ok(o: dict | None, foreground: bool) -> bool:
    """An open by a second start: it exited 0, the window loaded its page at the route asked for
    in a process of the shell's, and (where the foreground is checked) came to the front."""
    return bool(o) and o.get("exit_code") == 0 and o.get("page_load_s") is not None and o.get("at_route") is True \
        and o.get("shell_owns_window") is True and (not foreground or o.get("in_front") is True)


def focus_ok(f: dict) -> bool:
    """A second start with the window already open: exit 0, the same window, in front, at the page."""
    return f.get("exit_code") == 0 and f.get("in_front") is True and f.get("at_route") is True \
        and f.get("same_window") is True


def tray_verdict(readings: list[str]) -> str:
    """`rect` (the icon has a rectangle in the notification area) passes; `fallback` throughout
    (the icon was built, but the session has no notification area) is a degradation, not a pass
    (finding astromech-k6f1). A rectangle that later becomes a fallback lost the icon, which fails,
    as does anything else, or no reading at all."""
    if not readings or any(t not in ("rect", "fallback") for t in readings):
        return FAIL
    if all(t == "rect" for t in readings):
        return PASS
    return DEGRADED if all(t == "fallback" for t in readings) else FAIL


def judge(r: dict) -> list[dict]:
    """The gates and the reported rows for the results `r` of `measure`. A gate whose step was
    skipped on purpose (`r["skipped"]`) is `not run`; one whose data is missing fails."""
    skipped = r.get("skipped", {})
    fg = "foreground" not in skipped
    rows: list[dict] = []

    def row(rid, check, value, verdict, skip=None):
        if skip in skipped:
            verdict, value = NOT_RUN, f"{skipped[skip]}" + (f"; {value}" if value else "")
        rows.append({"id": rid, "check": check, "value": value, "verdict": verdict})

    def gate(rid, check, value, ok, skip=None):
        row(rid, check, value, PASS if ok else FAIL, skip)

    wl = r.get("windowless") or {}
    gate("windowless", "the app with `--background`: one app process, no process of the window's shell",
         f"{wl.get('app_processes')} app process(es); window {wl.get('window')}; shell processes seen: "
         f"{wl.get('shell_pids', 'not measured')}",
         wl.get("alive") is True and wl.get("app_processes") == 1 and wl.get("shell_pids") == []
         and wl.get("window") == "closed" and wl.get("window_pid") is None)
    gate("raw_input_windowless", "windowless, a key sent with SendInput reaches the core's Raw Input",
         f"{wl.get('press')}", bool(wl.get("press")), "raw_input")

    op = r.get("open") or {}
    gate("open", "a second start with `--route` opens the window there" + (", in front of another window" if fg else ""),
         f"exit code {op.get('exit_code')}, page loaded after {op.get('page_load_s')} s, at the route "
         f"{op.get('at_route')}, {len(op.get('shell') or [])} shell processes, in front {op.get('in_front')}",
         open_ok(op, fg) and bool(op.get("shell")))
    gate("token", "the run's token is in no command line (the core's, the shell's, Chromium's)",
         f"{op.get('command_lines')} command lines read, the token in {op.get('token_in')}",
         (op.get("command_lines") or 0) >= 3 and op.get("token_in") == 0)
    gate("devtools", "Chromium's DevTools port answers where `--webview-debug-port` asked",
         f"{op.get('devtools')}", bool(op.get("devtools")))
    size = op.get("size") or {}
    gate("minimum_size", "the window can't be made smaller than its minimum, and its title bar is dark",
         f"asked to be 400 x 300, its page area stayed {size.get('got')} (minimum {size.get('want')}; the display "
         f"leaves {size.get('room')}, scale {size.get('scale')}); title bar dark {size.get('dark')}",
         size.get("ok") is True and size.get("dark") is True, "window_size")

    use = r.get("in_use") or {}
    gate("page_changes", "every page change reached the running window",
         f"{use.get('switches', 0)} asked, {use.get('reached', 0)} reached, the window's process changed "
         f"{use.get('window_changed')}, exit codes {use.get('switch_exit_codes')}",
         use.get("switches", 0) > 0 and use.get("reached") == use.get("switches")
         and use.get("window_changed") is False and use.get("switch_exit_codes") == [0], "page_changes")

    cycles = r.get("cycles") or []

    def cycle_ok(c: dict) -> bool:
        reopen = c.get("cycle") == 1 or open_ok(c.get("reopen"), fg)
        focuses = c.get("focuses") or []
        return reopen and (not fg or (bool(focuses) and all(focus_ok(f) for f in focuses))) and close_ok(c.get("close"))

    def cycle_text(c: dict) -> str:
        o, cl = c.get("reopen"), c.get("close") or {}
        return (f"{c.get('cycle')}: "
                + (f"reopen exit {o.get('exit_code')}, page load {o.get('page_load_s')} s, in front {o.get('in_front')}; "
                   if o else "")
                + f"focus {[('ok' if focus_ok(f) else 'FAILED') + ' ' + str(f.get('how')) for f in c.get('focuses') or []]}; "
                + f"shell gone after {cl.get('shell_gone_s')} s"
                + (f", left {cl.get('shell_left')}" if cl.get("shell_left") else "")
                + (f", {c['error']}" if c.get("error") else ""))

    gate("cycles", f"open, focus and close over {CYCLES} cycles: each reopen loads" + (" in front" if fg else "")
                   + (", each second start brings the open window to the front at its page" if fg else "")
                   + f", and no process of the shell's is left {CLOSE_MAX_S:g} s after each close",
         "; ".join(cycle_text(c) for c in cycles) or "no cycles",
         len(cycles) == CYCLES and all(cycle_ok(c) for c in cycles), "cycles")

    crash = r.get("crash") or {}
    events = [(f"close {c.get('cycle')}", c.get("close") or {}) for c in cycles] + ([("crash", crash)] if crash else [])
    gate("app_alive", "the core and its control API alive after each close and the crash",
         ", ".join(f"{name}: {'alive' if e.get('app_alive') and e.get('control') else 'gone'}"
                   for name, e in events) or "nothing ran",
         bool(crash) and ("cycles" in skipped or len(cycles) == CYCLES)
         and all(e.get("app_alive") is True and e.get("control") is True for _, e in events))

    reopen = crash.get("reopen") or {}
    raw_ok = "raw_input" in skipped or (bool(crash.get("press_before")) and bool(crash.get("press_after")))
    gate("window_crash", "the shell killed with the window open: the core, the tray and Raw Input live, and the "
                         "next open starts a new window" + (" in front" if fg else ""),
         f"killed pid {crash.get('killed')}; window reported closed and shell gone after {crash.get('shell_gone_s')} s; "
         f"tray {crash.get('tray')}; a key heard before the kill {bool(crash.get('press_before'))}, after "
         f"{bool(crash.get('press_after'))}; reopen exit {reopen.get('exit_code')}, page load "
         f"{reopen.get('page_load_s')} s, new process {crash.get('new_window')}, in front {reopen.get('in_front')}"
         + (f"; {crash['error']}" if crash.get("error") else ""),
         crash.get("killed") is not None and close_ok(crash)
         and ("tray" in skipped or crash.get("tray") in ("rect", "fallback"))
         and raw_ok and open_ok(reopen, fg) and crash.get("new_window") is True)

    q = r.get("quit") or {}
    gate("quit", "quit with the window open: exit code 0, no process of the shell's or HUD helper left",
         f"window {q.get('window_before')} with {q.get('shell_before')} shell processes before; "
         f"exit code {q.get('exit_code')}, shell processes left {q.get('shell_left')}, "
         f"HUD processes left {q.get('hud_left', [])}",
         q.get("window_before") == "open" and (q.get("shell_before") or 0) > 0
         and q.get("exit_code") == 0 and q.get("shell_left") == [] and q.get("hud_left", []) == [])

    opens = r.get("opens_s") or []
    med = statistics.median(opens) if opens else None
    samples_ok = len(opens) == CYCLES if "cycles" not in skipped else bool(opens)
    gate("window_open", f"the median window open under {OPEN_MAX_S:g} s",
         f"median {None if med is None else round(med, 2)} s over {len(opens)} opens in the core running windowless "
         f"({opens}); with the app not running {r.get('not_running_s')} s",
         samples_ok and med is not None and med < OPEN_MAX_S, "timing")

    wcost, ocost = wl.get("cost") or {}, op.get("cost") or {}
    gate("idle_cpu_windowless", f"idle CPU windowless at most {IDLE_CPU_MAX:g}% of the machine",
         f"{wcost.get('cpu_machine_pct')}% ({wcost.get('cpu_core_pct')}% of one core)",
         wcost.get("cpu_machine_pct") is not None and wcost["cpu_machine_pct"] <= IDLE_CPU_MAX, "cpu")
    gate("idle_cpu_open", f"idle CPU with the window open at most {IDLE_CPU_MAX:g}% of the machine",
         f"{ocost.get('cpu_machine_pct')}% ({ocost.get('cpu_core_pct')}% of one core); in use "
         f"{(use.get('cost') or {}).get('cpu_machine_pct')}%",
         ocost.get("cpu_machine_pct") is not None and ocost["cpu_machine_pct"] <= IDLE_CPU_MAX
         and bool(ocost.get("shell_pids")), "cpu")

    trays = [t for t in [wl.get("tray")] + [e.get("tray") for _, e in events] if t is not None]
    row("tray", "the tray icon in the notification area after each step", ", ".join(trays) or "not read",
        tray_verdict(trays), "tray")

    # Memory: reported, not bounded (decision astromech-01ft).
    row("memory_windowless", "memory windowless (private working set)",
        f"{wcost.get('uss_mb_mean')} MB mean, {wcost.get('uss_mb_max')} MB max, {wcost.get('processes_max')} process(es)",
        REPORTED, "cpu")
    row("memory_open", f"memory with the window open, idle on `{LIST_PAGE}`",
        f"{ocost.get('uss_mb_mean')} MB mean, {ocost.get('uss_mb_max')} MB max, {ocost.get('processes_max')} processes; "
        f"in use peak {(use.get('cost') or {}).get('uss_mb_max')} MB", REPORTED, "cpu")
    row("memory_closed", f"memory {AFTER_CLOSE_S:g} s after each close",
        ", ".join(f"{c.get('cycle')}: {c.get('uss_after_mb')} MB" for c in cycles) or "no closes", REPORTED,
        "cycles" if "cycles" in skipped else "timing")
    return rows


def failed(rows: list[dict]) -> bool:
    return any(c["verdict"] == FAIL for c in rows)


VERDICT_TEXT = {PASS: "PASS", FAIL: "**FAIL**", DEGRADED: "**DEGRADED**", REPORTED: "reported", NOT_RUN: "not run"}


def markdown(rep: dict) -> str:
    r = rep["results"]
    lines = ["# App window lifecycle and cost", "",
             f"Electron {rep['electron']} on {rep['host']}, commit `{rep['commit']}`, {rep['started']}"
             + (", `--checks-only`" if r.get("checks_only") else "") + ".", "",
             "| Check | Measured | Verdict |", "|---|---|---|"]
    lines += [f"| {c['check']} | {c['value']} | {VERDICT_TEXT[c['verdict']]} |" for c in rep["checks"]]
    if r.get("error"):
        lines += ["", f"**The run stopped early:** `{r['error']}`"]
    cycles = r.get("cycles")
    if cycles:
        lines += ["", f"## Open, focus and close ({CYCLES} cycles)", "",
                  "| Cycle | Reopen: page load s | Focuses in front | Window closed s | Shell gone s | Core alive | Tray | "
                  f"Core private working set {AFTER_CLOSE_S:g} s after MB |", "|---|---|---|---|---|---|---|---|"]
        for c in cycles:
            cl = c.get("close") or {}
            lines.append(f"| {c.get('cycle')} | {(c.get('reopen') or {}).get('page_load_s', '(the open)')} | "
                         f"{sum(1 for f in c.get('focuses') or [] if focus_ok(f))} of {len(c.get('focuses') or [])} | "
                         f"{cl.get('window_closed_s')} | {cl.get('shell_gone_s')} | {cl.get('app_alive')} | "
                         f"{cl.get('tray')} | {c.get('uss_after_mb')} |")
    use = r.get("in_use") or {}
    lines += ["", "## Notes", "",
              f"- Window opens in the core running windowless (s): {r.get('opens_s')}. With the app not running: "
              f"{r.get('not_running_s')} s. The shell's own count from its start to the page load (ms): "
              f"{r.get('shell_ms')}.",
              "- A window open runs from the second start to the window's first page load (navigation finished), "
              "which the shell reports and the core logs. The page mounts in its module script, which runs before "
              "that; data it fetches afterwards isn't counted.",
              f"- In use: {use.get('switches')} page changes over {(use.get('cost') or {}).get('seconds')} s "
              f"({', '.join(PAGES)}).",
              "- Memory is the private working set (USS) of the core plus every process of the window's shell (the "
              "speech worker excluded): reported, not bounded (decision astromech-01ft). CPU is the same processes' "
              "CPU time over the idle stretch, as a share of the whole machine (what Task Manager shows).",
              "- A process is the shell's when its executable is in the `shell` folder beside the app, so a "
              "Chromium child orphaned by a dead parent still counts.",
              "- Raw Input is checked on the core's `input` stream (`GET /api/events?topics=input`), which carries "
              "what its Raw Input source hears: a tap of F15 sent with SendInput must arrive.",
              f"- Foreground note: {r.get('foreground_note', 'not read')}",
              "", "Not covered: frame-time impact next to Elite (desktop and VR) and GPU use; that needs the game "
              "(astromech-7ck3). Pages show a fresh profile's data, not a played commander's. The tray icon isn't "
              "clicked, and voice needs a session (the onboarding smoke's kill-switch runs cover it with the window "
              "closed)."]
    return "\n".join(lines) + "\n"


# --- Win32 --------------------------------------------------------------------------------------

if os.name == "nt":
    import ctypes
    from ctypes import wintypes

    user32 = ctypes.WinDLL("user32", use_last_error=True)
    dwmapi = ctypes.WinDLL("dwmapi")
    user32.CreateWindowExW.restype = wintypes.HWND
    user32.CreateWindowExW.argtypes = [
        wintypes.DWORD, wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.DWORD, ctypes.c_int, ctypes.c_int, ctypes.c_int,
        ctypes.c_int, wintypes.HWND, wintypes.HMENU, wintypes.HINSTANCE, wintypes.LPVOID,
    ]  # fmt: skip
    user32.GetForegroundWindow.restype = wintypes.HWND
    user32.SetForegroundWindow.argtypes = [wintypes.HWND]
    user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.IsIconic.argtypes = [wintypes.HWND]
    user32.DestroyWindow.argtypes = [wintypes.HWND]
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetWindowTextLengthW.argtypes = [wintypes.HWND]
    user32.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.SystemParametersInfoW.argtypes = [wintypes.UINT, wintypes.UINT, ctypes.c_void_p, wintypes.UINT]
    user32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND] + [ctypes.c_int] * 4 + [wintypes.UINT]
    user32.GetDpiForWindow.argtypes = [wintypes.HWND]
    user32.GetDpiForWindow.restype = wintypes.UINT
    user32.PeekMessageW.argtypes = [ctypes.POINTER(wintypes.MSG), wintypes.HWND, wintypes.UINT, wintypes.UINT, wintypes.UINT]
    user32.DispatchMessageW.argtypes = [ctypes.POINTER(wintypes.MSG)]
    user32.SendInput.argtypes = [wintypes.UINT, ctypes.c_void_p, ctypes.c_int]
    dwmapi.DwmGetWindowAttribute.argtypes = [wintypes.HWND, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD]
    _ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    class _KEYBDINPUT(ctypes.Structure):
        _fields_ = [("wVk", wintypes.WORD), ("wScan", wintypes.WORD), ("dwFlags", wintypes.DWORD),
                    ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]  # fmt: skip

    class _MOUSEINPUT(ctypes.Structure):
        _fields_ = [("dx", wintypes.LONG), ("dy", wintypes.LONG), ("mouseData", wintypes.DWORD),
                    ("dwFlags", wintypes.DWORD), ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]  # fmt: skip

    class _U(ctypes.Union):
        _fields_ = [("ki", _KEYBDINPUT), ("mi", _MOUSEINPUT)]

    class _INPUT(ctypes.Structure):
        _fields_ = [("type", wintypes.DWORD), ("u", _U)]

    def pump() -> list[tuple[int, int]]:
        """Run this process's waiting window messages (the decoy's), and return each as its
        message and wParam. The Alt taps `to_front` sends are dropped: given to a window, a tap
        of Alt starts its menu loop, which ends only with more input."""
        seen = []
        msg = wintypes.MSG()
        while user32.PeekMessageW(ctypes.byref(msg), None, 0, 0, 1):
            seen.append((msg.message, msg.wParam))
            if msg.message not in (0x0104, 0x0105):  # WM_SYSKEYDOWN, WM_SYSKEYUP
                user32.DispatchMessageW(ctypes.byref(msg))
        return seen

    def tap(vk: int) -> None:
        """A key pressed and let go, as from the keyboard: it goes to the window in front, and
        to every Raw Input listener."""
        for up in (False, True):
            i = _INPUT(type=1)
            i.u.ki = _KEYBDINPUT(vk, 0, 0x2 if up else 0, 0, 0)
            user32.SendInput(1, ctypes.byref(i), ctypes.sizeof(_INPUT))

    def window_of(pid: int) -> int | None:
        """`pid`'s top-level window titled as the app's."""
        found: list[int] = []

        def cb(h, _):
            p = wintypes.DWORD()
            user32.GetWindowThreadProcessId(h, ctypes.byref(p))
            if p.value == pid:
                n = user32.GetWindowTextLengthW(h)
                buf = ctypes.create_unicode_buffer(n + 1)
                user32.GetWindowTextW(h, buf, n + 1)
                if buf.value == TITLE:
                    found.append(h)
            return True

        user32.EnumWindows(_ENUM(cb), 0)
        return found[0] if found else None

    def foreground_pid() -> int:
        p = wintypes.DWORD()
        user32.GetWindowThreadProcessId(user32.GetForegroundWindow(), ctypes.byref(p))
        return p.value

    def decoy() -> int | None:
        """A window of this process's, to stand in front of the app's as another program's would."""
        WS_POPUP, WS_CAPTION, WS_VISIBLE = 0x80000000, 0x00C00000, 0x10000000  # no system menu
        return user32.CreateWindowExW(0, "STATIC", "astromech app cost: in front", WS_POPUP | WS_CAPTION | WS_VISIBLE,
                                      40, 40, 500, 300, None, None, None, None)  # fmt: skip

    def to_front(h: int) -> bool:
        """Make this process's window `h` the foreground window, with the last input its own.
        Windows lets a process take the foreground only in some cases; input from it (a tap of
        Alt) is the usual way to be let. That tap goes to whatever window is in front, which may
        be the app's, and Windows lets the process that took the last input come forward by
        itself. So once `h` is in front it is sent a key of its own (F15, which does nothing)
        and this waits until it has it: from then on the app's window comes forward only by a
        right passed to it."""
        VK_MENU, KEYUP, SYSKEYUP = 0x12, 0x0101, 0x0105
        for _ in range(20):
            tap(VK_MENU)
            user32.ShowWindow(h, 9)
            user32.SetForegroundWindow(h)
            pump()
            if user32.GetForegroundWindow() == h:
                tap(VK_F15)
                end = time.monotonic() + 5
                while time.monotonic() < end:
                    if any(m in (KEYUP, SYSKEYUP) and w == VK_F15 for m, w in pump()):
                        return user32.GetForegroundWindow() == h
                    time.sleep(0.02)
                return False
            time.sleep(0.2)
        return False

    def window_size(hwnd: int) -> dict:
        """Ask the window to be 400 x 300 and read what it became, against DESIGN.md's minimum
        or the room the display's work area leaves a window's page where that is less (a
        runner's 1024 x 768 desktop); and whether its title bar is dark."""
        scale = user32.GetDpiForWindow(hwnd) / 96
        outer, client, work = wintypes.RECT(), wintypes.RECT(), wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(outer))
        user32.GetClientRect(hwnd, ctypes.byref(client))
        user32.SystemParametersInfoW(0x0030, 0, ctypes.byref(work), 0)  # SPI_GETWORKAREA
        frame = (outer.right - outer.left - client.right, outer.bottom - outer.top - client.bottom)
        room = ((work.right - work.left - frame[0]) / scale, (work.bottom - work.top - frame[1]) / scale)
        want = (min(MINIMUM[0], room[0]), min(MINIMUM[1], room[1]))
        user32.SetWindowPos(hwnd, None, 0, 0, 400, 300, 0x0002 | 0x0004 | 0x0010)  # NOMOVE, NOZORDER, NOACTIVATE
        user32.GetClientRect(hwnd, ctypes.byref(client))
        got = (client.right / scale, client.bottom / scale)
        dark = wintypes.BOOL()
        hr = dwmapi.DwmGetWindowAttribute(hwnd, 20, ctypes.byref(dark), ctypes.sizeof(dark))  # USE_IMMERSIVE_DARK_MODE
        return {"got": f"{got[0]:g} x {got[1]:g}", "want": f"{want[0]:g} x {want[1]:g}", "room": f"{room[0]:g} x {room[1]:g}",
                "scale": f"{scale:g}", "ok": abs(got[0] - want[0]) <= 2 and abs(got[1] - want[1]) <= 2,
                "dark": hr == 0 and bool(dark.value)}

else:

    def pump() -> list[tuple[int, int]]:
        return []


# --- The app ------------------------------------------------------------------------------------


def wait(pred, timeout: float, step=0.1):
    """Poll `pred` until it returns something truthy; that value, or the last one. On Windows
    each turn also runs this process's window messages, which keeps the decoy window answering."""
    end = time.time() + timeout
    while True:
        pump()
        v = pred()
        if v or time.time() >= end:
            return v
        time.sleep(step)


class Presses:
    """The core's `input` stream (`GET /api/events?topics=input` on its HTTP server): every
    press its Raw Input source hears, while this is open."""

    def __init__(self, endpoint: dict):
        self.conn = http.client.HTTPConnection("127.0.0.1", endpoint["http_port"], timeout=120)
        self.conn.request("GET", "/api/events?topics=input",
                          headers={"Authorization": f"Bearer {endpoint['token']}", "Accept": "text/event-stream"})
        self.res = self.conn.getresponse()
        if self.res.status != 200:
            raise RuntimeError(f"the core refused the input stream: {self.res.status} {self.res.read(300)!r}")
        self.events: queue.Queue = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self) -> None:
        try:
            for raw in self.res:
                line = raw.decode("utf-8", "replace").strip()
                if line.startswith("data: "):
                    self.events.put(json.loads(line[6:]))
        except Exception:  # closed under the read, or the core went: the stream is over either way
            pass

    def heard(self, timeout: float = 8.0) -> dict | None:
        """Tap F15 until a key press arrives on the stream (the listener starts with the first
        subscriber, so the first taps may come before it hears): that press, or None."""
        while not self.events.empty():
            self.events.get_nowait()
        end = time.time() + timeout
        while time.time() < end:
            tap(VK_F15)
            stop = time.time() + 0.5
            while time.time() < stop:
                try:
                    e = self.events.get(timeout=0.05)
                except queue.Empty:
                    pump()
                    continue
                if isinstance(e, dict) and e.get("key") == "Key_F15":
                    return e
        return None

    def close(self) -> None:
        self.conn.close()


class App:
    """The core in a scratch profile: its own data folder, and so its own endpoint and log."""

    def __init__(self, exe: Path, root: Path, page: Path | None, debug_port: int, psutil):
        self.exe, self.root, self.ps, self.debug_port = exe.resolve(), root, psutil, debug_port
        self.shell_dir = (self.exe.parent / "shell").resolve()
        self.args = ["--webview-debug-port", str(debug_port)] + (["--assets-dir", str(page.resolve())] if page else [])
        self.env = dict(os.environ, LOCALAPPDATA=str(root), XDG_DATA_HOME=str(root))
        self.env.pop("ELECTRON_RUN_AS_NODE", None)
        data = root / "astromech" / "data"
        self.endpoint_file, self.log = data / "core.json", data / "logs" / "astromech-core.log"
        self.window_log = data / "logs" / "astromech-window.log"
        self.hud_log = data / "logs" / "astromech-hud.log"
        self.proc: subprocess.Popen | None = None

    def launch(self, args, timeout: float) -> float:
        """Start the main instance and wait until its control API answers; the seconds it took."""
        try:
            self.endpoint_file.unlink()
        except OSError:
            pass
        t0 = time.perf_counter()
        self.proc = subprocess.Popen([str(self.exe), *self.args, *args], env=self.env, stdin=subprocess.DEVNULL,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while time.perf_counter() - t0 < timeout:
            ep = self.endpoint()
            if ep and ep.get("pid") == self.proc.pid and self.state() is not None:
                return time.perf_counter() - t0
            if self.proc.poll() is not None:
                raise RuntimeError(f"the app exited ({self.proc.returncode}) before its control API answered")
            time.sleep(0.05)
        raise RuntimeError(f"no control API within {timeout} s")

    def second(self, exe: Path | None, *args: str) -> int | str:
        """What a click on the Start menu's entry runs while the app is up: it hands over and
        exits. Its exit code. `exe`: the forwarder, where a test starts through it."""
        try:
            return subprocess.run([str(exe or self.exe), *args], env=self.env, stdin=subprocess.DEVNULL,
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60).returncode
        except subprocess.TimeoutExpired:
            return "timeout"

    def alive(self) -> bool:
        return self.proc is not None and self.proc.poll() is None

    def apps(self) -> list:
        """The app's processes in this profile (never another astromech on the machine)."""
        out = []
        for p in self.ps.process_iter(["name"]):
            try:
                if (p.info["name"] or "").lower().startswith("astromech-core"):
                    env = p.environ()
                    if str(self.root) in (env.get("LOCALAPPDATA"), env.get("XDG_DATA_HOME")):
                        out.append(p)
            except self.ps.Error:
                pass
        return out

    def hud(self) -> list:
        """The GPUI HUD helper process(es) in this profile (never another astromech on the machine)."""
        out = []
        for p in self.ps.process_iter(["name"]):
            try:
                if (p.info["name"] or "").lower().startswith("astromech-hud"):
                    env = p.environ()
                    if str(self.root) in (env.get("LOCALAPPDATA"), env.get("XDG_DATA_HOME")):
                        out.append(p)
            except self.ps.Error:
                pass
        return out

    def hud_pids(self) -> list[int]:
        return sorted(p.pid for p in self.hud())

    def shell(self) -> list:
        """Every running process whose executable is in the shell folder beside the app."""
        found = []
        for p in self.ps.process_iter(["exe"]):
            try:
                exe = p.info["exe"]
                if exe and Path(exe).resolve().is_relative_to(self.shell_dir):
                    found.append(p)
            except (self.ps.Error, OSError):
                pass
        return found

    def shell_pids(self) -> list[int]:
        return sorted(p.pid for p in self.shell())

    def endpoint(self) -> dict | None:
        try:
            return json.loads(self.endpoint_file.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None

    def call(self, cmd: str, **extra) -> tuple[bool, object]:
        """One control API request: (ok, value or error)."""
        ep = self.endpoint()
        if not ep:
            return False, "no endpoint file"
        try:
            with socket.create_connection(("127.0.0.1", ep["port"]), timeout=5) as s:
                s.sendall((json.dumps({"token": ep["token"], "cmd": cmd, **extra}) + "\n").encode())
                reply = json.loads(s.makefile().readline())
        except (OSError, ValueError) as e:
            return False, f"{cmd}: {e}"
        return (True, reply.get("value")) if reply.get("ok") else (False, reply.get("error"))

    def state(self) -> dict | None:
        """`ui_state`: `{window, tray, page, window_pid}`, or None if the control API didn't answer."""
        ok, v = self.call("ui_state")
        return v if ok and isinstance(v, dict) else None

    def lines(self, text: str) -> list[str]:
        try:
            return [line for line in self.log.read_text(encoding="utf-8", errors="replace").splitlines() if text in line]
        except OSError:
            return []

    def page_loads(self) -> list[str]:
        return self.lines("window: page loaded")

    def tray(self) -> str:
        """`rect`, `fallback` (built, as the log says, but no rectangle), `none` or `no answer`."""
        v = self.state()
        if v is None:
            return "no answer"
        if v.get("tray"):
            return "rect"
        return "fallback" if self.lines("tray icon ready") else "none"

    def quit(self) -> None:
        """Quit the app (`--quit`), and make sure nothing of it is left in the profile."""
        try:
            subprocess.run([str(self.exe), "--quit"], env=self.env, timeout=30, stdin=subprocess.DEVNULL,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        except (OSError, subprocess.TimeoutExpired):
            pass
        wait(lambda: not self.apps(), 10.0)
        self.kill_all()

    def kill_all(self) -> None:
        for p in self.apps() + self.hud() + self.shell():
            try:
                p.kill()
            except self.ps.Error:
                pass
        wait(lambda: not self.apps() and not self.hud() and not self.shell(), 5.0)


class Front:
    """Another program's window to stand in front of the app's (Windows), so that the app's
    window coming forward shows the foreground was passed to it. `ok` is false where the session
    lets this process put no window in front: the foreground is then not checked."""

    def __init__(self):
        self.hwnd = decoy() if os.name == "nt" else None
        self.ok = bool(self.hwnd) and to_front(self.hwnd)

    def again(self, app_pid: int | None) -> bool:
        """Put the decoy back in front of the app's window."""
        return self.ok and to_front(self.hwnd) and foreground_pid() != app_pid

    def close(self) -> None:
        if self.hwnd:
            user32.DestroyWindow(self.hwnd)


def group(app: App) -> list[int]:
    return ([app.proc.pid] if app.alive() else []) + app.shell_pids()


def core_uss_mb(app: App) -> float | None:
    try:
        return round(app.ps.Process(app.proc.pid).memory_full_info().uss / 2**20, 1)
    except app.ps.Error:
        return None


def sample(app: App, seconds: float, action=None) -> dict:
    """Memory each second, and CPU time over `seconds`, of the core and the shell's processes;
    `action(i)` runs each second."""
    ps = app.ps
    first, last, mems, counts, seen, names = {}, {}, [], [], set(), set()
    t0 = time.time()
    i = 0
    while True:
        if action:
            action(i)
        i += 1
        shell = app.shell_pids()
        seen |= set(shell)
        pids = ([app.proc.pid] if app.alive() else []) + app.hud_pids() + shell
        total = 0
        for pid in pids:
            try:
                p = ps.Process(pid)
                total += p.memory_full_info().uss
                c = p.cpu_times()
                first.setdefault(pid, c.user + c.system)
                last[pid] = c.user + c.system
                names.add(p.name())
            except ps.Error:
                pass
        mems.append(total / 2**20)
        counts.append(len(pids))
        if time.time() - t0 >= seconds:
            break
        pump()
        time.sleep(1)
    wall = max(time.time() - t0, 0.001)
    used = sum(last[p] - first[p] for p in last)
    return {
        "seconds": round(wall, 1),
        "uss_mb_mean": round(statistics.mean(mems), 1),
        "uss_mb_max": round(max(mems), 1),
        "cpu_core_pct": round(100 * used / wall, 2),
        "cpu_machine_pct": round(100 * used / wall / (os.cpu_count() or 1), 2),
        "processes_max": max(counts),
        "names": sorted(names),
        "shell_pids": sorted(seen),
    }


def open_window(app: App, front: Front, route: str, timeout: float) -> dict:
    """A second start with `--route` while the window is closed: its exit code, the seconds from
    it to the window's page load (None if none came within `timeout`), and where the window
    then is."""
    behind = front.again(None)
    loads = len(app.page_loads())
    t0 = time.perf_counter()
    code = app.second(None, "--route", route)
    loaded = wait(lambda: len(app.page_loads()) > loads, timeout - (time.perf_counter() - t0), 0.02)
    took = round(time.perf_counter() - t0, 3) if loaded else None
    o: dict = {"exit_code": code, "page_load_s": took, "route": route}
    if loaded:
        o["shell_ms"] = int(app.page_loads()[-1].split("page loaded ")[1].split(" ms")[0])
    ui = wait(lambda: (lambda u: u if u and u.get("window") == "open" and u.get("page") == route else None)(app.state()), 10.0) or {}
    pid = ui.get("window_pid")
    o.update(at_route=bool(ui), window_pid=pid, shell_owns_window=pid is not None and pid in app.shell_pids())
    if behind and pid is not None:
        o["in_front"] = bool(wait(lambda: foreground_pid() == pid, 10.0))
    return o


def focus(app: App, front: Front, hwnd: int, pid: int, how: str, route: str, exe: Path | None = None) -> dict:
    """With another window in front (and the app's minimised, for `how` "minimised"), a second
    start with `--route`: the open window must come to the front at that page."""
    if how == "minimised":
        user32.ShowWindow(hwnd, 6)
    f: dict = {"how": f"{how}, by {(exe or app.exe).name}", "route": route}
    if not front.again(pid):
        return {**f, "error": "couldn't put the other window back in front"}
    f["exit_code"] = app.second(exe, "--route", route)
    f["in_front"] = bool(wait(lambda: foreground_pid() == pid and not user32.IsIconic(hwnd), 10.0))
    f["at_route"] = bool(wait(lambda: (app.state() or {}).get("page") == route, 10.0))
    f["same_window"] = (app.state() or {}).get("window_pid") == pid
    return f


def gone(app: App, t0: float) -> dict:
    """After a close, a kill or quit at `t0`: when the window was reported closed, when no
    process of the shell's was left, and the core's state."""
    closed = wait(lambda: (v := app.state()) and v.get("window") == "closed" and v.get("window_pid") is None, 10.0)
    t_closed = round(time.perf_counter() - t0, 2)
    left = wait(lambda: not app.shell(), max(0.0, CLOSE_MAX_S - (time.perf_counter() - t0)))
    t_gone = round(time.perf_counter() - t0, 2)
    return {"window_closed_s": t_closed if closed else None, "shell_gone_s": t_gone if left else None,
            "shell_left": app.shell_pids(), "app_alive": app.alive(), "control": app.state() is not None,
            "app_processes": len(app.apps()), "tray": app.tray()}


def measure(a, psutil) -> dict:
    root = Path(tempfile.mkdtemp(prefix="app-cost-", dir=a.work))
    app = App(a.app, root, a.page, free_port(), psutil)
    windows = os.name == "nt"
    skipped = {}
    if a.checks_only:
        skipped.update(page_changes="--checks-only", timing="--checks-only", cpu="--checks-only")
    if not windows:
        skipped.update(cycles="Windows only (WM_CLOSE)", window_size="Windows only", raw_input="Windows only",
                       foreground="Windows only", tray="Windows only (the build elsewhere has no tray icon)")
    r: dict = {"checks_only": a.checks_only, "skipped": skipped, "opens_s": [], "shell_ms": [], "log": str(app.log),
               "window_log": str(app.window_log), "hud_log": str(app.hud_log)}
    front = None
    try:
        # 1. Windowless.
        wl = r["windowless"] = {}
        wl["started_s"] = round(app.launch(["--background"], a.timeout), 2)
        wait(lambda: app.tray() == "rect", 10.0, 0.5)
        wl["tray"] = app.tray()
        if windows:
            presses = Presses(app.endpoint())
            try:
                wl["press"] = presses.heard()
            finally:
                presses.close()
        if a.checks_only:
            time.sleep(3)
            wl["shell_pids"] = app.shell_pids()
        else:
            time.sleep(a.settle)
            wl["cost"] = sample(app, a.idle_seconds)
            wl["shell_pids"] = wl["cost"]["shell_pids"]
        ui = app.state() or {}
        wl.update(app_processes=len(app.apps()), alive=app.alive(), window=ui.get("window"), window_pid=ui.get("window_pid"))

        # 2. Open, by a second start, in front of another window.
        front = Front()
        if windows and not front.ok:
            # Not skipped: on Windows the foreground is part of what an open is.
            r["foreground_note"] = "this session let the harness put no window in front, so no open could be shown to come forward"
        op = r["open"] = open_window(app, front, LIST_PAGE, a.timeout)
        record_open(r, op)
        pid = op.get("window_pid")
        op["shell"] = app.shell_pids()
        token = (app.endpoint() or {}).get("token")
        cmdlines = []
        for p in [psutil.Process(app.proc.pid), *app.shell()]:
            try:
                cmdlines.append(" ".join(p.cmdline()))
            except psutil.Error:
                pass
        op["command_lines"] = len(cmdlines)
        op["token_in"] = sum(1 for c in cmdlines if token and token in c) if token else None
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{app.debug_port}/json/version", timeout=10) as res:
                op["devtools"] = json.loads(res.read()).get("Browser")
        except (OSError, ValueError) as e:
            op["devtools_error"] = str(e)
        hwnd = (wait(lambda: window_of(pid), 10.0) if pid else None) if windows else None
        if hwnd:
            op["size"] = window_size(hwnd)
        if not a.checks_only:
            time.sleep(a.settle)
            op["cost"] = sample(app, a.idle_seconds)
            r["in_use"] = page_changes(app, a.use_seconds)

        # 3. Open, focus and close, over CYCLES cycles.
        if windows:
            r["cycles"] = []
            forwarder = app.exe.with_name("astromech-shell.exe")
            for i in range(CYCLES):
                c: dict = {"cycle": i + 1}
                r["cycles"].append(c)
                if i:
                    c["reopen"] = open_window(app, front, PAGES[i], a.timeout)
                    record_open(r, c["reopen"])
                    pid = c["reopen"].get("window_pid")
                    hwnd = wait(lambda: window_of(pid), 10.0) if pid else None
                if not hwnd:
                    c["error"] = f"no window titled {TITLE!r} in process {pid}"
                    continue
                if front.ok:
                    cases = [("open", "settings", None)]
                    if i == 0:
                        cases.append(("minimised", "engineering", None))
                        if forwarder.is_file():
                            cases.append(("open", "trade", forwarder))
                    c["focuses"] = [focus(app, front, hwnd, pid, how, page, exe) for how, page, exe in cases]
                    if i == 0:
                        r["foreground_note"] = lock_note(app, front, pid)
                t0 = time.perf_counter()
                user32.PostMessageW(hwnd, 0x0010, 0, 0)  # WM_CLOSE
                c["close"] = gone(app, t0)
                if not a.checks_only:
                    time.sleep(max(0.0, AFTER_CLOSE_S - (time.perf_counter() - t0)))
                    c["uss_after_mb"] = core_uss_mb(app)

        # 4. The shell killed with the window open.
        cr: dict = r.setdefault("crash", {})
        if (app.state() or {}).get("window") != "open":
            cr["open"] = open_window(app, front, LIST_PAGE, a.timeout)
        victim = (app.state() or {}).get("window_pid")
        presses = Presses(app.endpoint()) if windows else None
        try:
            if presses:
                cr["press_before"] = presses.heard()
            if victim is None:
                cr["error"] = "no window to kill"
            else:
                t0 = time.perf_counter()
                psutil.Process(victim).kill()
                cr["killed"] = victim
                cr.update(gone(app, t0))
                if presses:
                    cr["press_after"] = presses.heard()
        finally:
            if presses:
                presses.close()
        cr["reopen"] = open_window(app, front, "settings", a.timeout)
        cr["new_window"] = cr["reopen"].get("window_pid") not in (None, victim)

        # 5. Quit with the window open.
        q: dict = {"window_before": (app.state() or {}).get("window"), "shell_before": len(app.shell())}
        code = app.second(None, "--quit")
        try:
            q["exit_code"] = app.proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            q["exit_code"] = None
        wait(lambda: not app.shell() and not app.hud(), CLOSE_MAX_S)
        r["quit"] = {**q, "quit_exit_code": code, "shell_left": app.shell_pids(), "hud_left": app.hud_pids()}
        app.kill_all()

        # 6. The app not running: a start with no arguments opens its window.
        if not a.checks_only:
            r["not_running_s"] = cold_start(app, a.timeout)
    except Exception as e:  # the report says where it stopped; the gates with no data fail
        r["error"] = f"{type(e).__name__}: {e}"
    finally:
        if front:
            front.close()
        app.quit()
    return r


def record_open(r: dict, o: dict) -> None:
    if o.get("page_load_s") is not None:
        r["opens_s"].append(o["page_load_s"])
        r["shell_ms"].append(o.get("shell_ms"))


def lock_note(app: App, front: Front, pid: int) -> str:
    """An open asked over the control API alone, which passes no right to the foreground along:
    where Windows keeps its foreground lock the window then stays behind. Says which happened;
    not a gate, since a session may not keep the lock."""
    if not front.again(pid):
        return "the other window couldn't be put back in front for the control-API open"
    ok, err = app.call("open_window", route="keybinds")
    if not ok:
        return f"open_window over the control API failed: {err}"
    wait(lambda: (app.state() or {}).get("page") == "keybinds", 10.0)
    time.sleep(2)
    pump()
    if foreground_pid() != pid:
        return ("asked over the control API alone, with nothing passed along, the window stayed behind: the "
                "chain of `AllowSetForegroundWindow` is what brings it forward")
    return ("asked over the control API alone, the window came forward too: this session keeps no foreground "
            "lock, so the foreground checks prove less here")


def page_changes(app: App, seconds: float) -> dict:
    """A second start with `--route <page>` every 2 s over `seconds`: each hands its page to the
    running window and exits, and the window shows it."""
    pid = (app.state() or {}).get("window_pid")
    codes, reached = [], 0

    def switch(i):
        nonlocal reached
        if i % 2 == 0:
            page = PAGES[(i // 2 + 1) % len(PAGES)]
            codes.append(app.second(None, "--route", page))
            reached += bool(wait(lambda: (app.state() or {}).get("page") == page, 5.0, 0.05))

    cost = sample(app, seconds, switch)
    return {"cost": cost, "switches": len(codes), "switch_exit_codes": sorted(set(codes), key=str), "reached": reached,
            "window_changed": (app.state() or {}).get("window_pid") != pid}


def cold_start(app: App, timeout: float) -> float | None:
    """The app not running: seconds from starting it (no arguments, so with its window) to the
    window's page load. The app is quit after."""
    seen = len(app.page_loads())
    t0 = time.perf_counter()
    app.proc = subprocess.Popen([str(app.exe), *app.args], env=app.env, stdin=subprocess.DEVNULL,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        loaded = wait(lambda: len(app.page_loads()) > seen or app.proc.poll() is not None, timeout, 0.01)
        return round(time.perf_counter() - t0, 3) if loaded and len(app.page_loads()) > seen else None
    finally:
        app.quit()


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def git_commit() -> str:
    try:
        return os.environ.get("GITHUB_SHA") or subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    except Exception:
        return "unknown"


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--app", type=Path, required=True, help="astromech-core(.exe), with the window's shell/ beside it")
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--page", type=Path, default=None,
                   help="the built page (app/dist), for a build without the page embedded")
    p.add_argument("--work", type=Path, default=None, help="where the scratch profile goes (default: temp)")
    p.add_argument("--checks-only", action="store_true",
                   help="the lifecycle checks only: no idle stretches, page changes or waits after the closes")
    p.add_argument("--settle", type=float, default=10.0, help="seconds to settle before each idle stretch")
    p.add_argument("--idle-seconds", type=float, default=30.0)
    p.add_argument("--use-seconds", type=float, default=30.0)
    p.add_argument("--timeout", type=float, default=60.0,
                   help="seconds a start may take to its page load or control API")
    a = p.parse_args(argv)
    # The Windows console is cp1252; the report isn't.
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    import psutil

    exe = a.app.resolve()
    shell = exe.parent / "shell"
    need = [exe, shell / ("astromech-window.exe" if os.name == "nt" else "astromech-window"), shell / "version"]
    if a.page:
        need.append(a.page / "index.html")
    missing = [str(n) for n in need if not n.is_file()]
    if missing:
        print("missing: " + ", ".join(missing))
        return 2
    a.out.mkdir(parents=True, exist_ok=True)
    started = time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime())
    results = measure(a, psutil)
    rep = {
        "electron": (shell / "version").read_text(encoding="utf-8").strip(),
        "host": f"{platform.system()} {platform.release()} ({platform.machine()}, {os.cpu_count()} CPUs)",
        "commit": git_commit(),
        "started": started,
        "checks": judge(results),
        "results": results,
    }
    (a.out / "report.json").write_text(json.dumps(rep, indent=1, default=str), encoding="utf-8")
    for log in (results["log"], results["window_log"], results.get("hud_log")):
        if not log:
            continue
        try:
            shutil.copyfile(log, a.out / Path(log).name)
        except OSError:
            pass
    md = markdown(rep)
    (a.out / "report.md").write_text(md, encoding="utf-8")
    print(md)
    return 1 if failed(rep["checks"]) else 0


if __name__ == "__main__":
    sys.exit(main())
