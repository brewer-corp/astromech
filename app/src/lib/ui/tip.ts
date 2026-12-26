// DESIGN.md's Tip: the window's one tooltip, in place of the native title (which takes about a
// second to appear and is small). Attach it to what it explains: `<IconButton … />` has it
// built in; anything else takes `{@attach tip("Full tank and full cargo")}`, on an element or on
// a component that spreads its props onto one (Button does). It shows once the pointer has rested
// on its target, or keyboard focus stayed there, for DELAY_MS, so sweeping across the page flashes
// nothing. It goes when the pointer leaves, on a press, on scroll and on Escape; each target waits
// afresh. A content change while it is up is shown at once. Screen readers get the same text
// through aria-describedby, except when it only repeats the target's aria-label.
//
// Plain is one line; rich is a title, a fact line and a note. A target that can't take focus is
// given a tab stop so the keyboard reaches it; `stop: false` leaves one out, for a mark repeated
// down a column whose text is already its accessible name (a station type icon).
import type { Attachment } from "svelte/attachments";

export type TipContent = string | { title: string; fact?: string; note?: string };
/** What `tip` takes: the content, or nothing for no tip (a condition that is off). */
export type TipArg = string | { title: string; fact?: string; note?: string; stop?: false } | null | undefined;

const GAP = 0.5; // rem, between the target and the pointer's tip
const EDGE = 0.5; // rem, the closest the tip comes to the window's edge
/** How long the pointer or focus stays on a target before its tip shows. */
export const DELAY_MS = 550;

let box: HTMLDivElement | null = null;
let texts: HTMLDivElement | null = null;
let shown: Element | null = null;
/** The target whose tip is on its way, and its timer. */
let waiting: { target: Element; timer: ReturnType<typeof setTimeout> } | null = null;
/** A target the pointer or focus is still on whose tip a press or a change of words took down: its
 * next words are the answer ("Copied"), so they show without the wait. */
let kept: Element | null = null;
let serial = 0;

function host(): HTMLDivElement {
  if (box?.isConnected) return box;
  box = document.createElement("div");
  box.className = "tip";
  box.setAttribute("role", "tooltip");
  box.setAttribute("aria-hidden", "true"); // the target's aria-describedby carries the words
  box.hidden = true;
  document.body.append(box);
  return box;
}

/** The hidden home of every target's description, so aria-describedby always has its words. */
function descriptions(): HTMLDivElement {
  if (texts?.isConnected) return texts;
  texts = document.createElement("div");
  texts.hidden = true;
  document.body.append(texts);
  return texts;
}

function fill(el: HTMLElement, content: TipContent) {
  el.replaceChildren();
  if (typeof content === "string") {
    el.classList.remove("rich");
    el.textContent = content;
    return;
  }
  el.classList.add("rich");
  const line = (cls: string, text: string | undefined) => {
    if (!text) return;
    const p = document.createElement("span");
    p.className = cls;
    p.textContent = text;
    el.append(p);
  };
  line("tip-title", content.title);
  line("tip-fact", content.fact);
  line("tip-note", content.note);
}

/** The description's text: the lines in reading order. */
const said = (c: TipContent) => (typeof c === "string" ? c : [c.title, c.fact, c.note].filter(Boolean).join(". "));

/** Above the target with the pointer at its middle; below when the top edge is too close; kept
 * inside the window. The gaps are in rem, so they grow with Text size like the tip itself. */
function place(el: HTMLElement, target: Element) {
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  el.style.left = "0px";
  el.style.top = "0px";
  const t = target.getBoundingClientRect();
  const { width: w, height: h } = el.getBoundingClientRect();
  const gap = GAP * rem;
  const edge = EDGE * rem;
  const vw = window.innerWidth;
  const below = t.top - gap - h < edge;
  const left = Math.max(edge, Math.min(t.left + t.width / 2 - w / 2, vw - edge - w));
  const top = below ? t.bottom + gap : t.top - gap - h;
  const x = Math.max(gap, Math.min(t.left + t.width / 2 - left, w - gap));
  el.classList.toggle("below", below);
  el.style.left = `${left}px`;
  el.style.top = `${top}px`;
  el.style.setProperty("--tip-x", `${x}px`);
}

