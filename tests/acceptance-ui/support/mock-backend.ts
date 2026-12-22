import type { Page } from "@playwright/test";

/**
 * What the mocked backend holds for a file name: its text and the HTML the
 * real renderer gives for it, or the error reading it gives.
 */
export type MockFile =
  { content: string; html: string } | { error: "NotFound" | "CannotRead" | "NotUtf8" };

type Reply = { ok: unknown } | { err: unknown };

/** Where the mocked backend keeps a file name. */
const pathOf = (name: string) => `/home/reader/${name}`;

/**
 * Stands in for the Rust backend behind Tauri IPC. It installs
 * `window.__TAURI_INTERNALS__`, the object `@tauri-apps/api` calls, so the
 * real gateway code runs and only the backend is fake. The open dialog is
 * scripted: the next `open_document` picks the file set by `choose`. The
 * recent files follow the backend rules of ADR 0008: newest first, and a
 * missing file leaves the list when it is reopened. Links follow ADR 0010:
 * `http(s)` and `mailto` go to a recorded browser, a Markdown file next to
 * the displayed one replaces it, anything else is ignored. The theme
 * follows ADR 0011: System until one is chosen, kept across page reloads
 * (a restart of MdFlip), any other value refused.
 */
export class MockBackend {
  private readonly files = new Map<string, MockFile>();
  private choice: string | null = null;
  /** File names, newest first. */
  private recent: string[] = [];
  /** The file name displayed, if any. */
  private current: string | null = null;
  /** The theme kept in the settings. */
  theme = "system";
  /** Every link the UI asked the backend to follow, in order. */
  readonly followed: string[] = [];
  /** Every URL handed to the system browser, in order. */
  readonly browser: string[] = [];
  /** Every command the UI invoked, in order. */
  readonly commands: string[] = [];

  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.exposeFunction("__mdflipInvoke", (command: string, args: unknown) =>
      this.invoke(command, args),
    );
    await this.page.addInitScript(() => {
      const target = window as unknown as Record<string, unknown>;
      const call = target.__mdflipInvoke as (command: string, args: unknown) => Promise<Reply>;
      target.__TAURI_INTERNALS__ = {
        invoke: async (command: string, args: unknown) => {
          const reply = await call(command, args ?? {});
          if ("err" in reply) {
            throw reply.err;
          }
          return reply.ok;
        },
      };
    });
  }

  /** Puts `name` at the top of the recent files, as if opened before. */
  addRecent(name: string): void {
    this.recent = [name, ...this.recent.filter((known) => known !== name)];
  }

  private invoke(command: string, args: unknown): Reply {
    this.commands.push(command);
    switch (command) {
      case "open_document":
        return this.openDocument();
      case "list_recent_files":
        return { ok: this.recent.map(pathOf) };
      case "open_recent_file":
        return this.openRecentFile((args as { path?: unknown }).path);
      case "follow_link":
        return this.followLink((args as { href?: unknown }).href);
      case "get_theme":
        return { ok: this.theme };
      case "set_theme":
        return this.setTheme((args as { choice?: unknown }).choice);
      default:
        return { err: `unknown command ${command}` };
    }
  }

  private setTheme(choice: unknown): Reply {
    if (choice !== "light" && choice !== "dark" && choice !== "system") {
      return { err: `unknown theme "${String(choice)}"` };
    }
    this.theme = choice;
    return { ok: null };
  }

  private openRecentFile(path: unknown): Reply {
    const name = this.recent.find((known) => pathOf(known) === path);
    if (name === undefined) {
      return { err: { kind: "NotFound", fileName: "", path } };
    }
    const file = this.files.get(name) ?? { error: "NotFound" };
    if ("error" in file) {
      if (file.error === "NotFound") {
        this.recent = this.recent.filter((known) => known !== name);
      }
      return { err: { kind: file.error, fileName: name, path } };
    }
    this.addRecent(name);
    this.current = name;
    return { ok: { path, fileName: name, content: file.content, html: file.html } };
  }

  addFile(name: string, file: MockFile): void {
    this.files.set(name, file);
  }

  /** What the backend holds for `name`, if anything. */
  file(name: string): MockFile | undefined {
    return this.files.get(name);
  }

  /** Whether `addFile` was called for `name`. */
  hasFile(name: string): boolean {
    return this.files.has(name);
  }

  /** The file the user will pick in the next open dialog. */
  choose(name: string): void {
    this.choice = name;
  }

  private openDocument(): Reply {
    const name = this.choice;
    this.choice = null;
    if (name === null) {
      return { ok: null };
    }
    const file = this.files.get(name) ?? { error: "NotFound" };
    if ("error" in file) {
      return { err: { kind: file.error, fileName: name } };
    }
    this.addRecent(name);
    this.current = name;
    return {
      ok: { path: pathOf(name), fileName: name, content: file.content, html: file.html },
    };
  }

  /** All files sit in one folder, so a relative link is a file name. */
  private followLink(href: unknown): Reply {
    const ignored = { ok: { kind: "ignored" } };
    if (typeof href !== "string") {
      return ignored;
    }
    this.followed.push(href);
    if (/^(https?|mailto):/i.test(href)) {
      this.browser.push(href);
      return { ok: { kind: "external" } };
    }
    if (this.current === null || !/^[^#?/\\:]+\.(md|markdown)$/i.test(href)) {
      return ignored;
    }
    const file = this.files.get(href) ?? { error: "NotFound" };
    if ("error" in file) {
      return { err: { kind: file.error, fileName: href, path: pathOf(href) } };
    }
    this.addRecent(href);
    this.current = href;
    const document = { path: pathOf(href), fileName: href, content: file.content, html: file.html };
    return { ok: { kind: "document", document } };
  }
}
