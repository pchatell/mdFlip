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
 * missing file leaves the list when it is reopened. Every open follows
 * ADR 0014: a file gets a tab with a new id, or the id of its tab when it
 * is already open, ids are never given again, `show_document` displays a
 * tab and `close_document` closes one, displaying the right-hand
 * neighbour of the displayed tab, else the left-hand one. Links follow
 * ADR 0010 and ADR 0014: `http(s)` and `mailto` go to a recorded browser,
 * a Markdown file next to the document the link was clicked in opens in a
 * tab, anything else is ignored. The theme
 * follows ADR 0011: System until one is chosen, kept across page reloads
 * (a restart of MdFlip), any other value refused. Launches follow
 * ADR 0014 too: a launch opens its file like the dialog, and
 * `watch_launches` sends it through its channel, a launch made before the
 * UI subscribed once it does. Saves follow ADR 0018: `save_document`
 * writes the text of a tab to its file, kept as what is on disk, unless
 * the file was made read-only, which gives `CannotWrite`.
 */
export class MockBackend {
  private readonly files = new Map<string, MockFile>();
  private choice: string | null = null;
  /** File names, newest first. */
  private recent: string[] = [];
  /** The open documents: tab id and file name, in the order opened. */
  private readonly tabs: { id: number; name: string }[] = [];
  /** The documents as their tabs opened them, by file name. */
  private readonly opened = new Map<string, { content: string; html: string }>();
  /** The files made read-only, by name. */
  private readonly readOnly = new Set<string>();
  /** The last tab id given. */
  private lastId = 0;
  /** The id of the tab displayed, if any. */
  displayed: number | null = null;
  /** The theme kept in the settings. */
  theme = "system";
  /** Every link the UI asked the backend to follow, in order. */
  readonly followed: string[] = [];
  /** Every URL handed to the system browser, in order. */
  readonly browser: string[] = [];
  /** Every command the UI invoked, in order. */
  readonly commands: string[] = [];
  /** The channel `watch_launches` subscribed, and the index of its next message. */
  private launchChannel: { id: number; next: number } | null = null;
  /** Launches made before the UI subscribed. */
  private pendingLaunches: unknown[] = [];

  constructor(private readonly page: Page) {}

