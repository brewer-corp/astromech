/**
 * Shared keybinds state for all screens: the preset list, the preset being shown (the active
 * ship preset unless the user picked another), its rows, and the last control pressed.
 */
import { api, onPress, type Press, type Row, type State, type View } from "./binds";
import { getWindowState, setWindowState } from "./windowState.svelte";

const PRESET_KEY = "astromech.preset";

class Binds {
  state = $state<State | null>(null);
  view = $state<View | null>(null);
  error = $state<string | null>(null);
  last = $state<Press | null>(null);
  /** Bumped on every press, so screens can react even to the same control twice. */
  presses = $state(0);
  /** A dialog (press-to-bind) owns presses while open. */
  capturing = $state(false);
  log = $state<Press[]>([]);
  private started = false;
  private listeners = 0;
  private unlisten: (() => void) | null = null;

  get rows(): Row[] {
    return this.view?.groups.flatMap((g) => g.rows) ?? [];
  }

  get shownPath(): string | null {
    if (!this.state) return null;
    const picked = getWindowState(PRESET_KEY);
    if (picked && this.state.presets.some((p) => p.path === picked)) return picked;
    const ship = this.state.active[1];
    const p = this.state.presets.find((x) => x.name === ship && x.source === "yours") ?? this.state.presets.find((x) => x.name === ship);
    return p?.path ?? this.state.presets[0]?.path ?? null;
  }

  async load() {
    try {
      this.state = await api.state();
      const p = this.shownPath;
      this.view = p ? await api.view(p) : null;
      this.error = null;
      // If saved window state arrived while `api.view` was in flight, switch to the saved preset.
      if (this.shownPath !== p) {
        const next = this.shownPath;
        this.view = next ? await api.view(next) : null;
      }
    } catch (e) {
      this.error = String(e);
    }
  }

  /** If saved window state arrived after `load` picked the default preset, reload to show it. */
  syncShown() {
    if (!this.state || !this.view) return;
    const want = this.shownPath;
    if (want && this.view.path !== want) void this.load();
  }

  async show(path: string) {
    setWindowState(PRESET_KEY, path);
    await this.load();
  }

  /** Load the keybinds, once. */
  start() {
    if (this.started) return;
    this.started = true;
    void this.load();
  }

  /**
   * Take presses until the returned function runs. A page that shows presses calls this from an
   * effect, so the core listens for every key and stick only while such a page is open.
   */
  listen(): () => void {
    if (this.listeners++ === 0) this.unlisten = onPress((p) => this.press(p));
    let done = false;
    return () => {
      if (done) return;
      done = true;
      if (--this.listeners > 0) return;
      this.unlisten?.();
      this.unlisten = null;
    };
  }

  press(p: Press) {
    if (p.down === false) return;
    this.last = p;
    this.presses++;
    this.log = [p, ...this.log].slice(0, 40);
  }

  /** Rows bound to this control (any slot, as the main key or a modifier). */
  rowsFor(device: string, key: string): Row[] {
    return this.rows.filter((r) => r.slots.some((s) => s.device === device && s.key === key));
  }
}

export const binds = new Binds();
