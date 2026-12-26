/**
 * The logbook: where the commander has been, from the journal history the core keeps
 * (crates/astromech-history, read by the core's `logbook` command).
 */
import type { Logbook as Book } from "./api/types/Logbook";
import type { Session as Played } from "./api/types/Session";
import type { Payment } from "./api/types/Payment";
import type { Visit } from "./api/types/Visit";
import { call, type Sampled } from "./transport";

export type { Commander } from "./api/types/Commander";
export type { Payment } from "./api/types/Payment";
export type { Place } from "./api/types/Place";
export type { Visit } from "./api/types/Visit";
export type Logbook = Sampled<Book>;
/** A play session; `latest`: no later session has started, so this may be the one being played. */
export type Session = Sampled<Played>;

export async function loadLogbook(query: string, cmdr?: string): Promise<Logbook> {
  return await call("logbook", { query, cmdr: cmdr ?? null });
}

// Times as the commander's own clock shows them: the PC's time zone and its 12 or 24 hour clock,
// in the window's English. The journal writes UTC.
const HOURS = new Intl.DateTimeFormat(undefined, { hour: "numeric" }).resolvedOptions().hourCycle ?? "h23";
const TIME = new Intl.DateTimeFormat("en-US", { hour: HOURS.startsWith("h1") ? "numeric" : "2-digit", minute: "2-digit", hourCycle: HOURS });
const two = (n: number) => String(n).padStart(2, "0");
/** A moment's date on the commander's calendar: "2026-09-03". */
const localDate = (t: Date) => `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}`;

/** "4:30 PM" or "16:30" from a journal timestamp, as the PC's clock shows it. */
export function clock(ts: string): string {
  const t = new Date(ts);
  return Number.isNaN(t.getTime()) ? ts : TIME.format(t);
}

/** "Today", "Yesterday", "Oct 16", or "Oct 16, 2025" outside this year, from a `Day`'s date. */
export function dayLabel(date: string, now = new Date()): string {
  const at = (d: string) => new Date(`${d}T12:00:00`);
  const t = at(date);
  if (Number.isNaN(t.getTime())) return date;
  const back = Math.round((at(localDate(now)).getTime() - t.getTime()) / 86_400_000);
  if (back === 0) return "Today";
  if (back === 1) return "Yesterday";
  return t.toLocaleDateString("en-US", { month: "short", day: "numeric", ...(t.getFullYear() === now.getFullYear() ? {} : { year: "numeric" }) });
}

/** "Today, 4:30 PM", "Oct 16, 4:30 PM", from a journal timestamp or a time of our own. */
export function when(ts: string | Date, now = new Date()): string {
  const t = new Date(ts);
  return Number.isNaN(t.getTime()) ? String(ts) : `${dayLabel(localDate(t), now)}, ${TIME.format(t)}`;
}

/** "Oct 16, 4:30 PM to 6:05 PM": a stretch of time, the second day named only when it is another. */
export function span(start: string, end: string, now = new Date()): string {
  const same = localDate(new Date(start)) === localDate(new Date(end));
  return `${when(start, now)} to ${same ? clock(end) : when(end, now)}`;
}

/** The latest session. */
export async function loadSession(): Promise<Session | null> {
  return await call("session_summary");
}

/** What a session's earnings count, in the Tip of the figure that shows them (Session, Now). */
export const EARNED =
  "Credits paid for what you did: trade sales, data, vouchers handed in, mission rewards, rescue, community goals, Odyssey goods and Powerplay salary. Selling ships, modules or drones isn't counted.";

/** How the earnings kinds read. */
export const EARNING_NAMES: Record<string, string> = {
  trade: "Trade",
  exploration: "Exploration data",
  organic: "Organic data",
  bounty: "Bounty vouchers",
  combat_bond: "Combat bonds",
  voucher: "Other vouchers",
  mission: "Missions",
  search_and_rescue: "Search and rescue",
  community_goal: "Community goals",
  micro_resources: "Odyssey goods",
  powerplay: "Powerplay salary",
};

/** "1 h 05 min" */
export function duration(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return h ? `${h} h ${String(m).padStart(2, "0")} min` : `${m} min`;
}

/** One day of the logbook's timeline: its date and its arrivals and dockings, as given. */
export interface Day {
  /** "2026-09-03", on the commander's calendar (`dayLabel` words it). */
  date: string;
  /** FSD jumps that day; carrier jumps and logins (`Location`) are not the commander's jumps. */
  jumps: number;
  dockings: number;
  visits: Visit[];
}

/** The timeline grouped by the commander's day, in the order given (the core sends newest first). */
export function byDay(timeline: Visit[]): Day[] {
  const days: Day[] = [];
  for (const v of timeline) {
    const date = localDate(new Date(v.ts));
    let day = days.at(-1);
    if (day?.date !== date) days.push((day = { date, jumps: 0, dockings: 0, visits: [] }));
    day.visits.push(v);
    if (v.kind === "station") day.dockings++;
    else if (v.via === "FSDJump") day.jumps++;
  }
  return days;
}

/** A mark on the session's band: one kind's payments in one minute, the precision its Tip shows. */
export interface Mark {
  /** The first payment's time. */
  ts: string;
  payments: Payment[];
  amount: number;
}

/**
 * The session's band: a row per kind in `kinds`' order (the totals'), each with its marks in
 * time order. Payments of a kind in the same minute share a mark, since they would draw on the
 * same spot and the later would hide the earlier (selling several goods at once pays together).
 */
export function bandRows(kinds: string[], timeline: Payment[]): { kind: string; marks: Mark[] }[] {
  return kinds.map((kind) => {
    const marks: Mark[] = [];
    for (const p of timeline) {
      if (p.kind !== kind) continue;
      const last = marks.at(-1);
      if (last && last.ts.slice(0, 16) === p.ts.slice(0, 16)) {
        last.payments.push(p);
        last.amount += p.amount;
      } else marks.push({ ts: p.ts, payments: [p], amount: p.amount });
    }
    return { kind, marks };
  });
}