  async install(): Promise<void> {
    await this.page.exposeFunction("__mdflipInvoke", (command: string, args: unknown) =>
      this.invoke(command, args),
    );
    await this.page.addInitScript(() => {
      const target = window as unknown as Record<string, unknown>;
      const call = target.__mdflipInvoke as (command: string, args: unknown) => Promise<Reply>;
      // Channels (`watch_launches`) register their callback here, and are
      // sent to the backend as "__CHANNEL__:<id>", as `toJSON` gives.
      const callbacks = new Map<number, (message: unknown) => void>();
      let nextCallback = 1;
      target.__mdflipCallback = (id: number, message: unknown) => callbacks.get(id)?.(message);
      target.__TAURI_INTERNALS__ = {
        transformCallback: (callback: (message: unknown) => void) => {
          const id = nextCallback++;
          callbacks.set(id, callback);
          return id;
        },
        unregisterCallback: (id: number) => callbacks.delete(id),
        invoke: async (command: string, args: unknown) => {
          const reply = await call(command, JSON.parse(JSON.stringify(args ?? {})));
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
      case "follow_link": {
        const { id, href } = args as { id?: unknown; href?: unknown };
        return this.followLink(id, href);
      }
      case "show_document":
        return this.showDocument((args as { id?: unknown }).id);
      case "close_document":
        return this.closeDocument((args as { id?: unknown }).id);
      case "save_document": {
        const { id, content } = args as { id?: unknown; content?: unknown };
        return this.saveDocument(id, content);
      }
      case "watch_launches":
        return this.watchLaunches((args as { onLaunch?: unknown }).onLaunch);
      case "get_theme":
        return { ok: this.theme };
      case "set_theme":
        return this.setTheme((args as { choice?: unknown }).choice);
      default:
        return { err: `unknown command ${command}` };
    }
  }

  /**
   * The system launches MdFlip with `name`, as `mdflip <name>` or "Open
   * with" does: the file opens in a tab like the dialog opens it, or a
   * missing one fails. The UI gets the launch through `watch_launches`,
   * once it subscribed.
   */
  async launch(name: string): Promise<void> {
    const file = this.files.get(name) ?? { error: "NotFound" };
    const payload =
      "error" in file
        ? { status: "failed", error: { kind: file.error, fileName: name, path: pathOf(name) } }
        : { status: "opened", document: this.show(name, file) };
    if (this.launchChannel === null) {
      this.pendingLaunches.push(payload);
      return;
    }
    await this.sendLaunch(payload);
  }

  private watchLaunches(channel: unknown): Reply {
    const id = typeof channel === "string" ? Number(/^__CHANNEL__:(\d+)$/.exec(channel)?.[1]) : NaN;
    if (!Number.isInteger(id)) {
      return { err: "invalid channel" };
    }
    this.launchChannel = { id, next: 0 };
    const pending = this.pendingLaunches;
    this.pendingLaunches = [];
    void (async () => {
      for (const payload of pending) {
        await this.sendLaunch(payload);
      }
    })();
    return { ok: null };
  }

  private async sendLaunch(message: unknown): Promise<void> {
    const channel = this.launchChannel;
    if (channel === null) {
      return;
    }
    const index = channel.next++;
    await this.page.evaluate(
      ([id, raw]) => {
        const send = (window as unknown as Record<string, unknown>).__mdflipCallback as (
          id: number,
          message: unknown,
        ) => void;
        send(id, raw);
      },
      [channel.id, { message, index }] as const,
    );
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
    return { ok: this.show(name, file) };
  }

  /**
   * Opens `name` in a tab, or displays its tab when it is already open,
   * records it in the recent files, and gives the open payload. A file
   * already open keeps the document of its tab.
   */
  private show(name: string, file: { content: string; html: string }): unknown {
    let tab = this.tabs.find((known) => known.name === name);
    if (tab === undefined) {
      this.lastId += 1;
      tab = { id: this.lastId, name };
      this.tabs.push(tab);
      this.opened.set(name, file);
    }
    const shown = this.opened.get(name) ?? file;
    this.addRecent(name);
    this.displayed = tab.id;
    return { id: tab.id, path: pathOf(name), fileName: name, ...shown };
  }

  /**
   * Opens `name` in a tab, as a launch or the dialog would, and gives its
   * open payload, for a page that shows a document without the window's
   * open flow (the editor harness).
   */
  openInTab(name: string): unknown {
    const file = this.files.get(name);
    if (file === undefined || "error" in file) {
      throw new Error(`the mocked backend cannot open "${name}"`);
    }
    return this.show(name, file);
  }

  /** `name` can no longer be written, as after `chmod a-w`. */
  makeReadOnly(name: string): void {
    this.readOnly.add(name);
  }

  /** The text `name` holds on disk, if it exists. */
  onDisk(name: string): string | undefined {
    const file = this.files.get(name);
    return file === undefined || "error" in file ? undefined : file.content;
  }

  private saveDocument(id: unknown, content: unknown): Reply {
    const tab = this.tabs.find((known) => known.id === id);
    if (tab === undefined || typeof content !== "string") {
      return { err: { kind: "NotFound", fileName: "" } };
    }
    if (this.readOnly.has(tab.name)) {
      return { err: { kind: "CannotWrite", fileName: tab.name } };
    }
    const saved = { ...(this.opened.get(tab.name) ?? { html: "" }), content };
    this.opened.set(tab.name, saved);
    this.files.set(tab.name, saved);
    return { ok: null };
  }

  /** The file names of the open tabs, in order. */
  tabNames(): string[] {
    return this.tabs.map((tab) => tab.name);
  }

  /** The file name of the tab displayed, as the window title shows it. */
  displayedName(): string | null {
    return this.tabs.find((tab) => tab.id === this.displayed)?.name ?? null;
  }

  private showDocument(id: unknown): Reply {
    if (this.tabs.some((tab) => tab.id === id)) {
      this.displayed = id as number;
    }
    return { ok: null };
  }

  private closeDocument(id: unknown): Reply {
    const index = this.tabs.findIndex((tab) => tab.id === id);
    if (index >= 0) {
      const [closed] = this.tabs.splice(index, 1);
      if (closed) {
        this.opened.delete(closed.name);
      }
      if (this.displayed === id) {
        this.displayed = (this.tabs[index] ?? this.tabs.at(-1))?.id ?? null;
      }
    }
    return { ok: null };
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
    return { ok: this.show(name, file) };
  }

  /**
   * All files sit in one folder, so a relative link is a file name. It is
   * followed from the tab `id`; a relative link of an unknown tab is
   * ignored.
   */
  private followLink(id: unknown, href: unknown): Reply {
    const ignored = { ok: { kind: "ignored" } };
    if (typeof href !== "string") {
      return ignored;
    }
    this.followed.push(href);
    if (/^(https?|mailto):/i.test(href)) {
      this.browser.push(href);
      return { ok: { kind: "external" } };
    }
    const source = this.tabs.some((tab) => tab.id === id);
    if (!source || !/^[^#?/\\:]+\.(md|markdown)$/i.test(href)) {
      return ignored;
    }
    const file = this.files.get(href) ?? { error: "NotFound" };
    if ("error" in file) {
      return { err: { kind: file.error, fileName: href, path: pathOf(href) } };
    }
    return { ok: { kind: "document", document: this.show(href, file) } };
  }
}
