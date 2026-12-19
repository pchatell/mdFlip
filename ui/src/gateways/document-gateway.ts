import { invoke } from "@tauri-apps/api/core";
import {
  toOpenError,
  toRecentFiles,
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
}

/**
 * The real backend, through the `open_document` (ADR 0007),
 * `list_recent_files` and `open_recent_file` (ADR 0008) IPC commands.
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
}
