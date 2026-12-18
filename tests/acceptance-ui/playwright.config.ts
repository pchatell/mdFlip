import { defineConfig, devices } from "@playwright/test";
import { cucumberReporter, defineBddConfig } from "playwright-bdd";

// Runs every @ui scenario of features/ against the UI served by Vite, with
// the Tauri backend mocked. Undefined steps fail the run. The Cucumber JSON
// report feeds the acceptance gate (`cargo xtask acceptance report`).
const testDir = defineBddConfig({
  featuresRoot: "../../features",
  features: "../../features/**/*.feature",
  steps: "steps/**/*.ts",
  tags: "@ui",
  missingSteps: "fail-on-run",
});

// Optional local override, e.g. a preinstalled Chromium.
const executablePath = process.env.PW_CHROMIUM_PATH;

export default defineConfig({
  testDir,
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: [["list"], cucumberReporter("json", { outputFile: "../../target/acceptance/ui.json" })],
  use: { baseURL: "http://localhost:1420", trace: "off" },
  webServer: {
    command: "pnpm --filter ui dev",
    url: "http://localhost:1420",
    reuseExistingServer: !process.env.CI,
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"], launchOptions: { executablePath } },
    },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
});
