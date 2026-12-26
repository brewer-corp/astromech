import { afterEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor, within } from "@testing-library/svelte";
import View from "./View.svelte";
import App from "../../App.svelte";
import type { CoreStatus } from "../../lib/core";
import { binds } from "../../lib/store.svelte";
import Toasts from "../../lib/ui/Toasts.svelte";
import { fakePreviews, type Scenario } from "../../preview/fakecore";
import { answer, idle, previewAnswer, startPreview, watch } from "../../test/transport";
import { startScale } from "../../lib/scale.svelte";

function on(scenario: Scenario, hash = "") {
  startPreview(`/?core=${scenario}${hash}`);
}

/** What the fake core holds now. */
const saved = () => previewAnswer<CoreStatus>("status");
/** A row's value, by the row's name. */
const row = (name: string) => within(screen.getByText(name, { selector: "dt, dt *" }).closest("dt")!.nextElementSibling as HTMLElement);
let t_ms = 0;
const press = (key: string) => binds.press({ device: "Keyboard", key, kind: "key", down: true, device_name: "Keyboard", t_ms: (t_ms += 100) });

describe("Settings → switches", () => {
  it("saves Start with Windows and Listen while Elite runs, and says so", async () => {
    on("ready");
    render(Toasts, { status: null });
    render(View);
    const autostart = await screen.findByRole("switch", { name: "Start with Windows" });
    await fireEvent.click(autostart);
    expect(await screen.findByText("astromech no longer starts with Windows.")).toBeTruthy();
    await waitFor(() => expect(autostart.getAttribute("aria-checked")).toBe("false"));
    const listen = screen.getByRole("switch", { name: "Listen while Elite runs" });
    await fireEvent.click(listen);
    await waitFor(() => expect(listen.getAttribute("aria-checked")).toBe("false"));
    expect(await saved()).toMatchObject({ autostart: false, voice_paused: true });
  });

  it("stays as it was, with the reason under its row, when the core refuses", async () => {
    on("ready");
    answer("autostart_off", () => ({ ok: false, error: "the registry refused" }));
    render(View);
    const autostart = await screen.findByRole("switch", { name: "Start with Windows" });
    await fireEvent.click(autostart);
    expect((await screen.findByRole("alert")).textContent).toBe("the registry refused");
    expect(autostart.getAttribute("aria-checked")).toBe("true");
  });
});

