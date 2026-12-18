# 6. Desktop app bootstrap and the e2e runner

- Status: accepted
- Date: 2026-12-18
- Story: #8

## Context

Story #8 creates the Tauri 2 app (ADR 0001) and needs the `@e2e` runner announced in `docs/architecture.md` to prove that the window opens with the right title and that the app exits cleanly when it is closed. Two of these facts are outside the webview: the native window title and the process exit code. The run happens on Linux under `xvfb`, with no window manager. No `type:decision` issue was opened: the stack (Tauri 2, WebdriverIO, `tauri-driver`) is already set, and the security defaults below open nothing.

## Decision

- **App crate**: `app/` (package and binary `mdflip`), the composition root. No plugin, no IPC command. One window, label `main`, title `MdFlip`.
- **Security defaults**: the only capability, `default`, grants no permission; the CSP is `default-src 'self'` with no `unsafe-inline` or `unsafe-eval`, and `withGlobalTauri` is off. Unit tests in `app/src/main.rs` guard these values. Any new permission, plugin or CSP source needs a `type:decision` issue.
- **E2e runner**: `@cucumber/cucumber` with WebdriverIO used as a library through `tauri-driver`, rather than the WebdriverIO test runner. It writes the Cucumber JSON that the acceptance gate reads, fails on undefined or pending steps (`strict`), and lets steps observe what WebDriver cannot. Steps are TypeScript run by Node 22's type stripping, checked by `tsc` in `pnpm lint`: no transpiler.
- **Native observation**: `tauri-driver` launches `tests/e2e/support/run-app.sh`, which runs the release binary and records its stderr and exit code. `tests/e2e/support/x11.py` reads native window titles and sends `WM_DELETE_WINDOW` (what a close button sends) through libX11 with `ctypes`: no extra package.
- **Clean exit**: exit code 0 and no stderr line except known `xvfb` noise (no accessibility bus, no GPU).
- **Installers**: `.deb` on Linux and `.msi` on Windows. No AppImage: it bundles WebKitGTK and cannot meet the 10 MB budget.

## Consequences

- The e2e suite runs only on Linux, as `docs/architecture.md` states; Windows is covered by the `build` job (installer and size).
- `x11.py` depends on X11. If the e2e environment moves to Wayland, the native helper must change.
- Later stories reuse the WebDriver session in `tests/e2e/support/app.ts` to drive the webview.
