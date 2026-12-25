// How a list inside a ListDetail fills the side panel (SearchKit's result rows do): the list
// sets the panel to describe its selected row, and the narrowest its rows keep all their columns,
// and reads the width it is given.
import { getContext, setContext, type Snippet } from "svelte";

export type Detail = {
  /** The selected row's details; null, no panel. */
  panel: Snippet | null;
  /** The selected row's key. */
  selected: unknown;
  /** The narrowest the list keeps all its columns at. */
  min: number | null;
  /** The width the list is given, in px at 100 percent Text size (Split's `room`); 0 until measured. */
  room: number;
};

const KEY = Symbol("list-detail");

/** ListDetail's side of it. */
export function provideDetail(): Detail {
  const d = $state<Detail>({ panel: null, selected: null, min: null, room: 0 });
  setContext(KEY, d);
  return d;
}

/** A list's side: the ListDetail it is in, if any. */
export function useDetail(): Detail | undefined {
  return getContext<Detail | undefined>(KEY);
}

/** Shadow any outer ListDetail context for content rendered inside a side panel. */
export function clearDetail(): void {
  setContext(KEY, undefined);
}
