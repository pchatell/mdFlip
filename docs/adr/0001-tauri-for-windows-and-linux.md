# 1. Tauri 2 desktop app for Windows and Linux

- Status: accepted
- Date: 2026-12-18

## Context

MdFlip must be light and very responsive, with a Rust backend and a web UI. The owner limits the first platforms to Windows and Linux.

## Decision

Build with Tauri 2 on the system webview (WebView2 on Windows, WebKitGTK on Linux). macOS is out of scope for now; nothing in the code should prevent adding it later.

## Consequences

- Installers of a few MB instead of about 100 MB for Electron, fast startup.
- Two rendering engines to test: the UI acceptance tests run in Chromium and WebKit.
- WebView2 runs its own processes, so idle memory on Windows stays in the tens of MB.
