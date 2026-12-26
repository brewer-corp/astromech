import { announcer } from "./announce";

/**
 * A page's errors, each beside the row it is about (DESIGN.md States): a toast says that something
 * failed and goes away, this stays until the row's next try. The same error twice is announced
 * twice, as `announcer` explains.
 */
export function rowErrors() {
  const shown = $state<Record<string, string>>({});
  const says: Record<string, (text: string) => Promise<void>> = {};
  const say = (row: string, text: string) => {
    void (says[row] ??= announcer((t) => (shown[row] = t)))(text);
  };
  return {
    /** What is wrong with `row`, or "". */
    of: (row: string) => shown[row] ?? "",
    say,
    clear: (row: string) => say(row, ""),
  };
}
