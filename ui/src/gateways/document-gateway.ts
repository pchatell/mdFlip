import { invoke } from "@tauri-apps/api/core";
import { toOpenError, type OpenedDocument, type OpenResult } from "../core";

/** Opens documents through the backend. */
export interface DocumentGateway {
  /** Lets the user pick a Markdown file in the native dialog and reads it. */
  openDocument(): Promise<OpenResult>;
}

/** The real backend, through the `open_document` IPC command (ADR 0007). */
export class TauriDocumentGateway implements DocumentGateway {
  async openDocument(): Promise<OpenResult> {
    try {
      const document = await invoke<OpenedDocument | null>("open_document");
      return document ? { status: "opened", document } : { status: "cancelled" };
    } catch (error) {
      return { status: "failed", error: toOpenError(error) };
    }
  }
}
