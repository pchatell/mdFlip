import type { Page } from "@playwright/test";

/** What the mocked backend holds for a file name. */
export type MockFile = { content: string } | { error: "NotFound" | "CannotRead" | "NotUtf8" };

type Reply = { ok: unknown } | { err: unknown };

/**
 * Stands in for the Rust backend behind Tauri IPC. It installs
 * `window.__TAURI_INTERNALS__`, the object `@tauri-apps/api` calls, so the
 * real gateway code runs and only the backend is fake. The open dialog is
 * scripted: the next `open_document` picks the file set by `choose`.
 */
export class MockBackend {
  private readonly files = new Map<string, MockFile>();
  private choice: string | null = null;

  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.exposeFunction("__mdflipOpenDocument", () => this.openDocument());
    await this.page.addInitScript(() => {
      const target = window as unknown as Record<string, unknown>;
      const open = target.__mdflipOpenDocument as () => Promise<Reply>;
      target.__TAURI_INTERNALS__ = {
        invoke: async (command: string) => {
          if (command !== "open_document") {
            throw `unknown command ${command}`;
          }
          const reply = await open();
          if ("err" in reply) {
            throw reply.err;
          }
          return reply.ok;
        },
      };
    });
  }

  addFile(name: string, file: MockFile): void {
    this.files.set(name, file);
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
    return { ok: { path: `/home/reader/${name}`, fileName: name, content: file.content } };
  }
}