describe("Settings → Elite", () => {
  it("says when Elite isn't found, and takes both folders", async () => {
    on("empty");
    render(View);
    const bindings = await screen.findByLabelText("Bindings folder");
    await waitFor(() => expect(screen.getAllByText("Not found")).toHaveLength(3));
    expect(screen.getByText("No preset found to check")).toBeTruthy();
    await fireEvent.input(bindings, { target: { value: "D:\\Elite\\Bindings" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save bindings folder" }));
    await waitFor(() => expect(screen.getAllByText("Found")).toHaveLength(2));
    await fireEvent.input(screen.getByLabelText("Journal folder"), { target: { value: "D:\\Elite\\Journals" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save journal folder" }));
    await waitFor(() => expect(screen.queryByRole("button", { name: "Save journal folder" })).toBeNull());
    expect((await previewAnswer("find_elite")).found).toMatchObject({ bindings_dir: "D:\\Elite\\Bindings", journal_dir: "D:\\Elite\\Journals" });
  });

  it("keeps the saved folder in its box until the core has looked there, and names the usual one for an emptied box", async () => {
    on("ready");
    render(View);
    const box = (await screen.findByLabelText("Bindings folder")) as HTMLInputElement;
    await waitFor(() => expect(box.value).not.toBe(""));
    const usual = box.value;
    let release = () => {};
    const looking = new Promise<void>((r) => (release = r));
    const looked = vi.fn(async () => {
      await looking;
      return previewAnswer("find_elite");
    });
    answer("find_elite", looked);
    await fireEvent.input(box, { target: { value: "D:\\Elite\\Bindings" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save bindings folder" }));
    await waitFor(() => expect(looked).toHaveBeenCalled());
    expect(box.value).toBe("D:\\Elite\\Bindings");
    release();
    await waitFor(() => expect(screen.queryByRole("button", { name: "Save bindings folder" })).toBeNull());
    expect(box.value).toBe("D:\\Elite\\Bindings");
    await fireEvent.input(box, { target: { value: "" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save bindings folder" }));
    await waitFor(() => expect(box.value).toBe(usual));
  });

  it("fixes a voice action with no keyboard key", async () => {
    on("ready");
    render(View);
    await fireEvent.click(await screen.findByRole("button", { name: "Show" }));
    // The sample preset has two: Night vision and the SRV's Drive assist.
    for (const [action, key] of [
      ["Night vision", "Key_N"],
      ["Drive assist", "Key_J"],
    ]) {
      await fireEvent.click(await screen.findByRole("button", { name: `Bind a key to ${action}` }));
      const dialog = within(screen.getByRole("dialog", { name: `Bind ${action}` }));
      press(key!);
      await fireEvent.click(await dialog.findByRole("button", { name: "Save" }));
      await fireEvent.click(await dialog.findByRole("button", { name: "Close" }));
    }
    await waitFor(() => expect(screen.queryByRole("button", { name: /^Bind a key/ })).toBeNull());
  });
});

describe("Settings → Controllers", () => {
  it("says when none are connected, and shows a press while testing", async () => {
    on("empty");
    render(View);
    expect(await screen.findByText("No sticks, throttles or pads found")).toBeTruthy();
    press("Key_F12");
    await fireEvent.click(screen.getByRole("button", { name: "Test" }));
    expect(row("Test a button").getByText(/^Press a button/), "a press from before the test isn't shown").toBeTruthy();
    press("Key_F13");
    expect(await row("Test a button").findByText("F13")).toBeTruthy();
  });

  it("lists connected sticks with their stock map", async () => {
    on("new");
    render(View);
    expect(await screen.findByText("VKBsim Gladiator EVO R")).toBeTruthy();
    expect(screen.getAllByText(/stock map/)).toHaveLength(2);
  });
});

describe("Settings → push-to-talk and kill switch", () => {
  it("binds push-to-talk by pressing it, and won't take the same button as the kill switch", async () => {
    on("empty");
    render(View);
    await fireEvent.click(await screen.findByRole("button", { name: "Set push-to-talk" }));
    const slot = await row("Push-to-talk").findByRole("button", { name: /^Press a button/ });
    await waitFor(() => expect(document.activeElement).toBe(slot));
    expect(row("Push-to-talk").queryByRole("button", { name: "Save" }), "nothing pressed yet").toBeNull();
    press("Key_F13");
    await fireEvent.click(await row("Push-to-talk").findByRole("button", { name: "Save" }));
    const change = await screen.findByRole("button", { name: "Change push-to-talk" });
    expect(row("Push-to-talk").getByText("F13")).toBeTruthy();
    expect((await saved()).ptt).toBe("Keyboard Key_F13");
    await waitFor(() => expect(document.activeElement, "the keyboard goes back to the row").toBe(change));

    await fireEvent.click(screen.getByRole("button", { name: "Set kill switch" }));
    press("Key_F13");
    expect(await screen.findByText(/already the push-to-talk button/)).toBeTruthy();
    expect((screen.getByRole("button", { name: "Save" }) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(screen.getByRole("button", { name: "Press again" }));
    press("Key_F14");
    await fireEvent.click(await screen.findByRole("button", { name: "Save" }));
    await screen.findByRole("button", { name: "Change kill switch" });
    expect((await saved()).kill_switch).toBe("Keyboard Key_F14");
  });

  it("says what Elite already uses the button for, and Escape leaves it as it was", async () => {
    on("ready");
    render(View);
    await fireEvent.click(await screen.findByRole("button", { name: "Change kill switch" }));
    const before = (await saved()).kill_switch;
    press("Key_L");
    expect(await screen.findByText(/^Elite also uses it for .*The game would act on it too\.$/)).toBeTruthy();
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await screen.findByRole("button", { name: "Change kill switch" });
    expect((await saved()).kill_switch).toBe(before);
    expect(binds.capturing).toBe(false);
  });
});

describe("Settings → Microphone", () => {
  it("says when there is none, and calibration says so too", async () => {
    on("empty");
    render(View);
    expect(await screen.findByText("No microphone found")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Calibrate" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Record silence" }));
    expect(await screen.findByText(/no recording device found/)).toBeTruthy();
  });

  it("picks one by name and checks its level", async () => {
    on("new");
    render(View);
    await screen.findByRole("option", { name: "Headset Microphone (Example VR Headset)" });
    const list = screen.getByLabelText("Microphone") as HTMLSelectElement;
    await fireEvent.change(list, { target: { value: "Headset Microphone (Example VR Headset)" } });
    await waitFor(async () => expect((await saved()).mic).toBe("Headset Microphone (Example VR Headset)"));
    await fireEvent.click(screen.getByRole("button", { name: "Check level" }));
    expect(await screen.findByText(/Good level/)).toBeTruthy();
    expect(list.value).toBe("Headset Microphone (Example VR Headset)");
  });

  it("keeps showing a chosen one that isn't connected, and goes back to it when a pick is refused", async () => {
    on("new");
    await previewAnswer("set_mic", { mic: "Studio Mic" });
    answer("set_mic", () => ({ ok: false, error: "couldn't write astromech.toml" }));
    render(View);
    await screen.findByText(/^It isn't connected/);
    const list = screen.getByLabelText("Microphone") as HTMLSelectElement;
    expect(list.value).toBe("Studio Mic");
    await fireEvent.change(list, { target: { value: "" } });
    expect((await screen.findByRole("alert")).textContent).toBe("couldn't write astromech.toml");
    expect(list.value).toBe("Studio Mic");
  });

  it("shows the chosen mic and its stored gate", async () => {
    on("ready");
    render(View);
    expect(await screen.findByText("Microphone (Example USB Mic)", { selector: "option:checked" })).toBeTruthy();
    expect(screen.getByText("Ignores clips quieter than -51 dBFS")).toBeTruthy();
  });

  it("calibrates from Settings and shows the new gate", async () => {
    on("new");
    render(View);
    await fireEvent.click(await screen.findByRole("button", { name: "Calibrate" }));
    expect(screen.getByRole("dialog", { name: "Calibrate the microphone" })).toBeTruthy();
    await fireEvent.click(await screen.findByRole("button", { name: "Record silence" }));
    for (let i = 0; i < 3; i++) {
      await screen.findByText(/as you would in the cockpit/);
      await fireEvent.click(screen.getByRole("button", { name: "Record" }));
    }
    await screen.findByText("Ignore clips quieter than");
    await fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(await screen.findByText("Ignores clips quieter than -51 dBFS")).toBeTruthy();
  });
});

describe("Settings → Voice responses", () => {
  it("lists British voices first and saves the speaker, filter and speed", async () => {
    on("ready");
    render(Toasts, { status: null });
    render(View);
    const speaker = (await screen.findByLabelText("Speaker")) as HTMLSelectElement;
    expect(speaker.value).toBe("bf_emma");
    const groups = [...speaker.querySelectorAll("optgroup")].map((g) => g.label);
    expect(groups).toEqual(["British", "American"]);
    await fireEvent.change(speaker, { target: { value: "bm_george" } });
    expect(await screen.findByText("Saved. The next reply uses it.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Natural" }));
    await fireEvent.change(screen.getByLabelText("Speed"), { target: { value: "0.9" } });
    const voice = await previewAnswer("voice_settings");
    expect([voice.speaker, voice.colour, voice.speed]).toEqual(["bm_george", "natural", 0.9]);
    expect(screen.getByRole("button", { name: "Natural" }).getAttribute("aria-pressed")).toBe("true");
  });

  it("previews the chosen voice", async () => {
    on("ready");
    render(View);
    await fireEvent.change(await screen.findByLabelText("Speaker"), { target: { value: "bf_lily" } });
    await fireEvent.click(screen.getByRole("button", { name: "Preview" }));
    expect(await screen.findByText("“Landing gear deployed.”")).toBeTruthy();
    expect(fakePreviews()).toEqual(["bf_lily"]);
  });

  it.each([
    [0.94, "0.9"],
    [2.0, "1.3"],
    [0.5, "0.7"],
  ])("shows a hand-edited speed %s as the nearest step %s", async (speed, shown) => {
    on("ready");
    await previewAnswer("set_voice", { speed });
    render(View);
    const select = (await screen.findByLabelText("Speed")) as HTMLSelectElement;
    expect(select.value).toBe(shown);
  });

  it("refuses a preview before the speech models are downloaded", async () => {
    on("new");
    render(View);
    await fireEvent.click(await screen.findByRole("button", { name: "Preview" }));
    expect(await screen.findByText(/download the speech models first/)).toBeTruthy();
  });
});

describe("Settings → General → Window, Text size", () => {
  const root = document.documentElement;
  afterEach(() => vi.restoreAllMocks());

  it("sets the root size at once and saves the step", async () => {
    on("ready", "#/settings");
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "120%" }));
    expect(root.style.fontSize).toBe("120%");
    expect((await previewAnswer("window_settings")).text_size).toBe(120);
    expect(screen.getByRole("button", { name: "120%" }).getAttribute("aria-pressed")).toBe("true");
  });

  // The values themselves are scale.test.ts's; this is what reaches the core for each.
  it.each([
    ["none", 100],
    ["180", 100],
    ["115", 110],
    ["larger", 110],
  ])("moves a saved %s to %i on a 4K display, saves it once, and a resize changes nothing", async (was, step) => {
    // The display, a boundary: its height no longer picks a step.
    vi.spyOn(window.screen, "height", "get").mockReturnValue(2160);
    startPreview(`/?core=ready&textsize=${was}#/settings`);
    const saved = watch("set_window");
    render(App);
    await waitFor(() => expect(saved).toHaveBeenCalledWith({ text_size: step }));
    expect(root.style.fontSize).toBe(`${step}%`);
    window.dispatchEvent(new Event("resize"));
    await idle();
    expect(root.style.fontSize).toBe(`${step}%`);
    expect(saved).toHaveBeenCalledTimes(1);
  });

  it("saves nothing when the saved step is one of today's", async () => {
    startPreview("/?core=ready&textsize=130");
    const saved = watch("set_window");
    expect(await startScale()).toBe(true);
    expect(root.style.fontSize).toBe("130%");
    expect(saved).not.toHaveBeenCalled();
  });

  it("asks again when the core wasn't up yet", async () => {
    startPreview("/?core=ready&textsize=130");
    answer("window_settings", () => ({ ok: false, error: "the core isn't running" }));
    expect(await startScale()).toBe(false);
    expect(root.style.fontSize).toBe("100%");
    answer("window_settings", () => previewAnswer("window_settings"));
    expect(await startScale()).toBe(true);
    expect(root.style.fontSize).toBe("130%");
  });

  it("tries the first-run save again when the config couldn't be written", async () => {
    startPreview("/?core=ready&textsize=none");
    answer("set_window", () => ({ ok: false, error: "couldn't write astromech.toml" }));
    expect(await startScale()).toBe(false);
    expect((await previewAnswer("window_settings")).text_size).toBe(null);
    answer("set_window", (a) => previewAnswer("set_window", a));
    expect(await startScale()).toBe(true);
    expect((await previewAnswer("window_settings")).text_size).toBe(100);
  });
});

describe("a fresh install", () => {
  it("opens on Now, and the status bar's cue names the first thing missing and opens Settings", async () => {
    on("new");
    expect((await saved()).onboarded).toBe(false);
    render(App);
    expect(await screen.findByRole("heading", { name: "Elite isn't running" })).toBeTruthy();
    const cue = await screen.findByRole("button", { name: /^Setup:/ });
    expect((await saved()).setup_needed).toEqual(["push-to-talk not set", "speech models not downloaded"]);
    expect(cue.textContent).toContain("push-to-talk not set");
    await fireEvent.click(cue);
    expect(await screen.findByRole("button", { name: "Set push-to-talk" })).toBeTruthy();
    expect(location.hash).toBe("#/settings");
    expect(screen.queryByRole("button", { name: /^Setup:/ }), "Settings has the rows themselves").toBeNull();
    await screen.findByText("Not calibrated (recommended)");
    const marked = [...document.querySelectorAll(".rows > dd.warn")].map((dd) => dd.previousElementSibling?.textContent);
    expect(marked, "a row is marked for each thing the cue counted").toEqual(["Push-to-talk", "Speech models"]);
  });

  it.each(["#/setup", "#/setup/mic"])("opens Settings at the old address %s", async (hash) => {
    on("new", hash);
    render(App);
    expect(await screen.findByRole("button", { name: "Set push-to-talk" })).toBeTruthy();
    expect(location.hash).toBe("#/settings");
  });
});

describe("Settings, no good status read yet (astromech-9kp2)", () => {
  it("is still reading before the first read answers, not without a push-to-talk", async () => {
    startPreview("/?core=ready&slow=never:status");
    render(View);
    expect(await screen.findByText("Reading your settings…")).toBeTruthy();
    expect(screen.queryByText("Not set")).toBeNull();
  });

  it("says the core didn't answer when every read so far failed, then shows the settings", async () => {
    startPreview("/?core=ready&fail=status");
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] }); // the status poll; the test moves its clock
    render(View);
    expect(await screen.findByText(/^astromech didn't answer/)).toBeTruthy();
    history.replaceState(null, "", "/?core=ready");
    await vi.advanceTimersByTimeAsync(1000);
    expect(await screen.findByRole("button", { name: "Change push-to-talk" })).toBeTruthy();
  });
});

// The poll reads the core's status every second; a failed read is null (lib/core.ts coreStatus).
describe("Settings, a status read failing after a good one (astromech-cvxf)", () => {
  it("keeps the settings shown, says the refresh failed, and clears the line on the next good read", async () => {
    on("ready");
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] }); // the status poll; the test moves its clock
    render(View);
    await screen.findByText("Start with Windows");
    history.replaceState(null, "", "/?core=ready&fail=status");
    await vi.advanceTimersByTimeAsync(1000);
    expect(await screen.findByText("Could not refresh: the core did not answer.")).toBeTruthy();
    expect(screen.getByText("Start with Windows")).toBeTruthy();
    expect(screen.queryByText(/isn't running/)).toBeNull();
    history.replaceState(null, "", "/?core=ready");
    await vi.advanceTimersByTimeAsync(1000);
    await waitFor(() => expect(screen.queryByText(/Could not refresh/)).toBeNull());
  });
});
