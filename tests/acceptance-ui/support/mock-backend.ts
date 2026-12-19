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
 * missing file leaves the list when it is reopened.
 */
export class MockBackend {
  private readonly files = new Map<string, MockFile>();
  private choice: string | null = null;
  /** File names, newest first. */
  private recent: string[] = [];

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
    switch (command) {
      case "open_document":
        return this.openDocument();
      case "list_recent_files":
        return { ok: this.recent.map(pathOf) };
      case "open_recent_file":
        return this.openRecentFile((args as { path?: unknown }).path);
      default:
        return { err: `unknown command ${command}` };
    }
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
    return { ok: { path, fileName: name, content: file.content, html: file.html } };
  }

  addFile(name: string, file: MockFile): void {
    this.files.set(name, file);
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
    return {
      ok: { path: pathOf(name), fileName: name, content: file.content, html: file.html },
    };
  }
}
