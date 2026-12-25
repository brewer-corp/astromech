#!/usr/bin/env python3
"""Tests for the app window lifecycle and cost harness's judging and report (scripts/app_cost.py).
Runs anywhere: python3 scripts/test_app_cost.py"""

import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import app_cost as w  # noqa: E402

PRESS = {"device": "Keyboard", "key": "Key_F15", "kind": "key", "down": True}
CHECKS_ONLY = {"page_changes": "--checks-only", "timing": "--checks-only", "cpu": "--checks-only"}
LINUX = {"cycles": "Windows only (WM_CLOSE)", "window_size": "Windows only", "raw_input": "Windows only",
         "foreground": "Windows only", "tray": "Windows only (the build elsewhere has no tray icon)"}


def cost(mb=180.0, cpu=0.25, pids=(11, 12, 13)):
    return {"seconds": 30.0, "uss_mb_mean": mb - 2, "uss_mb_max": mb, "cpu_core_pct": cpu * 4,
            "cpu_machine_pct": cpu, "processes_max": 1 + len(pids), "names": ["astromech-core.exe"],
            "shell_pids": list(pids)}


def opened(route="keybinds", pid=11, took=0.9):
    return {"exit_code": 0, "page_load_s": took, "route": route, "shell_ms": 700, "at_route": True, "window_pid": pid,
            "shell_owns_window": True, "in_front": True}


def focused(how="open, by astromech-core.exe", route="settings"):
    return {"how": how, "route": route, "exit_code": 0, "in_front": True, "at_route": True, "same_window": True}


def closed(gone=1.2, tray="rect"):
    return {"window_closed_s": 0.3, "shell_gone_s": gone, "shell_left": [], "app_alive": True, "control": True,
            "app_processes": 1, "tray": tray}


def cycle(n):
    c = {"cycle": n, "focuses": [focused()], "close": closed(), "uss_after_mb": 9.5 - n / 2}
    if n == 1:
        c["focuses"] += [focused("minimised, by astromech-core.exe", "engineering"),
                         focused("open, by astromech-shell.exe", "trade")]
    else:
        c["reopen"] = opened("materials", 20 + n)
    return c


def windows_run():
    """A Windows run within every gate."""
    return {
        "checks_only": False, "skipped": {}, "opens_s": [0.9, 0.7, 0.8, 0.75, 0.7], "shell_ms": [700, 500, 600, 550, 500],
        "not_running_s": 1.1, "foreground_note": "stayed behind",
        "windowless": {"tray": "rect", "press": PRESS, "cost": cost(3.4, 0.0, ()), "shell_pids": [], "app_processes": 1,
                       "alive": True, "window": "closed", "window_pid": None},
        "open": {**opened(), "shell": [11, 12, 13], "command_lines": 4, "token_in": 0, "devtools": "Chrome/140.0",
                 "size": {"got": "1008 x 700", "want": "1008 x 700", "room": "1008 x 729", "scale": "1", "ok": True,
                          "dark": True},
                 "cost": cost()},
        "in_use": {"cost": cost(220.0, 6.0), "switches": 15, "switch_exit_codes": [0], "reached": 15,
                   "window_changed": False},
        "cycles": [cycle(i) for i in range(1, 6)],
        "crash": {"killed": 25, "press_before": PRESS, "press_after": PRESS, **closed(0.8), "reopen": opened("settings", 31),
                  "new_window": True},
        "quit": {"window_before": "open", "shell_before": 3, "exit_code": 0, "quit_exit_code": 0, "shell_left": [],
                 "hud_left": []},
    }


def verdicts(r):
    return {c["id"]: c["verdict"] for c in w.judge(r)}


GATES = ["windowless", "raw_input_windowless", "open", "token", "devtools", "minimum_size", "page_changes", "cycles",
         "app_alive", "window_crash", "quit", "window_open", "idle_cpu_windowless", "idle_cpu_open"]


