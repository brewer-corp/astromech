import { describe, expect, it } from "vitest";
import { bandRows, byDay, dayLabel, span, when, type Payment, type Visit } from "./logbook";

const v = (ts: string, kind: "system" | "station", via: string): Visit => ({
  ts,
  kind,
  via,
  star_system: "Sol",
  system_address: 10477373803,
  station_name: kind === "station" ? "Abraham Lincoln" : null,
  market_id: kind === "station" ? 128016640 : null,
  jump_dist: via === "FSDJump" ? 4.38 : null,
});

/** A journal timestamp (UTC) for a moment on the commander's own clock, so every case holds in any time zone. */
const at = (y: number, m: number, d: number, h = 0, min = 0, s = 0) => new Date(y, m - 1, d, h, min, s).toISOString();

describe("times on the commander's clock", () => {
  const now = new Date(2026, 9, 17, 9, 0);
  /** "4:30 PM" or "16:30", whichever the machine's clock is. */
  const half4 = /^(4:30\sPM|16:30)$/;
  it.each([
    ["today", at(2026, 10, 17, 16, 30), "Today"],
    ["yesterday, less than a day ago", at(2026, 10, 16, 16, 30), "Yesterday"],
    ["earlier this year", at(2026, 9, 3, 16, 30), "Sep 3"],
    ["another year", at(2025, 12, 31, 16, 30), "Dec 31, 2025"],
  ])("says the day of a time %s, then its clock time", (_, ts, day) => {
    const said = when(ts, now);
    expect(said.startsWith(`${day}, `)).toBe(true);
    expect(said.slice(day.length + 2)).toMatch(half4);
  });
  it("names the second day of a stretch of time only when it is another", () => {
    expect(span(at(2026, 10, 16, 16, 30), at(2026, 10, 16, 18, 5), now)).toMatch(/^Yesterday, \S+(\sPM)? to (6:05\sPM|18:05)$/);
    expect(span(at(2026, 10, 16, 23, 50), at(2026, 10, 17, 0, 10), now)).toMatch(/ to Today, /);
  });
  it("gives back words that aren't a time", () => {
    expect([when("soon", now), dayLabel("someday", now)]).toEqual(["soon", "someday"]);
  });
});

describe("byDay", () => {
  const cases: { name: string; timeline: Visit[]; want: [string, number, number, number][] }[] = [
    { name: "nothing yet", timeline: [], want: [] },
    {
      name: "newest first, one group per day on the commander's calendar; only FSD jumps count as jumps",
      timeline: [
        v(at(2026, 9, 3, 10, 25), "station", "Docked"),
        v(at(2026, 9, 3), "system", "FSDJump"),
        v(at(2026, 9, 2, 23, 59, 59), "system", "CarrierJump"),
        v(at(2026, 9, 2, 10, 20), "system", "FSDJump"),
        v(at(2026, 9, 2, 10, 0, 7), "system", "Location"),
        v(at(2026, 9, 1, 10), "station", "Docked"),
      ],
      // date, jumps, dockings, rows
      want: [
        ["2026-09-03", 1, 1, 2],
        ["2026-09-02", 1, 0, 3],
        ["2026-09-01", 0, 1, 1],
      ],
    },
  ];
  it.each(cases)("$name", ({ timeline, want }) => {
    expect(byDay(timeline).map((d) => [d.date, d.jumps, d.dockings, d.visits.length])).toEqual(want);
  });
});

describe("bandRows", () => {
  const pay = (t: string, kind: string, amount: number): Payment => ({ ts: `2026-09-03T${t}Z`, kind, amount });
  const cases: { name: string; kinds: string[]; timeline: Payment[]; want: [string, [string, number[]][]][] }[] = [
    { name: "nothing earned", kinds: [], timeline: [], want: [] },
    {
      name: "a row per kind in the totals' order; payments in one minute share a mark",
      kinds: ["trade", "bounty"],
      timeline: [
        pay("10:05:00", "bounty", 20000),
        pay("10:18:00", "trade", 1500),
        pay("10:18:00", "trade", 1000),
        pay("10:18:59", "trade", 500),
        pay("10:19:00", "trade", 3000),
      ],
      want: [
        ["trade", [["10:18", [1500, 1000, 500]], ["10:19", [3000]]]],
        ["bounty", [["10:05", [20000]]]],
      ],
    },
  ];
  it.each(cases)("$name", ({ kinds, timeline, want }) => {
    const rows = bandRows(kinds, timeline);
    expect(rows.map((r) => [r.kind, r.marks.map((m) => [m.ts.slice(11, 16), m.payments.map((p) => p.amount)])])).toEqual(want);
  });
});
