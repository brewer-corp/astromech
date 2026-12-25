import assert from "node:assert/strict";
import test from "node:test";
import { lineSplitter, readLineSync } from "../src/lines.js";

/**
 * A reader over `chunks`, as fs.readSync is over a pipe: a number is bytes that many, a string
 * an error with that code, and after the last the input has ended.
 * @param {(string | Uint8Array)[]} chunks
 */
function input(chunks) {
  const pending = [...chunks];
  let taken = 0;
  /** @type {(fd: number, buffer: Uint8Array) => number} */
  const read = (_fd, buffer) => {
    const next = pending[0];
    if (next === undefined) return 0;
    if (typeof next === "string") {
      pending.shift();
      throw Object.assign(new Error(next), { code: next });
    }
    buffer[0] = /** @type {number} */ (next[taken]);
    taken += 1;
    if (taken === next.length) {
      pending.shift();
      taken = 0;
    }
    return 1;
  };
  return { read, left: () => pending.length };
}

const bytes = (/** @type {string} */ text) => new TextEncoder().encode(text);

test("the first line is read alone: what follows it stays for the stream", () => {
  const { read, left } = input([bytes('{"cmd":"init"}\n{"cmd"'), bytes(':"quit"}\n')]);
  assert.equal(readLineSync(0, read), '{"cmd":"init"}');
  assert.equal(left(), 2, "nothing past the newline was read");
});

test("a line is whole however it arrives, with Windows' line end or a wait in it", () => {
  const { read } = input([bytes('{"token":"cmdr '), "EAGAIN", bytes("Sm\u00f8rg"), bytes('"}\r\n')]);
  assert.equal(readLineSync(0, read), '{"token":"cmdr Sm\u00f8rg"}');
});

test("input that ends before a line does is no line", () => {
  assert.equal(readLineSync(0, input([bytes('{"cmd":"in')]).read), null);
  assert.equal(readLineSync(0, input([]).read), null);
  // Windows reports a closed pipe as an error, not as zero bytes.
  assert.equal(readLineSync(0, input(["EOF"]).read), null);
});

test("a stream's chunks come out as whole lines", () => {
  /** @type {string[]} */
  const lines = [];
  const feed = lineSplitter((line) => lines.push(line));
  for (const chunk of ['{"cmd":"fo', 'cus"}\n{"cmd":"quit"}\r\n\n{"cmd"', ':"focus","route":"settings"}', "\n"]) feed(chunk);
  assert.deepEqual(lines, ['{"cmd":"focus"}', '{"cmd":"quit"}', '{"cmd":"focus","route":"settings"}']);
});