class Judge(unittest.TestCase):
    def test_a_passing_run(self):
        v = verdicts(windows_run())
        self.assertEqual({k: v[k] for k in GATES}, {k: w.PASS for k in GATES})
        self.assertEqual(v["tray"], w.PASS)
        self.assertFalse(w.failed(w.judge(windows_run())))

    def test_memory_is_reported_with_no_pass_mark(self):
        r = windows_run()
        r["windowless"]["cost"]["uss_mb_max"] = 900.0
        r["open"]["cost"]["uss_mb_max"] = 2000.0
        v = verdicts(r)
        for k in ("memory_windowless", "memory_open", "memory_closed"):
            self.assertEqual(v[k], w.REPORTED, k)
        self.assertFalse(w.failed(w.judge(r)))

    def test_a_shell_process_windowless_fails(self):
        for key, bad in (("shell_pids", [40]), ("app_processes", 2), ("window", "open"), ("window_pid", 40), ("alive", False)):
            r = windows_run()
            r["windowless"][key] = bad
            self.assertEqual(verdicts(r)["windowless"], w.FAIL, key)
        r = windows_run()
        del r["windowless"]["shell_pids"]  # not measured is not none
        self.assertEqual(verdicts(r)["windowless"], w.FAIL)

    def test_a_shell_process_left_after_a_close_fails(self):
        r = windows_run()
        r["cycles"][2]["close"].update(shell_gone_s=None, shell_left=[99])
        rows = w.judge(r)
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)
        self.assertIn("left [99]", next(c for c in rows if c["id"] == "cycles")["value"])

    def test_a_close_must_free_the_shell_within_15_s(self):
        r = windows_run()
        r["cycles"][0]["close"]["shell_gone_s"] = 15.0
        self.assertEqual(verdicts(r)["cycles"], w.PASS)
        r["cycles"][0]["close"]["shell_gone_s"] = 15.01
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)

    def test_every_cycle_must_run(self):
        r = windows_run()
        r["cycles"] = r["cycles"][:4]
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)
        self.assertEqual(verdicts(r)["app_alive"], w.FAIL)
        r["cycles"] = []
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)

    def test_a_reopen_that_doesnt_load_in_front_at_its_page_fails_the_cycle(self):
        # Finding astromech-zocz: a reopen that timed out or loaded nothing isn't a passing cycle.
        for key, bad in (("exit_code", "timeout"), ("exit_code", 1), ("page_load_s", None), ("at_route", False),
                         ("shell_owns_window", False), ("in_front", False)):
            r = windows_run()
            r["cycles"][2]["reopen"][key] = bad
            self.assertEqual(verdicts(r)["cycles"], w.FAIL, key)
        r = windows_run()
        del r["cycles"][2]["reopen"]
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)

    def test_each_focus_must_bring_the_same_window_to_the_front_at_its_page(self):
        for key, bad in (("in_front", False), ("at_route", False), ("same_window", False), ("exit_code", 1)):
            r = windows_run()
            r["cycles"][0]["focuses"][2][key] = bad
            self.assertEqual(verdicts(r)["cycles"], w.FAIL, key)
        r = windows_run()
        r["cycles"][3]["focuses"] = []  # a cycle that checked no focus is not a pass
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)
        r = windows_run()
        r["cycles"][3]["focuses"] = [{"how": "open", "error": "couldn't put the other window back in front"}]
        self.assertEqual(verdicts(r)["cycles"], w.FAIL)

    def test_on_windows_an_open_that_was_not_shown_in_front_fails(self):
        # A session that lets the harness put no window in front proves nothing about the foreground.
        r = windows_run()
        del r["open"]["in_front"]
        self.assertEqual(verdicts(r)["open"], w.FAIL)

    def test_the_core_must_outlive_each_close_and_the_crash(self):
        for key in ("app_alive", "control"):
            r = windows_run()
            r["cycles"][1]["close"][key] = False
            self.assertEqual(verdicts(r)["app_alive"], w.FAIL, key)
            r = windows_run()
            r["crash"][key] = False
            self.assertEqual(verdicts(r)["app_alive"], w.FAIL, key)
        r = windows_run()
        del r["crash"]
        self.assertEqual(verdicts(r)["app_alive"], w.FAIL)

    def test_the_crash_must_leave_the_tray_and_raw_input_and_reopen_a_new_window(self):
        for key, bad in (("killed", None), ("shell_gone_s", None), ("shell_left", [26]), ("tray", "none"),
                         ("press_before", None), ("press_after", None), ("new_window", False)):
            r = windows_run()
            r["crash"][key] = bad
            self.assertEqual(verdicts(r)["window_crash"], w.FAIL, key)
        for key, bad in (("exit_code", 1), ("page_load_s", None), ("in_front", False)):
            r = windows_run()
            r["crash"]["reopen"][key] = bad
            self.assertEqual(verdicts(r)["window_crash"], w.FAIL, key)

    def test_raw_input_windowless(self):
        r = windows_run()
        r["windowless"]["press"] = None
        self.assertEqual(verdicts(r)["raw_input_windowless"], w.FAIL)

    def test_the_token_devtools_and_the_minimum_size(self):
        for gid, key, bad in (("token", "token_in", 1), ("token", "token_in", None), ("token", "command_lines", 2),
                              ("devtools", "devtools", None)):
            r = windows_run()
            r["open"][key] = bad
            self.assertEqual(verdicts(r)[gid], w.FAIL, (gid, key))
        for key in ("ok", "dark"):
            r = windows_run()
            r["open"]["size"][key] = False
            self.assertEqual(verdicts(r)["minimum_size"], w.FAIL, key)
        r = windows_run()
        del r["open"]["size"]
        self.assertEqual(verdicts(r)["minimum_size"], w.FAIL)

    def test_the_tray_fallback_is_degraded_not_a_pass(self):
        # No notification area all along: every reading is the fallback.
        r = windows_run()
        r["windowless"]["tray"] = "fallback"
        for e in [c["close"] for c in r["cycles"]] + [r["crash"]]:
            e["tray"] = "fallback"
        rows = w.judge(r)
        self.assertEqual(verdicts(r)["tray"], w.DEGRADED)
        self.assertFalse(w.failed(rows))
        self.assertIn("**DEGRADED**", w.markdown(report(r)))
        r["cycles"][4]["close"]["tray"] = "none"
        self.assertEqual(verdicts(r)["tray"], w.FAIL)
        self.assertEqual(w.tray_verdict([]), w.FAIL)

    def test_a_tray_that_loses_its_rectangle_fails(self):
        # Finding astromech-m6f9: rect at first, then fallback, is a lost icon, not a degradation.
        r = windows_run()
        r["cycles"][3]["close"]["tray"] = "fallback"
        r["crash"]["tray"] = "fallback"
        self.assertEqual(verdicts(r)["tray"], w.FAIL)
        self.assertEqual(w.tray_verdict(["fallback", "fallback"]), w.DEGRADED)

    def test_quit(self):
        for key, bad in (("exit_code", 1), ("exit_code", None), ("shell_left", [3]), ("hud_left", [44]),
                         ("window_before", "closed"), ("window_before", None), ("shell_before", 0)):
            r = windows_run()
            r["quit"][key] = bad
            self.assertEqual(verdicts(r)["quit"], w.FAIL, key)

    def test_open(self):
        for key, bad in (("exit_code", 1), ("page_load_s", None), ("shell", []), ("at_route", False),
                         ("shell_owns_window", False)):
            r = windows_run()
            r["open"][key] = bad
            self.assertEqual(verdicts(r)["open"], w.FAIL, key)

    def test_page_changes_must_reach_the_window(self):
        for key, bad in (("window_changed", True), ("reached", 14), ("switch_exit_codes", [0, 1]), ("switches", 0)):
            r = windows_run()
            r["in_use"][key] = bad
            self.assertEqual(verdicts(r)["page_changes"], w.FAIL, key)

    def test_the_median_window_open(self):
        r = windows_run()
        r["opens_s"] = [5.0, 1.9, 1.99, 1.8, 3.0]  # a slow first open, in a new profile, doesn't fail it
        self.assertEqual(verdicts(r)["window_open"], w.PASS)
        r["opens_s"] = [1.9, 2.0, 2.4, 2.1, 1.0]
        self.assertEqual(verdicts(r)["window_open"], w.FAIL)
        r["opens_s"] = [0.6, 0.6, 0.6, 0.6]  # every cycle's open is a sample
        self.assertEqual(verdicts(r)["window_open"], w.FAIL)

    def test_idle_cpu_windowless_and_open(self):
        for where, gid in (("windowless", "idle_cpu_windowless"), ("open", "idle_cpu_open")):
            r = windows_run()
            r[where]["cost"]["cpu_machine_pct"] = 1.0
            self.assertEqual(verdicts(r)[gid], w.PASS)
            r[where]["cost"]["cpu_machine_pct"] = 1.01
            self.assertEqual(verdicts(r)[gid], w.FAIL)
        r = windows_run()
        r["open"]["cost"]["shell_pids"] = []  # a window nobody saw measured is not a pass
        self.assertEqual(verdicts(r)["idle_cpu_open"], w.FAIL)

    def test_a_run_that_stopped_early_fails(self):
        r = {"checks_only": False, "skipped": {}, "opens_s": [], "error": "RuntimeError: no control API within 60 s"}
        rows = w.judge(r)
        self.assertEqual({c["id"]: c["verdict"] for c in rows if c["id"] in GATES}, {k: w.FAIL for k in GATES})
        self.assertIn("stopped early", w.markdown(report(r)))

    def test_checks_only_judges_the_checks_and_not_the_cost(self):
        r = windows_run()
        r["checks_only"] = True
        r["skipped"] = dict(CHECKS_ONLY)
        del r["in_use"], r["windowless"]["cost"], r["open"]["cost"], r["not_running_s"]
        r["opens_s"] = [13.0, 4.0, 4.0, 4.0, 4.0]
        v = verdicts(r)
        for k in ("page_changes", "window_open", "idle_cpu_windowless", "idle_cpu_open", "memory_closed"):
            self.assertEqual(v[k], w.NOT_RUN, k)
        for k in ("windowless", "raw_input_windowless", "open", "token", "devtools", "minimum_size", "cycles",
                  "app_alive", "window_crash", "quit"):
            self.assertEqual(v[k], w.PASS, k)
        self.assertFalse(w.failed(w.judge(r)))
        r["cycles"][0]["close"]["shell_gone_s"] = None
        self.assertTrue(w.failed(w.judge(r)))

    def test_off_windows_the_windows_only_steps_are_not_run(self):
        r = windows_run()
        r["skipped"] = dict(LINUX)
        del r["cycles"], r["open"]["size"], r["open"]["in_front"], r["windowless"]["press"]
        del r["crash"]["press_before"], r["crash"]["press_after"], r["crash"]["reopen"]["in_front"]
        r["opens_s"] = [0.9, 0.8]
        r["windowless"]["tray"] = r["crash"]["tray"] = "none"
        v = verdicts(r)
        for k in ("cycles", "minimum_size", "raw_input_windowless", "memory_closed", "tray"):
            self.assertEqual(v[k], w.NOT_RUN, k)
        for k in ("windowless", "open", "app_alive", "window_crash", "quit", "window_open"):
            self.assertEqual(v[k], w.PASS, k)
        self.assertFalse(w.failed(w.judge(r)))


def report(r):
    return {"electron": "45.8.2", "host": "test", "commit": "abc", "started": "now", "checks": w.judge(r), "results": r}


class Report(unittest.TestCase):
    def test_a_passing_report_shows_each_cycle(self):
        md = w.markdown(report(windows_run()))
        self.assertNotIn("**FAIL**", md)
        self.assertIn("## Open, focus and close (5 cycles)", md)
        for c in windows_run()["cycles"]:
            self.assertIn(f"| {c['cycle']} |", md)
            self.assertIn(f"| {c['uss_after_mb']} |", md)
        self.assertIn("| 3 of 3 |", md)
        self.assertEqual(md.count("| reported |"), 3)

    def test_a_failing_report(self):
        r = windows_run()
        r["cycles"][4]["close"]["shell_gone_s"] = None
        r["quit"]["exit_code"] = 1
        md = w.markdown(report(r))
        self.assertEqual(md.count("**FAIL**"), 2)

    def test_the_report_doesnt_change_the_results(self):
        r = windows_run()
        before = copy.deepcopy(r)
        w.markdown(report(r))
        self.assertEqual(r, before)


if __name__ == "__main__":
    unittest.main()
