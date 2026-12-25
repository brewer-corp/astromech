#!/usr/bin/env python3
"""The app's window in its Electron shell, run by the real core: open, focus, close, crash, quit.

    python scripts/window_smoke.py --app target/debug/astromech-core.exe --page app/dist

Runs `astromech-core` in a scratch profile, with the shell staged beside it (`node
shell/scripts/stage.js <app's folder>/shell`) and the built page (`pnpm build` in app/), and
checks what item astromech-g5ba promises of the two together:

1. Windowless (`--background`): no process of the shell's runs, and `ui_state` has no window.
2. A second start with `--route keybinds` opens the window there. `ui_state` then names the
   shell's main process (`window_pid`) and the page, and the core's log has the page-load line.
3. The run's token is in no process's command line, the core's and the shell's included.
4. Chromium's DevTools port (`--webview-debug-port`) answers.
5. Windows: the window can't be made smaller than DESIGN.md's 1100 x 700, and its title bar is
   dark.
6. Windows: with another window in front, a second start with `--route settings` brings the
   open window to the front at that page, does so again from the taskbar (minimised), and again
   when started through `astromech-shell.exe`, the forwarder old shortcuts run. The right to
   take the foreground is passed along the three processes with `AllowSetForegroundWindow`
   (second start, core, shell). A last open is asked over the control
   API alone, which passes nothing along: where Windows keeps its foreground lock the window
   then stays behind, and the report says which happened. That line is not a gate, since a
   session may not keep the lock.
7. Windows: WM_CLOSE to the window, as a click on X. The window is reported closed, the core
   runs on, and no process of the shell's is left within 15 s.
8. The window is opened again and the shell's main process killed. The core runs on and says
   the window is gone, no process of the shell's is left, and the next open works.
9. `--quit` with the window open: the core exits 0 and no process of the shell's is left.

A process is the shell's when its executable is in the staged `shell` folder. Exit status 1 if
a check fails. Steps 5 to 7 need Windows; elsewhere the report says they didn't run. Needs
psutil. astromech-0enr's `scripts/app_cost.py` grows the measured version of this run.
"""

from __future__ import annotations

import argparse
import faulthandler
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

import psutil

TITLE = "astromech"  # shell/src/main.js
MINIMUM = (1100, 700)  # DESIGN.md Frame; shell/src/window-size.js
GONE_MAX_S = 15.0


class Failed(Exception):
    pass


def wait(pred, what: str, timeout: float = 30.0, step: float = 0.1):
    """`pred`'s first truthy value. On Windows each turn also runs this process's window
    messages, which keeps the decoy window answering."""
    end = time.time() + timeout
    while True:
        if os.name == "nt":
            pump()
        v = pred()
        if v:
            return v
        if time.time() > end:
            raise Failed(f"timed out after {timeout:.0f} s waiting for {what}")
        time.sleep(step)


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
        """A key pressed and let go, as from the keyboard: it goes to the window in front."""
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

    def decoy() -> int:
        """A window of this process's, to stand in front of the app's as another program's would."""
        WS_POPUP, WS_CAPTION, WS_VISIBLE = 0x80000000, 0x00C00000, 0x10000000  # no system menu
        h = user32.CreateWindowExW(0, "STATIC", "astromech window smoke: in front", WS_POPUP | WS_CAPTION | WS_VISIBLE,
                                   40, 40, 500, 300, None, None, None, None)  # fmt: skip
        if not h:
            raise Failed(f"couldn't make the decoy window: {ctypes.get_last_error()}")
        return h

    def to_front(h: int) -> bool:
        """Make this process's window `h` the foreground window, with the last input its own.
        Windows lets a process take the foreground only in some cases; input from it (a tap of
        Alt) is the usual way to be let. That tap goes to whatever window is in front, which may
        be the app's, and Windows lets the process that took the last input come forward by
        itself. So once `h` is in front it is sent a key of its own (F15, which does nothing)
        and this waits until it has it: from then on the app's window comes forward only by a
        right passed to it."""
        VK_MENU, VK_F15, KEYUP, SYSKEYUP = 0x12, 0x7E, 0x0101, 0x0105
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
                print("  NOTE the decoy window came to the front but got no key sent to it", flush=True)
                return False
            time.sleep(0.2)
        return False

