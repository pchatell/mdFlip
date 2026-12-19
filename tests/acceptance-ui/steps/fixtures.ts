import { createBdd, test as base } from "playwright-bdd";
import { MockBackend } from "../support/mock-backend";

interface Fixtures {
  /** The fake Rust backend behind Tauri IPC, installed before the page loads. */
  backend: MockBackend;
  /** Values a step remembers for a later step of the same scenario. */
  memory: Map<string, string>;
}

export const test = base.extend<Fixtures>({
  backend: async ({ page }, use) => {
    const backend = new MockBackend(page);
    await backend.install();
    await use(backend);
  },
  // Playwright needs an object pattern even when a fixture uses no other.
  // eslint-disable-next-line no-empty-pattern
  memory: async ({}, use) => {
    await use(new Map());
  },
});

// Shared step builders. Step files import { Given, When, Then } from here.
export const { Given, When, Then } = createBdd(test);
