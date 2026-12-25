/**
 * What the shell does when the page's process dies: reload the page, unless it keeps dying, and
 * then exit, so the core sees the window gone and the next open starts a new shell.
 */
export class Crashes {
  /** @type {number[]} */
  #at = [];
  #limit;
  #withinMs;

  /**
   * The page's process may die `limit` times within `withinMs` and be reloaded each time; the
   * next death in that time ends the shell.
   * @param {number} limit
   * @param {number} withinMs
   */
  constructor(limit = 3, withinMs = 60_000) {
    this.#limit = limit;
    this.#withinMs = withinMs;
  }

  /**
   * The page's process died at `nowMs`.
   * @param {number} nowMs
   * @returns {"reload" | "exit"}
   */
  died(nowMs) {
    this.#at = this.#at.filter((t) => nowMs - t < this.#withinMs);
    this.#at.push(nowMs);
    return this.#at.length > this.#limit ? "exit" : "reload";
  }
}
