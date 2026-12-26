// The route followed, as the frame shows it (DESIGN.md Route drawer, Route chip): one 2 s poll of
// the core's route, read by the chip and the drawer alike, and whether the drawer is open. The
// frame (App.svelte) makes one and hands it down by context; a chip or drawer drawn on its own (a
// test) makes its own. Pages that change the route ping watchRoute, which reads it again at once.
import { getContext, setContext } from "svelte";
import { getRoute, watchRoute, type RouteView } from "../../lib/route";
import { pollFailure } from "../../lib/ui/errors";

export class RouteFollow {
  view = $state<RouteView | null>(null);
  /** The first read failed: nothing to show yet. */
  readErr = $state<string | null>(null);
  /** The last poll failed while a route is shown: the route stays, with a line saying so. */
  stale = $state<string | null>(null);
  /** The drawer is open over the page. */
  open = $state(false);

  /** Read the route again now. */
  read = (): Promise<boolean> => this.run(getRoute, true);

  /** Run a route command and show the view it answers with. A polled read's failure is kept
   * here (readErr, stale); an action's is thrown, for the surface that ran it to show. */
  async run(f: () => Promise<RouteView>, polled = false): Promise<boolean> {
    try {
      this.view = await f();
      this.readErr = null;
      this.stale = null;
      return true;
    } catch (e) {
      if (!polled) throw e;
      if (this.view) this.stale = pollFailure("read the route", e, true);
      else this.readErr = pollFailure("read the route", e, false);
      return false;
    }
  }

  /** Poll every 2 s and on every route change until the returned stop is called. */
  start(): () => void {
    void this.read();
    const t = setInterval(() => void this.read(), 2000);
    const stop = watchRoute(() => void this.read());
    return () => {
      clearInterval(t);
      stop();
    };
  }
}

const KEY = Symbol("route-follow");

/** The frame's side: one poll for the whole window. */
export function provideFollow(): RouteFollow {
  const f = new RouteFollow();
  setContext(KEY, f);
  return f;
}

/** The chip's or the drawer's side: the frame's, or with no frame, one of its own (started by the
 * caller). */
export function useFollow(): { follow: RouteFollow; own: boolean } {
  const f = getContext<RouteFollow | undefined>(KEY);
  return f ? { follow: f, own: false } : { follow: new RouteFollow(), own: true };
}
