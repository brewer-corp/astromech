/**
 * Lines from the core on the shell's stdin: the first one read at once, before Electron starts,
 * and the rest as they arrive.
 */
import fs from "node:fs";

/**
 * Read one line from `fd`, waiting for it; null when the input ends first. One byte at a time,
 * so nothing after the line is taken from whoever reads `fd` next.
 * @param {number} fd
 * @param {(fd: number, buffer: Uint8Array) => number} read How to read some bytes (fs.readSync).
 * @returns {string | null}
 */
export function readLineSync(fd, read = (fd, buffer) => fs.readSync(fd, buffer)) {
  const byte = new Uint8Array(1);
  /** @type {number[]} */
  const bytes = [];
  for (;;) {
    let n;
    try {
      n = read(fd, byte);
    } catch (e) {
      const code = /** @type {NodeJS.ErrnoException} */ (e).code;
      // A pipe with nothing in it yet, where it doesn't block.
      if (code === "EAGAIN") {
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 5);
        continue;
      }
      // Windows reports the end of a pipe as an error.
      return null;
    }
    if (n === 0) return null;
    if (byte[0] === 0x0a) return Buffer.from(bytes).toString("utf8").replace(/\r$/, "");
    bytes.push(/** @type {number} */ (byte[0]));
  }
}

/**
 * A function to give a stream's chunks, which calls `onLine` with each whole line.
 * @param {(line: string) => void} onLine
 * @returns {(chunk: string) => void}
 */
export function lineSplitter(onLine) {
  let rest = "";
  return (chunk) => {
    rest += chunk;
    for (let end = rest.indexOf("\n"); end >= 0; end = rest.indexOf("\n")) {
      const line = rest.slice(0, end).replace(/\r$/, "");
      rest = rest.slice(end + 1);
      if (line !== "") onLine(line);
    }
  };
}
