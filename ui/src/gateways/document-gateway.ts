import { Channel, invoke } from "@tauri-apps/api/core";
import {
  DEFAULT_THEME,
  toFollowResult,
  toLaunchResult,
  toOpenError,
  toRecentFiles,
  toThemeChoice,
  type FollowResult,
  type OpenedDocument,
  type OpenResult,
  type RecentFile,
  type ThemeChoice,
} from "../core";

/** Opens documents through the backend. */
export interface DocumentGateway {
  /** Lets the user pick a Markdown file in the native dialog and reads it. */
  openDocument(): Promise<OpenResult>;
  /** The recently opened files, newest first. */
  listRecentFiles(): Promise<RecentFile[]>;
  /** Reopens a file of the recent files; a missing one leaves the list. */
  openRecentFile(path: string): Promise<OpenResult>;
  /**
   * Follows a link of the document `id`: a URL opens in the browser, a
   * Markdown file opens in a new tab. Anchors stay in the view.
   */
  followLink(id: number, href: string): Promise<FollowResult>;
  /**
   * Tells the backend which tab is displayed, for the window title. Never
   * rejects: the tab stays displayed whatever the backend says.
   */
  showDocument(id: number): Promise<void>;
  /**
   * Tells the backend that the tab `id` is closed, so that the session
   * forgets it and the window title follows. Never rejects: the tab stays
   * closed whatever the backend says.
   */
  closeDocument(id: number): Promise<void>;
  /**
   * The preview of `content`, the text edited in the tab `id`, rendered as
   * that document (its images resolve from its folder). Nothing is saved.
   * `null` when the backend cannot answer; `""` for a tab closed meanwhile.
   */
  renderDocument(id: number, content: string): Promise<string | null>;
  /**
   * Calls `onLaunch` for each file the system asks MdFlip to open (command
   * line, double-click, "Open with"), those of the launch that started the
   * app first.
   */
  watchLaunches(onLaunch: (result: OpenResult) => void): Promise<void>;
  /** The theme the reader chose; System when none is saved or readable. */
  getTheme(): Promise<ThemeChoice>;
  /** Keeps the theme the reader chose. Rejects when it cannot be saved. */
  setTheme(choice: ThemeChoice): Promise<void>;
}

/**
 * The real backend, through the `open_document` (ADR 0007),
 * `list_recent_files` and `open_recent_file` (ADR 0008), `follow_link`
 * (ADR 0010), `get_theme` and `set_theme` (ADR 0011), and `show_document`
 * `close_document` and `watch_launches` (ADR 0014), and `render_document`
 * (ADR 0018) IPC commands.
 */
export class TauriDocumentGateway implements DocumentGateway {
  async openDocument(): Promise<OpenResult> {
    try {
      const document = await invoke<OpenedDocument | null>("open_document");
      return document ? { status: "opened", document } : { status: "cancelled" };
    } catch (error) {
      return { status: "failed", error: toOpenError(error) };
    }
  }

  async listRecentFiles(): Promise<RecentFile[]> {
    try {
      return toRecentFiles(await invoke<unknown>("list_recent_files"));
    } catch {
      return [];
    }
  }

  async openRecentFile(path: string): Promise<OpenResult> {
    try {
      const document = await invoke<OpenedDocument>("open_recent_file", { path });
      return { status: "opened", document };
    } catch (error) {
      return { status: "failed", error: toOpenError(error) };
    }
  }

  async followLink(id: number, href: string): Promise<FollowResult> {
    try {
      return toFollowResult(await invoke<unknown>("follow_link", { id, href }));
    } catch (error) {
      return { status: "failed", error: toOpenError(error) };
    }
  }

  async showDocument(id: number): Promise<void> {
    try {
      await invoke<null>("show_document", { id });
    } catch (error) {
      console.error("MdFlip: cannot show the document", error);
    }
  }

  async closeDocument(id: number): Promise<void> {
    try {
      await invoke<null>("close_document", { id });
    } catch (error) {
      console.error("MdFlip: cannot close the document", error);
    }
  }

  async renderDocument(id: number, content: string): Promise<string | null> {
    try {
      return await invoke<string>("render_document", { id, content });
    } catch (error) {
      console.error("MdFlip: cannot render the edited text", error);
      return null;
    }
  }

  async watchLaunches(onLaunch: (result: OpenResult) => void): Promise<void> {
    try {
      const channel = new Channel<unknown>((message) => {
        onLaunch(toLaunchResult(message));
      });
      await invoke<null>("watch_launches", { onLaunch: channel });
    } catch (error) {
      console.error("MdFlip: cannot watch the launches", error);
    }
  }

  async getTheme(): Promise<ThemeChoice> {
    try {
      return toThemeChoice(await invoke<unknown>("get_theme"));
    } catch {
      return DEFAULT_THEME;
    }
  }

  async setTheme(choice: ThemeChoice): Promise<void> {
    await invoke<null>("set_theme", { choice });
  }
}