function show(target: Element, content: TipContent) {
  const el = host();
  fill(el, content);
  el.hidden = false;
  place(el, target);
  if (shown) return void (shown = target);
  shown = target;
  window.addEventListener("scroll", hide, { capture: true, passive: true });
  document.addEventListener("keydown", escape, true);
}

/** Show it once the pointer or focus has stayed. */
function wait(target: Element, content: TipContent) {
  hide();
  waiting = {
    target,
    timer: setTimeout(() => {
      waiting = null;
      show(target, content);
    }, DELAY_MS),
  };
}

function hide() {
  if (waiting) clearTimeout(waiting.timer);
  waiting = null;
  kept = null;
  if (!shown) return;
  shown = null;
  if (box) box.hidden = true;
  window.removeEventListener("scroll", hide, { capture: true });
  document.removeEventListener("keydown", escape, true);
}

/** Take it down, but answer at once if the target's words change (see `kept`). */
function fold() {
  const target = shown ?? kept;
  hide();
  kept = target;
}

function escape(e: KeyboardEvent) {
  if (e.key === "Escape") hide();
}

const FOCUSABLE = "a[href], button, input, select, textarea, summary, [tabindex], [contenteditable]";

/** A tooltip on the element (see the file's header). */
export function tip(arg: TipArg): Attachment<HTMLElement> {
  return (node) => {
    if (arg == null || arg === "") return;
    const content: TipContent = typeof arg === "string" ? arg : { title: arg.title, fact: arg.fact, note: arg.note };
    const stop = typeof arg === "string" || arg.stop !== false;

    const own: string[] = [];
    if (said(content) !== node.getAttribute("aria-label")) {
      const d = document.createElement("span");
      d.id = `tip-${++serial}`;
      d.textContent = said(content);
      descriptions().append(d);
      own.push(d.id);
      node.setAttribute("aria-describedby", [node.getAttribute("aria-describedby"), d.id].filter(Boolean).join(" "));
    }
    const added = stop && !node.matches(FOCUSABLE);
    if (added) node.tabIndex = 0;

    const enter = () => wait(node, content);
    const focus = () => {
      if (node.matches(":focus-visible")) wait(node, content);
    };
    const leave = () => {
      if (shown === node || waiting?.target === node || kept === node) hide();
    };
    const mine = () => shown === node || waiting?.target === node;
    const press = () => {
      if (mine()) fold();
    };
    node.addEventListener("pointerenter", enter);
    node.addEventListener("pointerleave", leave);
    node.addEventListener("pointerdown", press);
    node.addEventListener("focus", focus);
    node.addEventListener("blur", leave);
    // The content changed under the pointer or keyboard focus (a cell whose action changed when
    // clicked, a copy button that now says "Copied").
    if (node.matches(":hover, :focus-visible")) {
      if (kept === node) show(node, content);
      else enter();
    }

    return () => {
      node.removeEventListener("pointerenter", enter);
      node.removeEventListener("pointerleave", leave);
      node.removeEventListener("pointerdown", press);
      node.removeEventListener("focus", focus);
      node.removeEventListener("blur", leave);
      press();
      if (added) node.removeAttribute("tabindex");
      for (const id of own) document.getElementById(id)?.remove();
      const rest = (node.getAttribute("aria-describedby") ?? "").split(" ").filter((id) => id && !own.includes(id));
      if (rest.length) node.setAttribute("aria-describedby", rest.join(" "));
      else node.removeAttribute("aria-describedby");
    };
  };
}

/** The words of `part`, the element's child that shows them, as its tip, only while they are cut there. */
export function cutTip(text: string, part: string): Attachment<HTMLElement> {
  return (node) => {
    const words = node.querySelector(part);
    if (!words) return;
    let off: (() => void) | null = null;
    // A cut line adds a whole line's height; a pixel or two is only the letters' tails.
    const look = () => {
      const cut = words.scrollHeight > words.clientHeight + 4;
      if (cut === !!off) return;
      off?.();
      off = cut ? (tip(text)(node) ?? null) : null;
    };
    const seen = new ResizeObserver(look);
    seen.observe(words);
    return () => {
      seen.disconnect();
      off?.();
    };
  };
}
