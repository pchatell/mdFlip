import { invoke } from "@tauri-apps/api/core";
import {
  toFollowResult,
  toOpenError,
  toRecentFiles,
  type FollowResult,
  type OpenedDocument,
  type OpenResult,
  type RecentFile,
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
   * Follows a link of the displayed document: a URL opens in the browser,
   * a Markdown file replaces the document. Anchors stay in the view.
   */
  followLink(href: string): Promise<FollowResult>;
}

/**
 * The real backend, through the `open_document` (ADR 0007),
 * `list_recent_files` and `open_recent_file` (ADR 0008) and `follow_link`
 * (ADR 0010) IPC commands.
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

  async followLink(href: string): Promise<FollowResult> {
    try {
      return toFollowResult(await invoke<unknown>("follow_link", { href }));
    } catch (error) {
      return { status: "failed", error: toOpenError(error) };
    }
  }
}
