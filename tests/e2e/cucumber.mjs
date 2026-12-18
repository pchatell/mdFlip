// Runs every @e2e scenario of features/ on the built app (WebdriverIO +
// tauri-driver, Linux under xvfb). Strict: undefined or pending steps fail.
// The Cucumber JSON report feeds the acceptance gate.
export default {
  paths: ["../../features/**/*.feature"],
  tags: "@e2e",
  import: ["support/**/*.ts", "steps/**/*.ts"],
  format: ["progress", "json:../../target/acceptance/e2e.json"],
  strict: true,
};
