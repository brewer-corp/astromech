/**
 * The quests journey (worlds/journeys/quests): two ships docked in Shinrarta Dezhra with an active
 * loadout each. Which line a state of the core's answer makes is lib/quests.test.ts's, and when the
 * shopping list is sent lib/activeQuests.browser.test.ts's; here the journal moves the quest on.
 */
import assert from "node:assert/strict";
import { journey } from "./harness.ts";

const rolls = [1, 2, 3, 4, 5];
const drive = { slot: "FrameShiftDrive", blueprint: "FSD_LongRange", grade: 5, experimental: null };
const KRAIT = {
  id: "deep-space",
  name: "Deep space",
  rolls,
  targets: [drive, { slot: "MainEngines", blueprint: "Engine_Dirty", grade: 5, experimental: null }],
  swaps: [
    {
      slot: "FrameShiftDrive",
      item: "int_hyperdrive_size5_class5",
      stored: { item: "int_hyperdrive_size5_class5", key: "slot:1|int_hyperdrive_size5_class5|FSD_LongRange|3", storage_slot: 1, system: "Shinrarta Dezhra", blueprint: "FSD_LongRange", grade: 3 },
    },
    { slot: "TinyHardpoint1", item: null },
  ],
};
const ANACONDA = { id: "hauler", name: "Bulk hauler", rolls, targets: [drive], swaps: [] };

/**
 * On Now the Krait's quest counts what it waits for. Material collected in game shortens the count, and a
 * module fitted from storage and a slot emptied retire their lines, with the page left open. Its engineer
 * trip is followed into the route drawer, with what to craft at the stop. A jump into a system in Famine is
 * called out for a material the core has on its shopping list only because the window sent it.
 */
journey("an active loadout is a quest that shrinks as the journal says it is done", { world: "journeys/quests" }, async ({ page, core, open, runFor }) => {
  for (const [ship, b] of [[7, KRAIT], [3, ANACONDA]] as const)
    await core.callWindow("set_window_state", { key: `astromech.engineering.plan.${ship}`, value: JSON.stringify({ activeId: b.id, builds: [b] }) });
  await core.step("running");
  await open("now");
  const quest = page.getByRole("article", { name: "Long Way Round" });
  await page.getByRole("article", { name: "Heavy Lifter" }).getByText(/^Collect \d+ materials$/).waitFor();
  const collect = quest.getByText(/^Collect \d+ materials$/);
  await collect.waitFor();
  const before = Number(/\d+/.exec((await collect.textContent())!)![0]);
  await quest.getByText("Fit 5A Frame Shift Drive from storage").waitFor();
  await quest.getByText("Empty Utility 1").waitFor();

  await core.step("collected");
  await runFor(1000);
  await quest.getByText(`Collect ${before - 1} materials`).waitFor();

  await core.step("fitted");
  await runFor(1000);
  await quest.getByText("Fit 5A Frame Shift Drive from storage").waitFor({ state: "detached" });
  await quest.getByText("Empty Utility 1").waitFor({ state: "detached" });
  const count = quest.getByText(/^\d+ to do$/);
  assert.equal(await count.textContent(), `${await quest.getByRole("listitem").count()} to do`, "the head counts the lines");
  const made = await count.evaluate((el) => document.getElementById(el.getAttribute("aria-describedby")!)!.textContent);
  assert.equal(made, "2 of 4 changes to this loadout are made", "both swaps count as made");

  await quest.getByRole("button", { name: "Follow trip" }).click();
  await page.getByRole("list", { name: "To craft at Professor Palin" }).getByText("Dirty G3 → G5").waitFor();

  const since = (await core.observed()).next;
  await core.step("jumped");
  await core.wait({ kind: "said", text: "Famine here. Datamined Wake Exceptions." }, since);
});