else:

    def pump() -> list[tuple[int, int]]:
        return []


# --- the app ------------------------------------------------------------------------------------


class App:
    """The core in a scratch profile: its own data folder, and so its own endpoint and log."""

    def __init__(self, exe: Path, page: Path, root: Path, debug_port: int):
        self.exe, self.page, self.debug_port = exe, page, debug_port
        self.shell_dir = (exe.parent / "shell").resolve()
        self.env = dict(os.environ, LOCALAPPDATA=str(root), XDG_DATA_HOME=str(root))
        self.env.pop("ELECTRON_RUN_AS_NODE", None)
        data = root / "astromech" / "data"
        self.endpoint_file, self.log = data / "core.json", data / "logs" / "astromech-core.log"
        self.window_log = data / "logs" / "astromech-window.log"
        self.proc: subprocess.Popen | None = None

    def start(self, *args: str) -> None:
        cmd = [str(self.exe), "--assets-dir", str(self.page), "--webview-debug-port", str(self.debug_port), *args]
        self.proc = subprocess.Popen(cmd, env=self.env, stdin=subprocess.DEVNULL)
        wait(lambda: self.endpoint() and self.call("status")[0], "the core's control API")

    def second_start(self, *args: str) -> None:
        """What a click on the Start menu's entry runs while the app is up: it hands over and
        exits 0."""
        r = subprocess.run([str(self.exe), *args], env=self.env, stdin=subprocess.DEVNULL, timeout=60)
        if r.returncode != 0:
            raise Failed(f"a second start with {args} exited {r.returncode}")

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

    def ui(self) -> dict:
        ok, v = self.call("ui_state")
        return v if ok and isinstance(v, dict) else {}

    def alive(self) -> bool:
        return self.proc is not None and self.proc.poll() is None and self.call("status")[0]

    def loads(self) -> list[str]:
        try:
            text = self.log.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return []
        return [line for line in text.splitlines() if "window: page loaded" in line]

    def shell_processes(self) -> list[psutil.Process]:
        """Every running process whose executable is in the staged shell folder."""
        found = []
        for p in psutil.process_iter(["exe"]):
            try:
                exe = p.info["exe"]
                if exe and Path(exe).resolve().is_relative_to(self.shell_dir):
                    found.append(p)
            except (psutil.Error, OSError):
                pass
        return found

    def wait_open(self, page: str | None, loads_before: int) -> dict:
        """Until the window is open with a newly loaded page at `page`; its `ui_state`."""
        wait(lambda: len(self.loads()) > loads_before, "the window's page-load line in the core's log", 60)
        return wait(lambda: (lambda u: u if u.get("window") == "open" and u.get("page") == page else None)(self.ui()),
                    f"ui_state to say the window is open at {page}")  # fmt: skip

    def wait_gone(self, what: str) -> float:
        """Until `ui_state` has no window and no process of the shell's is left; how long the
        processes took."""
        t0 = time.time()
        wait(lambda: self.ui().get("window") == "closed", f"ui_state to say the window is closed ({what})", GONE_MAX_S)
        wait(lambda: not self.shell_processes(), f"the shell's processes to exit ({what})", GONE_MAX_S)
        if self.ui().get("window_pid") is not None:
            raise Failed(f"ui_state still names a window process ({what}): {self.ui()}")
        return time.time() - t0

    def stop(self) -> None:
        if self.proc and self.proc.poll() is None:
            self.proc.kill()
        for p in self.shell_processes():
            try:
                p.kill()
            except psutil.Error:
                pass


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def run(app: App, done) -> None:
    # 1. Windowless.
    app.start("--background")
    ui = app.ui()
    if ui.get("window") != "closed" or ui.get("window_pid") is not None or app.shell_processes():
        raise Failed(f"windowless, yet ui_state is {ui} and the shell's processes are {app.shell_processes()}")
    done("windowless: no window, no process of the shell's")

    front = None
    if os.name == "nt":
        front = decoy()
        if not to_front(front):
            front = None

    # 2. A second start opens the window at its page.
    app.second_start("--route", "keybinds")
    ui = app.wait_open("keybinds", 0)
    pid = ui["window_pid"]
    mine = {p.pid for p in app.shell_processes()}
    if pid not in mine:
        raise Failed(f"ui_state's window_pid {pid} is not a process of the shell's ({sorted(mine)})")
    done(f"a second start opened the window at keybinds: {app.loads()[-1].split('window: ')[-1]}, "
         f"window_pid {pid}, {len(mine)} shell processes")  # fmt: skip
    if front:
        wait(lambda: foreground_pid() == pid, "the new window to take the foreground", 10)
        done("the new window opened in front of the window that was")

    # 3. The token is in no command line.
    token = app.endpoint()["token"]
    lines = [" ".join(p.cmdline()) for p in [psutil.Process(app.proc.pid), *app.shell_processes()]]
    if len(lines) < 3 or any(token in line for line in lines):
        raise Failed(f"the run's token is in a command line, or processes are missing: {lines}")
    done(f"the token is in none of {len(lines)} command lines (the core's, the shell's, Chromium's)")

    # 4. DevTools.
    with urllib.request.urlopen(f"http://127.0.0.1:{app.debug_port}/json/version", timeout=10) as r:
        browser = json.loads(r.read())["Browser"]
    done(f"DevTools answers on the port asked for ({browser})")

    if os.name == "nt":
        hwnd = wait(lambda: window_of(pid), f"a window titled {TITLE!r} in process {pid}")
        # 5. Minimum size and the dark title bar.
        # DESIGN.md's 1100 x 700, or the room the display's work area leaves a window's page
        # where that is less (a runner's 1024 x 768 desktop).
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
        size = (client.right / scale, client.bottom / scale)
        if abs(size[0] - want[0]) > 2 or abs(size[1] - want[1]) > 2:
            raise Failed(f"asked to be 400 x 300, the window's page area became {size}; its minimum should be {want} "
                         f"(room {room}, scale {scale:g})")  # fmt: skip
        done(f"asked to be 400 x 300, the window's page area stayed at its minimum, {size[0]:g} x {size[1]:g} "
             f"(the display leaves {room[0]:g} x {room[1]:g}; scale {scale:g})")  # fmt: skip
        dark = wintypes.BOOL()
        hr = dwmapi.DwmGetWindowAttribute(hwnd, 20, ctypes.byref(dark), ctypes.sizeof(dark))  # USE_IMMERSIVE_DARK_MODE
        if hr != 0 or not dark.value:
            raise Failed(f"the title bar isn't dark (DwmGetWindowAttribute: hr {hr:#x}, value {dark.value})")
        done("the title bar is dark")

        # 6. The foreground, along the three processes.
        if not front:
            print("  SKIPPED the foreground checks: this session let the harness put no window in front", flush=True)
        else:
            # The last is a start through astromech-shell.exe, which old shortcuts and pins run:
            # it starts the app's exe beside it with its own arguments and exits.
            forwarder = app.exe.with_name("astromech-shell.exe")
            cases = [("open", "settings", app.exe), ("minimised", "engineering", app.exe)]
            if forwarder.is_file():
                cases.append(("open", "trade", forwarder))
            for how, page, exe in cases:
                if how == "minimised":
                    user32.ShowWindow(hwnd, 6)
                if not to_front(front) or foreground_pid() == pid:
                    raise Failed("couldn't put the decoy window back in front")
                subprocess.run([str(exe), "--route", page], env=app.env, stdin=subprocess.DEVNULL, timeout=60, check=True)
                wait(lambda: foreground_pid() == pid and not user32.IsIconic(hwnd), f"the {how} window to come to the front", 10)
                wait(lambda: app.ui().get("page") == page, f"the window to show {page}")
                done(f"with another window in front, a start of {exe.name} brought the {how} window to the front at {page}")
            to_front(front)
            ok, err = app.call("open_window", route="keybinds")
            if not ok:
                raise Failed(f"open_window over the control API: {err}")
            wait(lambda: app.ui().get("page") == "keybinds", "the window to show keybinds")
            time.sleep(2)
            pump()
            behind = foreground_pid() != pid
            print("  NOTE asked over the control API alone, with nothing passed along, the window "
                  + ("stayed behind: the chain is what brings it forward" if behind else
                     "came forward too: this session keeps no foreground lock, so the checks above prove less here"),
                  flush=True)  # fmt: skip

        # 7. Closed as a click on X.
        user32.PostMessageW(hwnd, 0x0010, 0, 0)  # WM_CLOSE
        took = app.wait_gone("after WM_CLOSE")
        if not app.alive():
            raise Failed("the core didn't outlive its window")
        done(f"WM_CLOSE: the window closed, the core runs on, no shell process left after {took:.1f} s")
    else:
        print("  SKIPPED minimum size, title bar, foreground and WM_CLOSE: Windows only", flush=True)
        app.second_start("--route", "settings")
        wait(lambda: app.ui().get("page") == "settings", "the open window to show settings")
        done("a second start moved the open window to settings")

    # 8. The shell killed.
    if app.ui().get("window") != "open":
        n = len(app.loads())
        app.second_start("--route", "keybinds")
        pid = app.wait_open("keybinds", n)["window_pid"]
    psutil.Process(pid).kill()
    took = app.wait_gone("after the shell was killed")
    if not app.alive():
        raise Failed("the core didn't outlive its killed shell")
    n = len(app.loads())
    app.second_start("--route", "settings")
    again = app.wait_open("settings", n)["window_pid"]
    done(f"shell killed: the core runs on, no shell process left after {took:.1f} s, and the next open "
         f"started a new shell (pid {again})")  # fmt: skip

    # 9. Quit with the window open.
    app.second_start("--quit")
    try:
        code = app.proc.wait(timeout=30)
    except subprocess.TimeoutExpired:
        raise Failed("the core didn't exit within 30 s of --quit") from None
    wait(lambda: not app.shell_processes(), "the shell's processes to exit after quit", GONE_MAX_S)
    if code != 0:
        raise Failed(f"the core exited {code} after --quit")
    done("--quit with the window open: the core exited 0 and no shell process is left")
    if front:
        user32.DestroyWindow(front)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--app", required=True, type=Path, help="astromech-core, with the staged shell/ beside it")
    ap.add_argument("--page", required=True, type=Path, help="the built page (app/dist)")
    args = ap.parse_args()
    exe, page = args.app.resolve(), args.page.resolve()
    shell = exe.parent / "shell" / ("astromech-window.exe" if os.name == "nt" else "astromech-window")
    for need in (exe, shell, page / "index.html"):
        if not need.is_file():
            print(f"missing: {need}")
            return 2
    # Every wait here has its own limit; this says where a run stopped if something else hangs.
    faulthandler.dump_traceback_later(420, exit=True)
    passed = 0

    def done(what: str) -> None:
        nonlocal passed
        passed += 1
        print(f"  PASS {what}", flush=True)

    with tempfile.TemporaryDirectory(prefix="astromech-window-smoke-", ignore_cleanup_errors=True) as root:
        app = App(exe, page, Path(root), free_port())
        try:
            run(app, done)
        except Failed as e:
            print(f"  FAIL {e}")
            for log in (app.log, app.window_log):
                try:
                    print(f"--- {log.name} (last lines)\n" + "\n".join(log.read_text(errors="replace").splitlines()[-40:]))
                except OSError:
                    pass
            return 1
        finally:
            app.stop()
    print(f"window smoke: {passed} checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
