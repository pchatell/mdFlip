import { After, setDefaultTimeout, setWorldConstructor, World } from "@cucumber/cucumber";
import { App } from "./app.ts";

setDefaultTimeout(60_000);

export class E2eWorld extends World {
  readonly app = new App();
}

setWorldConstructor(E2eWorld);

After(async function (this: E2eWorld) {
  await this.app.stop();
});
