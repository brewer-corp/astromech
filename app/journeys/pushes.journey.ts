/**
 * What the core pushes to the page over its event streams (crates/astromech-core/src/http, read
 * by app/src/lib/http.ts), which no poll of the page's would bring: a page the tray asks for, and
 * the presses of every key and stick, which the core reads only while a page shows them. The
 * server's own cases (the guard, the topics, the framing) are http/tests.rs.
 */
import assert from "node:assert/strict";
import { journey } from "./harness.ts";

/**
 * The tray's page request and the press listener (worlds/journeys/clock, before any of its steps). With the window on Settings
 * the core isn't listening for presses. The tray asks for the Key tester (`open_window`, as a
 * second start's `--route` does) and the open page goes there; the Key tester shows presses, so
 * the core starts listening (the world's `input_feed` observation; it has no devices to read).
 * Asked back to Settings, the page leaves the Key tester and the core stops listening.
 */
journey("the tray's page request moves the window, and the core listens for presses only on a page that shows them", { world: "journeys/clock" }, async ({ page, core, open, subscribed }) => {
  const following = subscribed("route");
  await open("settings");
  await following;
  const listening = async () => (await core.observed()).observed.filter((o) => o.kind === "input_feed").map((o) => o.on);
  assert.deepEqual(await listening(), [], "the core listened for presses with no page showing them");

  await core.openWindow("keytester");
  await page.getByText(/^Press anything\./).waitFor();
  await core.wait({ kind: "input_feed", on: true });

  await core.openWindow("settings");
  await core.wait({ kind: "input_feed", on: false });
  assert.deepEqual(await listening(), [true, false]);
});
