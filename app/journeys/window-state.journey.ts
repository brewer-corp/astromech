/**
 * Window state across a core restart (astromech-l7pn): a ship's named loadouts, Odyssey suit picks,
 * the picked controller preset and the controller activity filter made in the window are saved
 * by the core (`<data_dir>/ui-state.json`) and still there after the core quits and starts
 * again on a brand-new ephemeral HTTP port (a new browser origin with empty localStorage).
 */
import assert from "node:assert/strict";
import type { Page } from "playwright";
import { isCall, journey } from "./harness.ts";

/** Wait for the page's `set_window_state` call for `key` to succeed at the core. */
function saved(page: Page, key: string) {
  return page.waitForResponse((r) => {
    if (!isCall(r.request(), "set_window_state") || r.status() !== 200) return false;
    const body = r.request().postDataJSON() as { args?: { key?: string } } | null;
    return body?.args?.key === key;
  });
}

journey(
  "named loadouts, Odyssey picks and the picked controller preset survive a core restart on a new HTTP port",
  { world: "journeys/window-state", persist: true },
  async (first) => {
    const port1 = first.httpPort;
    const loadouts = "astromech.engineering.plan.7";
    // The one plan a version before named loadouts kept for the ship: the active loadout now.
    const thrusters = { slot: "MainEngines", blueprint: "Engine_Dirty", grade: 4, experimental: "special_engine_overloaded" };
    await first.core.callWindow("set_window_state", { key: loadouts, value: JSON.stringify({ ship_id: 7, targets: [thrusters], rolls: [1, 2, 3, 4, 5] }) });
    await first.open("engineering/7");

    // 1. Copy the Krait's old plan, swap a module in the copy, change its rolls and name it.
    const { page } = first;
    await page.getByRole("button", { name: "Upgrade Plan, active" }).click();
    await page.getByRole("img", { name: "Grade 3 of 5, grade 4 planned" }).waitFor();
    /** Do it, and wait until the core has saved the ship's loadouts. */
    const edit = (what: () => Promise<unknown>) => Promise.all([saved(page, loadouts), what()]);
    const option = async (name: string) => {
      await page.getByRole("button", { name: "Loadout options" }).click();
      await page.getByRole("menuitem", { name }).click();
    };
    await edit(() => option("Duplicate"));
    await option("Rename");
    await page.getByRole("textbox", { name: "Loadout name" }).fill("Smuggler");
    await edit(() => page.getByRole("button", { name: "Save" }).click());
    await page.getByRole("button", { name: /^Power plant: / }).click();
    await page.getByRole("button", { name: "Swap module" }).click();
    await edit(() => page.getByRole("button", { name: "6A Power Plant", exact: true }).click());
    await page.getByRole("button", { name: "Rolls" }).click();
    await edit(async () => {
      await page.getByLabel("G5").fill("8");
      await page.getByLabel("G5").blur();
    });

    // 2. Add an Odyssey suit upgrade pick on the Suits page.
    await first.page.getByRole("button", { name: "Suits & Weapons", exact: true }).click();
    await first.page.getByRole("button", { name: /^Suit: Maverick Suit/ }).click();
    const savePicks = saved(first.page, "astromech.odyssey.picks");
    await first.page.getByRole("complementary", { name: "Details" }).getByRole("button", { name: "Add to plan" }).click();
    await savePicks;
    await first.page.getByRole("button", { name: "Suit: Maverick Suit" }).filter({ hasText: "Grade 2" }).waitFor();

    // 3. Pick a non-default controller preset and an activity filter on Controls.
    await first.page.getByRole("button", { name: "Controls", exact: true }).click();
    const presetSelect = first.page.getByRole("combobox", { name: "Preset" });
    await presetSelect.waitFor();
    const altOption = presetSelect.locator("option", { hasText: /^Alt ·/ });
    await altOption.waitFor({ state: "attached" });
    const altPath = await altOption.getAttribute("value");
    assert.ok(altPath && altPath.endsWith("Alt.4.2.binds"), `expected Alt preset option, got ${altPath}`);
    const savePreset = saved(first.page, "astromech.preset");
    await presetSelect.selectOption(altPath);
    await savePreset;

    const saveActivity = saved(first.page, "astromech.activity");
    await first.page.getByRole("button", { name: "Mining", exact: true }).click();
    await saveActivity;
    await first.page.getByRole("heading", { name: "Mining on this stick" }).waitFor();

    // Quit the core and start a brand-new core on a new HTTP port with a fresh browser context.
    const second = await first.restart();
    assert.notEqual(second.httpPort, port1, "the restarted core must serve on a new HTTP port");

    // 1. Both loadouts survived: the old plan still the active one, the copy with its swap and rolls.
    await second.open("engineering/7");
    await second.page.getByRole("button", { name: "Upgrade Plan, active" }).waitFor();
    await second.page.getByRole("button", { name: "Smuggler", exact: true }).click();
    await second.page.getByRole("button", { name: "Set as active", pressed: false }).waitFor();
    await second.page.getByRole("img", { name: "Grade 3 of 5, grade 4 planned" }).waitFor();
    await second.page.getByRole("button", { name: "Power plant: 6A Power Plant" }).waitFor();
    await second.page.getByRole("button", { name: "Rolls" }).click();
    assert.equal(await second.page.getByLabel("G5").inputValue(), "8");

    // 2. Odyssey suit pick survived.
    await second.page.getByRole("button", { name: "Suits & Weapons", exact: true }).click();
    await second.page.getByRole("button", { name: "Suit: Maverick Suit" }).filter({ hasText: "Grade 2" }).waitFor();

    // 3. Picked controller preset and activity filter survived.
    await second.page.getByRole("button", { name: "Controls", exact: true }).click();
    await second.page.getByRole("heading", { name: "Mining on this stick" }).waitFor();
    const restoredPreset = second.page.getByRole("combobox", { name: "Preset" });
    await restoredPreset.locator("option:checked", { hasText: /^Alt ·/ }).waitFor({ state: "attached" });
    assert.equal(await restoredPreset.inputValue(), altPath);
  },
);
