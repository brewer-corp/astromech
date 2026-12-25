import assert from "node:assert/strict";
import test from "node:test";
import { eventLine, isPageName, onServer, pageOf, pageUrl, parseCommand, parseInit } from "../src/protocol.js";

test("init carries the server, the token and where to open", () => {
  const line = '{"cmd":"init","http_port":4321,"token":"t0k","route":"settings","debug_port":9222,"user_data_dir":"C:\\\\data\\\\window"}';
  assert.deepEqual(parseInit(line), {
    init: { httpPort: 4321, token: "t0k", route: "settings", debugPort: 9222, userDataDir: "C:\\data\\window" },
  });
  // The supervisor leaves out what it has none of.
  assert.deepEqual(parseInit('{"cmd":"init","http_port":4321,"token":"t0k"}'), {
    init: { httpPort: 4321, token: "t0k", route: null, debugPort: null, userDataDir: null },
  });
});

test("a first line that isn't a usable init is refused, without quoting it", () => {
  const cases = [
    ["not json", "the first line isn't an init command"],
    ['{"cmd":"focus"}', "the first line isn't an init command"],
    ['["init"]', "the first line isn't an init command"],
    ['{"cmd":"init","token":"s3cret"}', "init has no http_port"],
    ['{"cmd":"init","http_port":70000,"token":"s3cret"}', "init has no http_port"],
    ['{"cmd":"init","http_port":4321}', "init has no token"],
    ['{"cmd":"init","http_port":4321,"token":""}', "init has no token"],
    ['{"cmd":"init","http_port":4321,"token":"s3cret","debug_port":"9222"}', "init's debug_port isn't a port"],
    ['{"cmd":"init","http_port":4321,"token":"s3cret","user_data_dir":7}', "init's user_data_dir isn't a path"],
  ];
  for (const [line, error] of cases) assert.deepEqual(parseInit(/** @type {string} */ (line)), { error }, line);
});

test("a route that isn't a page's name is dropped, in init and in focus", () => {
  for (const route of ["../x", "a/b", "settings?x=1", "", "#/settings", "javascript:alert(1)", 7, null]) {
    assert.equal(isPageName(route), false, String(route));
    const init = parseInit(JSON.stringify({ cmd: "init", http_port: 4321, token: "t", route }));
    assert.equal("init" in init && init.init.route, null, String(route));
    assert.deepEqual(parseCommand(JSON.stringify({ cmd: "focus", route })), { cmd: "focus", route: null });
  }
  assert.equal(isPageName("key-tester2"), true);
});

test("the commands after init are focus and quit; any other line is passed over", () => {
  assert.deepEqual(parseCommand('{"cmd":"focus","route":"engineering"}'), { cmd: "focus", route: "engineering" });
  assert.deepEqual(parseCommand('{"cmd":"focus"}'), { cmd: "focus", route: null });
  assert.deepEqual(parseCommand('{"cmd":"quit"}'), { cmd: "quit" });
  for (const line of ['{"cmd":"init","http_port":1,"token":"t"}', '{"cmd":"reload"}', "quit", "{", "null"]) {
    assert.equal(parseCommand(line), null, line);
  }
});

test("an event is one JSON line", () => {
  assert.equal(eventLine({ event: "page_loaded", route: null, ms: 412 }), '{"event":"page_loaded","route":null,"ms":412}\n');
});

test("the page's address, and the page an address shows", () => {
  assert.equal(pageUrl(4321, null), "http://127.0.0.1:4321/");
  assert.equal(pageUrl(4321, "settings"), "http://127.0.0.1:4321/#/settings");
  const cases = [
    ["http://127.0.0.1:4321/#/settings", "settings"],
    ["http://127.0.0.1:4321/#/materials?kind=encoded", "materials"],
    ["http://127.0.0.1:4321/#/engineering/7", "engineering/7"],
    ["http://127.0.0.1:4321/", null],
    ["http://127.0.0.1:4321/#/", null],
    ["about:blank", null],
  ];
  for (const [url, page] of cases) assert.equal(pageOf(/** @type {string} */ (url)), page, String(url));
});

test("only the core's own origin is on its server", () => {
  assert.equal(onServer("http://127.0.0.1:4321/#/settings", 4321), true);
  assert.equal(onServer("http://127.0.0.1:4321/assets/index.js", 4321), true);
  const off = [
    "http://127.0.0.1:4322/",
    "https://127.0.0.1:4321/",
    "http://localhost:4321/",
    "http://127.0.0.1.example.com:4321/",
    "http://127.0.0.1:4321@example.com/",
    "http://example.com/#http://127.0.0.1:4321/",
    "file:///C:/Windows/win.ini",
    "about:blank",
    "javascript:alert(1)",
    "not a url",
  ];
  for (const url of off) assert.equal(onServer(url, 4321), false, url);
});
