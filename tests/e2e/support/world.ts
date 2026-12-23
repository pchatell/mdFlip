import { After, setDefaultTimeout, setWorldConstructor, World } from "@cucumber/cucumber";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { App } from "./app.ts";

setDefaultTimeout(60_000);

export class E2eWorld extends World {
  readonly app = new App();
  private scratch?: string;

  /** A folder of the scenario's own, removed after it. */
  get dir(): string {
    this.scratch ??= mkdtempSync(join(tmpdir(), "mdflip-e2e-"));
    return this.scratch;
  }

  removeDir(): void {
    if (this.scratch) rmSync(this.scratch, { recursive: true, force: true });
  }
}

setWorldConstructor(E2eWorld);

After(async function (this: E2eWorld) {
  await this.app.stop();
  this.removeDir();
});
