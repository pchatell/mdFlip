import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createConnection } from "node:net";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { remote } from "webdriverio";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
const runDir = join(root, "target/e2e-run");
const wrapper = join(here, "run-app.sh");
const x11 = join(here, "x11.py");
const driverPort = 4444;
/** The release build the steps launch, as `support/run-app.sh` does. */
const binary = process.env.MDFLIP_APP ?? join(root, "target/release/mdflip");

/** How the system starts MdFlip: its arguments and working directory. */
export interface Launch {
  args?: string[];
  cwd?: string;
}

/** Lines the app writes on stderr under xvfb that are not app errors. */
const environmentNoise = [
  /^$/,
  /AT-SPI: Error retrieving accessibility bus address/,
  /^MESA[-\w]*: warning: /,
  /^libEGL warning: /,
  /Gdk-Message: .* Unable to load .* from the cursor theme/,
];

export async function waitFor<T>(
  what: string,
  probe: () => T | undefined,
  timeoutMs = 20_000,
): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const value = probe();
    if (value !== undefined) return value;
    if (Date.now() > deadline) throw new Error(`timed out waiting for ${what}`);
    await new Promise((done) => setTimeout(done, 100));
  }
}

function portOpen(port: number): Promise<boolean> {
  return new Promise((done) => {
    const socket = createConnection({ port, host: "127.0.0.1" });
    socket.once("connect", () => {
      socket.end();
      done(true);
    });
    socket.once("error", () => done(false));
  });
}

function tauriDriverPath(): string {
  const cargoBin = join(process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "bin", "tauri-driver");
  return existsSync(cargoBin) ? cargoBin : "tauri-driver";
}

/** The built app, driven through tauri-driver and observed natively. */
export class App {
  private driver?: ChildProcess;
  private browser?: WebdriverIO.Browser;

  /**
   * Starts tauri-driver and a WebDriver session, which launches the app
   * with `args`, from `cwd` (the folder of the tests by default).
   */
  async launch({ args = [], cwd }: Launch = {}): Promise<void> {
    this.driver = spawn(tauriDriverPath(), ["--port", String(driverPort)], {
      cwd,
      stdio: ["ignore", "ignore", "inherit"],
    });
    const deadline = Date.now() + 10_000;
    while (!(await portOpen(driverPort))) {
      if (Date.now() > deadline) throw new Error("tauri-driver did not start");
      await new Promise((done) => setTimeout(done, 100));
    }
    this.browser = await remote({
      hostname: "127.0.0.1",
      port: driverPort,
      logLevel: "error",
      capabilities: {
        // @ts-expect-error tauri-driver's own capability, unknown to WebdriverIO types
        "tauri:options": { application: wrapper, args },
      },
    });
  }

  /** Titles of the viewable native top-level windows. */
  windowTitles(): string[] {
    const result = spawnSync("python3", [x11, "titles"], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(`x11.py titles failed: ${result.stderr}`);
    return result.stdout.split("\n").filter((line) => line !== "");
  }

  async waitForWindow(title: string): Promise<void> {
    await waitFor(`a window titled "${title}"`, () =>
      this.windowTitles().includes(title) ? true : undefined,
    );
  }

  /**
   * Starts MdFlip again, as the system does for a file opened while it
   * runs, and waits until that process exits: the running one takes over.
   * Its exit code.
   */
  launchAgain({ args = [], cwd }: Launch): number | null {
    const result = spawnSync(binary, args, { cwd, timeout: 20_000, stdio: "ignore" });
    if (result.error) throw result.error;
    return result.status;
  }

  /** The text of each element of the page matching `selector`. */
  async texts(selector: string): Promise<string[]> {
    if (!this.browser) throw new Error("MdFlip is not running");
    const texts: string[] = [];
    for (const element of await this.browser.$$(selector)) {
      texts.push(await element.getText());
    }
    return texts;
  }

  /** Waits until the page shows `expected`, the texts matching `selector`. */
  async waitForTexts(selector: string, expected: string[]): Promise<void> {
    const deadline = Date.now() + 20_000;
    let last: string[] = [];
    for (;;) {
      last = await this.texts(selector);
      if (JSON.stringify(last) === JSON.stringify(expected)) return;
      if (Date.now() > deadline) {
        throw new Error(
          `"${selector}" shows ${JSON.stringify(last)}, not ${JSON.stringify(expected)}`,
        );
      }
      await new Promise((done) => setTimeout(done, 100));
    }
  }

  /** Moves the keyboard focus off every window, as when another app has it. */
  blurWindows(): void {
    const result = spawnSync("python3", [x11, "blur"], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(`x11.py blur failed: ${result.stderr}`);
  }

  /** The title of the top-level window that has the keyboard focus, if any. */
  focusedWindow(): string | undefined {
    const result = spawnSync("python3", [x11, "focused"], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(`x11.py focused failed: ${result.stderr}`);
    return result.stdout.trim() || undefined;
  }

  /** Sends the message the window manager sends on the close button. */
  closeWindow(title: string): void {
    const result = spawnSync("python3", [x11, "close", title], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(`x11.py close failed: ${result.stderr}`);
  }

  /** Exit code of the app process, once it has exited. */
  async waitForExit(): Promise<number> {
    const file = join(runDir, "exit-code");
    return waitFor("the app to exit", () =>
      existsSync(file) ? Number(readFileSync(file, "utf8").trim()) : undefined,
    );
  }

  /** What the app wrote on stderr, without the known xvfb noise. */
  errorOutput(): string[] {
    const file = join(runDir, "stderr");
    if (!existsSync(file)) return [];
    return readFileSync(file, "utf8")
      .split("\n")
      .filter((line) => !environmentNoise.some((noise) => noise.test(line.trim())));
  }

  /**
   * Ends the WebDriver session and tauri-driver, whatever state they are
   * in, and waits until the app has exited: while it runs, it holds the
   * single-instance name, and the next launch would hand over to it.
   */
  async stop(): Promise<void> {
    const launched = this.browser !== undefined;
    try {
      await this.browser?.deleteSession();
    } catch {
      // The app may already be gone, e.g. after closing its window.
    }
    this.driver?.kill();
    this.browser = undefined;
    this.driver = undefined;
    if (launched) await this.waitForAppGone();
  }

  /** Waits for the app process to end, and kills it after 10 s. */
  private async waitForAppGone(): Promise<void> {
    const file = join(runDir, "pid");
    if (!existsSync(file)) return;
    const pid = Number(readFileSync(file, "utf8").trim());
    const alive = () => {
      try {
        process.kill(pid, 0);
        return true;
      } catch {
        return false;
      }
    };
    const deadline = Date.now() + 10_000;
    while (alive()) {
      if (Date.now() > deadline) {
        process.kill(pid, "SIGKILL");
        return;
      }
      await new Promise((done) => setTimeout(done, 100));
    }
  }
}
