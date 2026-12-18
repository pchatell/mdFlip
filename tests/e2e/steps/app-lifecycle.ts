import assert from "node:assert/strict";
import { Given, Then, When } from "@cucumber/cucumber";
import type { E2eWorld } from "../support/world.ts";

const mainWindow = "MdFlip";

When("I launch MdFlip", async function (this: E2eWorld) {
  await this.app.launch();
});

Then("a window titled {string} opens", async function (this: E2eWorld, title: string) {
  await this.app.waitForWindow(title);
});

Given("MdFlip is running", async function (this: E2eWorld) {
  await this.app.launch();
  await this.app.waitForWindow(mainWindow);
});

When("I close the window", function (this: E2eWorld) {
  this.app.closeWindow(mainWindow);
});

Then("the app exits without an error", async function (this: E2eWorld) {
  const code = await this.app.waitForExit();
  assert.equal(code, 0, `exit code ${code}`);
  assert.deepEqual(this.app.errorOutput(), [], "the app wrote errors on stderr");
});
