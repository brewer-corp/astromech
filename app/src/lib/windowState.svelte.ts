/**
 * Remembered window choices persisted by the core (`<data_dir>/ui-state.json`, commands
 * `window_state` and `set_window_state`): engineering plans, Odyssey picks, the picked controller
 * preset and the Controller page's activity filter.
 *
 * The Electron window loads the page from `http://127.0.0.1:<http_port>`, and the core takes a
 * fresh port on every start, so Chromium's per-origin `localStorage` is empty after a restart.
 * Keeping these entries in the core lets them survive restarts and cleared browser profiles.
 *
 * Reads are synchronous against a reactive `$state` cache hydrated from the core at startup
 * (`main.ts`, and retried from `App.svelte` if the core starts after the window). Writes update
 * the cache at once and queue `set_window_state` in order so rapid edits can't arrive at the
 * core out of order or be overwritten by an in-flight hydration.
 */
import { coreCall } from "./core";

const entries = $state<Record<string, string>>({});
/** Keys written locally since the last reset; an in-flight hydration never overwrites them. */
const dirty: Record<string, true> = {};
let hydrated = false;
/** `hydrated`, for what follows it (`windowStateReady`). */
let ready = $state(false);
let loading: Promise<boolean> | null = null;
/** Bumped by `resetWindowState` so an in-flight hydration or write from an earlier test is ignored. */
let epoch = 0;
/** Pending writes serialized so two quick edits to the same key reach the core in order. */
let pendingWrite: Promise<void> = Promise.resolve();

/** Read a remembered window choice, or null if none is stored. Reactive in Svelte components. */
export function getWindowState(key: string): string | null {
  return Object.hasOwn(entries, key) ? entries[key]! : null;
}

/** Whether the core's saved entries have been read: until then an entry that is missing may only be
 * unread. Reactive. */
export function windowStateReady(): boolean {
  return ready;
}

/** The keys that start with `prefix` and have an entry. Reactive. */
export function windowStateKeys(prefix: string): string[] {
  return Object.keys(entries).filter((k) => k.startsWith(prefix));
}

/** Remember (or with `null`, remove) a window choice, updating the UI at once and persisting to the core. */
export function setWindowState(key: string, value: string | null): void {
  if (value === null) delete entries[key];
  else entries[key] = value;
  dirty[key] = true;
  const mine = epoch;
  pendingWrite = pendingWrite.then(async () => {
    if (mine !== epoch) return;
    await coreCall("set_window_state", { key, value });
  });
}

/** Load the saved entries from the core once. Returns whether the core answered; a failed read
 * leaves hydration unsettled so a later poll can try again. */
export function hydrateWindowState(): Promise<boolean> {
  if (hydrated) return Promise.resolve(true);
  const mine = epoch;
  loading ??= (async () => {
    const r = await coreCall("window_state");
    if (mine !== epoch) return false;
    if (r.ok) {
      for (const [k, v] of Object.entries(r.entries)) {
        if (!dirty[k]) entries[k] = v;
      }
      hydrated = ready = true;
      return true;
    }
    loading = null;
    return false;
  })();
  return loading;
}

/** Wait until every queued write has reached the core (tests). */
export async function flushWindowState(): Promise<void> {
  await pendingWrite;
}

/** Forget every cached entry and hydration flag, for a test starting from a fresh core. */
export function resetWindowState(): void {
  epoch++;
  for (const k of Object.keys(entries)) delete entries[k];
  for (const k of Object.keys(dirty)) delete dirty[k];
  hydrated = ready = false;
  loading = null;
  pendingWrite = Promise.resolve();
}
