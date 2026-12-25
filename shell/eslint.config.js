import js from "@eslint/js";
import globals from "globals";

export default [
  { ignores: ["node_modules/"] },
  js.configs.recommended,
  { languageOptions: { globals: { ...globals.node } } },
  // The preload runs in the page's sandbox: CommonJS, with the page's globals.
  { files: ["src/preload.cjs"], languageOptions: { sourceType: "commonjs", globals: { ...globals.browser, require: "readonly" } } },
  {
    // The shell's stdout carries only its events to the core (src/main.js `emit`).
    files: ["src/**"],
    rules: { "no-console": "error" },
  },
  {
    // CONTRIBUTING.md Tests: a test waits on events, never on time.
    files: ["test/**", "e2e/**"],
    rules: {
      "no-restricted-globals": ["error", { name: "setTimeout", message: "Wait on an event, not on time (CONTRIBUTING.md Tests)." }],
      "no-restricted-properties": [
        "error",
        { object: "Date", property: "now", message: "No wall-clock reads in tests (CONTRIBUTING.md Tests)." },
        { object: "performance", property: "now", message: "No wall-clock reads in tests (CONTRIBUTING.md Tests)." },
      ],
    },
  },
];
