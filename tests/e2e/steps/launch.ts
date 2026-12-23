// Steps of "Open a Markdown file from the system" (issue #12) on the built
// app: MdFlip launched with a file, then launched again while it runs, as
// the command line, a double-click or "Open with" do. A later launch hands
// its file to the running window through the single instance (D-Bus on
// Linux: the suite runs in `dbus-run-session`).
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Given, Then, When } from "@cucumber/cucumber";
import { waitFor } from "../support/app.ts";
import type { E2eWorld } from "../support/world.ts";

/** The title of a sample file: its name without extension, capitalized. */
function titleOf(name: string): string {
  const stem = name.replace(/\.(md|markdown)$/i, "");
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/** Writes a sample file `name` in the scenario's folder; its absolute path. */
function writeSample(world: E2eWorld, name: string): string {
  const path = join(world.dir, name);
  writeFileSync(path, `# ${titleOf(name)}\n\nSome *Markdown* text.\n`);
  return path;
}

/** The window shows the document `name`: its title and its preview. */
async function expectContentOf(world: E2eWorld, name: string): Promise<void> {
  await world.app.waitForWindow(`${name} - MdFlip`);
  await world.app.waitForTexts("article.preview h1", [titleOf(name)]);
}

// The command runs in the scenario's folder, so a relative path names a
// file there.
When("I run {string}", async function (this: E2eWorld, command: string) {
  const [program, ...args] = command.split(/\s+/);
  assert.equal(program, "mdflip");
  for (const arg of args.filter((arg) => /\.(md|markdown)$/i.test(arg))) {
    writeSample(this, arg);
  }
  await this.app.launch({ args, cwd: this.dir });
});

Then(
  "MdFlip opens {string} and displays its content",
  async function (this: E2eWorld, name: string) {
    await expectContentOf(this, name);
  },
);

// The system passes the absolute path of the file.
Given("{string} is already open in MdFlip", async function (this: E2eWorld, name: string) {
  const path = writeSample(this, name);
  await this.app.launch({ args: [path], cwd: this.dir });
  await expectContentOf(this, name);
});

// Another app has the focus when the reader opens the file, and the system
// starts MdFlip from a folder of its own.
When("I open {string} from my file explorer", function (this: E2eWorld, name: string) {
  const path = join(this.dir, name);
  this.app.blurWindows();
  assert.equal(this.app.focusedWindow(), undefined, "a window still has the focus");
  const elsewhere = join(this.dir, "elsewhere");
  mkdirSync(elsewhere, { recursive: true });
  const code = this.app.launchAgain({ args: [path], cwd: elsewhere });
  assert.equal(code, 0, "the second launch did not hand over and exit");
});

Then("the MdFlip window comes to the front", async function (this: E2eWorld) {
  const focused = await waitFor("the MdFlip window to have the focus", () => {
    const title = this.app.focusedWindow();
    return title !== undefined && /(^| - )MdFlip$/.test(title) ? title : undefined;
  });
  const windows = this.app.windowTitles().filter((title) => /(^| - )MdFlip$/.test(title));
  assert.deepEqual(windows, [focused], "MdFlip has more than its one window");
});

Then("I see the content of {string}", async function (this: E2eWorld, name: string) {
  await expectContentOf(this, name);
  // The file was already open: it keeps its one tab, so no tab bar shows.
  assert.deepEqual(await this.app.texts("[role=tab]"), []);
});
