/**
 * Gateways: access to the Rust backend behind interfaces, so that views and
 * tests can swap the real Tauri IPC for a mock. May depend on `core` only.
 */
export * from "./document-gateway";
