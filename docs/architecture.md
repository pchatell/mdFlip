# MdFlip architecture

MdFlip is a Markdown viewer and editor for **Windows and Linux** (macOS is out of scope for now). It is a single repository: a Tauri 2 desktop app whose Rust backend follows a clean architecture, a layered TypeScript UI, and an acceptance test harness that runs every Gherkin scenario of the delivered stories in CI.

Decisions are recorded in [`adr/`](adr/).

## Principles

- **Clean architecture enforced by the compiler.** Each Rust layer is its own crate; a dependency pointing outwards does not compile, and `cargo xtask arch` checks the rules.
- **Business logic in Rust.** Markdown rendering (GFM), HTML sanitizing, code highlighting and document state live in Rust. The UI displays and relays.
- **Every acceptance criterion is a test.** Each scenario of a delivered story runs in CI. A scenario that is unbound, pending or failing blocks the pull request.
- **Light and fast.** Performance budgets are measured in CI and block like a failing test.

## Stack

| Need | Choice | Why |
| --- | --- | --- |
| Desktop shell | Tauri 2 + plugins `single-instance`, `dialog` and `opener` (in use, from Rust only, ADR 0007, ADR 0010, ADR 0014), `fs`, `window-state` | System webview, small installers (`.msi`, `.AppImage`, `.deb`), file association |
| Markdown rendering | `comrak` 1.x, no default features but `syntect-fancy` (CommonMark plus the GFM tables, task lists, strikethrough and autolinks; ADR 0009, ADR 0013, ADR 0015) | Tables, task lists, strikethrough, autolinks, heading anchors |
| HTML safety | `ammonia` 4.x, default allow-list plus `id` on headings, prefixed `user-content-`, the `image-placeholder` and `hl-*` classes on `span`, a `language-*` class on `code`, the `mermaid` class on `pre`, `data:image/...` URLs on `img src` only, and an inert task checkbox (ADR 0009, ADR 0010, ADR 0012, ADR 0013, ADR 0015, ADR 0016) | Removes `<script>` and dangerous attributes |
| Code highlighting in preview | `syntect` 5 with its default syntaxes and the pure-Rust `fancy-regex` engine, through a `comrak` syntax highlighter adapter writing `hl-` classes (ADR 0015) | Rendered in Rust, so testable without a browser; no C toolchain, no inline style |
| File watching | `notify` | Reload on external change |
| UI | TypeScript + Vite + Svelte 5, `@tauri-apps/api` (`invoke` only) | Compiled components, tiny runtime |
| Editor | CodeMirror 6 (`@codemirror/state`, `view`, `commands`, `language`, `lang-markdown`, and `@lezer/highlight`, loaded on demand; ADR 0017) + a Mermaid mode | Highlighting, undo/redo, line numbers, search, smooth on 5,000 lines |
| Diagrams | `mermaid` 12.x (JS) in the webview, imported on demand, `securityLevel: 'strict'` (ADR 0016) | Reference implementation, light and dark themes |
| Settings file | `serde` + `serde_json` in `infrastructure` (ADR 0008, ADR 0011) | Already pulled by Tauri; one versioned `settings.json` |
| Package managers | `cargo`, `pnpm` | Lockfiles committed |
| Desktop build | `@tauri-apps/cli` (`pnpm tauri build`) | Embeds `ui/dist`, bundles `.deb` and `.msi` |
| Benchmarks | `criterion` 0.8 (dev only, ADR 0009) | Statistics-driven timing of the rendering budget |

## Repository layout

```text
mdflip/
├── Cargo.toml                 # Cargo workspace
├── package.json               # pnpm workspace (ui + UI acceptance tests)
├── crates/
│   ├── domain/                # entities and rules, no external dependency
│   ├── application/           # use cases + ports (traits)
│   └── infrastructure/        # adapters: files, rendering, settings, watching
├── app/                       # src-tauri: IPC commands, wiring, plugins, tauri.conf.json, capabilities, icons, packaging/ (installer files)
├── ui/src/
│   ├── core/                  # screen state and display rules, plain TypeScript
│   ├── gateways/              # Tauri IPC behind interfaces
│   └── views/                 # Svelte components, CodeMirror, Mermaid, CSS themes
├── features/                  # .feature files copied from the issues, one folder per epic
├── tests/
│   ├── acceptance-core/       # cucumber (Rust) steps, application layer
│   ├── acceptance-ui/         # playwright-bdd steps, UI with a mocked backend
│   └── e2e/                   # Cucumber + WebdriverIO + tauri-driver on the built app
├── xtask/                     # tooling: features, acceptance gate, arch rules, harness (next, risk, trace, docs)
├── docs/                      # backlog, this document, ADRs
└── .github/                   # issue and PR templates, workflows, dependabot
```

## Layers

Dependencies always point to the domain: `app` → `infrastructure` → `application` → `domain`. The UI reaches the backend only through IPC commands that call use cases.

| Layer | Contents | May depend on | Examples |
| --- | --- | --- | --- |
| `domain` | Entities, value objects, pure rules, domain errors | `std` only | `Document` (content, path, dirty state), `OpenDocuments`, `ViewMode`, `ThemeChoice`, `RecentFiles` |
| `application` | Use cases and ports (traits) | `domain` | `OpenDocument`, `ShowDocument`, `SaveDocument`, `SaveAs`, `NewDocument`, `CloseDocument`, `RenderPreview`, `ToggleMode`, `ReloadOnExternalChange`; ports `FileStore`, `MarkdownRenderer`, `ImageStore`, `SettingsStore`, `FileWatcher`, `ExternalOpener` |
| `infrastructure` | Port implementations | `application`, `domain`, crates.io | `StdFileStore`, `StdImageStore`, `ComrakRenderer`, `JsonSettingsStore`, `NotifyWatcher` |
| `app` (Tauri) | Composition root, IPC commands, native dialogs, menus, shortcuts, CLI arguments, single instance | all of the above | `#[tauri::command] open_document` |
| `ui/core` | Screen state and display logic | nothing | open tabs, current mode, dirty indicator, scroll position |
| `ui/gateways` | Backend access behind interfaces | `ui/core` | `DocumentGateway` (real IPC or mock) |
| `ui/views` | Svelte components, CodeMirror, Mermaid, CSS | `ui/core`, `ui/gateways` | view header, editor, preview, themes |

IPC commands (ADR 0007): `open_document()`, which opens the native dialog filtered on Markdown (`md`, `markdown`), reads the chosen file through `OpenDocument`, renders it through `RenderPreview` (ADR 0009), sets the window title to `<file name> - MdFlip`, and returns `{ path, fileName, content, html }`, where `html` is the sanitized rendering the preview shows, `null` when cancelled or when a dialog is already open, or the error `{ kind: "NotFound" | "CannotRead" | "NotUtf8", fileName }`. A failed open leaves the displayed document unchanged. The session lock is held only to show the document read, never across the dialog. The `app` crate (binary `mdflip`) opens the `main` window titled MdFlip and registers `tauri-plugin-dialog`, driven from Rust only (`DialogPicker`, an adapter of the `FilePicker` port). Its only capability, `default`, grants no permission, and the CSP allows only the app's own resources (`default-src 'self'`, no inline script, no global `__TAURI__`), plus `data:` and `https:` images (`img-src 'self' data: https:`, ADR 0012) and inline styles, which Mermaid needs to lay diagrams out (`style-src 'self' 'unsafe-inline'`, ADR 0016). `open_document()` also records the file in the recent files. ADR 0008 adds `list_recent_files()`, which returns the recently opened files as absolute paths, newest first (10 at most), and `open_recent_file(path)`, which reopens one of them like `open_document` and returns `{ path, fileName, content, html }` or the error `{ kind, fileName, path }`. It reads only a path of the list (any other is `NotFound`), and removes a file that no longer exists. The list lives in `settings.json` in the app config folder (`{ "version": 1, "recent_files": [...] }`). ADR 0010 adds `follow_link(href)`, called for every link clicked in the preview except anchors, which the view scrolls to itself: the backend classifies `href` again; an `http`, `https` or `mailto` URL opens in the system's default program through `tauri-plugin-opener` (registered without its link script, driven from Rust only by `OpenerPlugin`, an adapter of the `ExternalOpener` port) and gives `{ kind: "external" }`; a relative `.md` or `.markdown` file, resolved from the folder of the document the link was clicked in, opens like `open_document` (in a tab since ADR 0014) and gives `{ kind: "document", document: { path, fileName, content, html } }`; anything else gives `{ kind: "ignored" }`. A file that cannot be read gives the error `{ kind, fileName, path }` and leaves the displayed document unchanged. ADR 0011 adds `get_theme()`, which returns the theme the reader chose, `"light"`, `"dark"` or `"system"` (the default), and `set_theme(choice)`, which keeps it in `settings.json` (`"theme"`, optional, still version 1) with the recent files unchanged; an unknown value is refused with an error and saves nothing. ADR 0012 adds no command: the `html` of every open payload has its local images inlined as `data:` URLs, read by Rust relative to the document's folder, and a placeholder for an image that cannot be shown. ADR 0014 shows every open document in a tab of the one window: each open payload carries the document's tab `id` (`{ id, path, fileName, content, html }`, a number given by the backend, never reused), and `open_document`, `open_recent_file` and `follow_link` open the file in a new tab, or give the `id` of its tab, with the document it holds, when the file is already open; files are compared by canonical path. `follow_link(id, href)` resolves a relative link from the document `id` (a relative link of an unknown `id` is ignored), `show_document(id)` displays an open document and sets the window title to its name, and `close_document(id)` (#92) closes one and sets the window title for the document now displayed: the right-hand neighbour of the displayed tab closed, else the left-hand one, the same one when another tab closed, the app name once none is left; an unknown `id` is ignored. The UI applies the same neighbour rule to the tabs it holds, so the command returns nothing, like `show_document`.A launch of MdFlip opens a file too (#12): the first argument with a Markdown extension (`md`, `markdown`, any case), the others ignored, a relative path resolved against the launch's working directory. The first launch reads its own arguments at setup; a later one is handed over by `tauri-plugin-single-instance` (registered first, from Rust only) to the running process, which opens its file and brings the `main` window to the front (unminimize, show, focus), while the later process exits. The file opens like `open_document` (a tab, or the tab of a file already open, recorded in the recent files, window title). `watch_launches(onLaunch)` sends each launch through the Tauri channel `onLaunch`, as `{ status: "opened", document: { id, path, fileName, content, html } }` or `{ status: "failed", error: { kind, fileName, path } }`; a launch made before the UI subscribes, the first one always, is kept and sent on subscription, and a new subscription replaces the previous one. ADR 0018 adds `save_document(id, content)` (#10): it writes `content`, the text edited in the tab `id`, to the file the session holds for that tab (the webview never sends a path), which then keeps it as the tab's saved text, and returns nothing; the file is replaced through a temporary file renamed over it. It fails with `{ kind: "CannotWrite", fileName }` when the file is read-only or cannot be written, or `{ kind: "NotFound", fileName: "" }` for an unknown `id`, and the tab then keeps the text it had. Every new command, plugin, permission or CSP source is a sizing decision (`CLAUDE.md`).

Delivered so far: `domain` has `Document` (with its saved text: `has_changes`, `mark_saved`), `DocumentError`, `MARKDOWN_FILTER`, the `window_title` rule, the tab rules `OpenDocuments` and `DocumentId`, the launch rule `launch_file`, `RecentFiles`, `Settings`, `ThemeChoice`, the link rules `LinkTarget` and `resolve_link`, and the image rules `ImageSource`, `resolve_image`, `image_mime`, `data_url` and `MAX_IMAGE_BYTES`; `application` has the `Session` (documents open in tabs, the one displayed), the use cases `OpenDocument`, `OpenFromLaunch`, `ShowDocument`, `CloseDocument`, `SaveDocument`, `ListRecentFiles`, `RecordRecentFile`, `OpenRecentFile`, `RenderPreview`, `FollowLink`, `GetTheme` and `ChooseTheme`, and the ports `FileStore` (with the canonical path of a file, and `write`), `FilePicker`, `SettingsStore`, `MarkdownRenderer` (with `RenderedHtml` and `PreviewImage`), `ImageStore` and `ExternalOpener`; `infrastructure` has `StdFileStore` (writing through a temporary file renamed over the file), `StdImageStore`, `JsonSettingsStore` and `ComrakRenderer` (headings with prefixed ids, images shown as `RenderPreview` decides, GFM tables, task lists, strikethrough and autolinks, fenced code highlighted with `hl-` classes when `syntect` knows its language, plain otherwise, its grammars warmed up by `warm_up_highlighting` on a background thread at startup); `ui/src/core` has the document screen rules (`afterOpen`, `errorMessage`), the recent files rules (`toRecentFiles`, `afterRecentOpen`) and the link rules (`anchorTarget`, `afterFollow`), the launch rules (`toLaunchResult`, `afterLaunch`) and the view header rules (`headerFileName`, `menuFocusAfter`) and the theme rules (`toThemeChoice`, `themeAttribute`, `themeLabel`) and the tab rules (`showsTabs`, `afterShow`, `afterClose`, `adjacentTab`, `shortcutStep`, `closeShortcut`, `tabLabels`, reading positions) and the editor buffer (`EditorBuffer`, `lazyEditorBuffer`) and the saving rules (`afterEdit`, `isDirty`, `pendingSave`, `afterSave`, `saveShortcut`, `saveErrorMessage`, `toSaveError`, `unsavedLabel`), `ui/src/gateways` the `DocumentGateway` over the ten commands (`watch_launches` through a Tauri `Channel`), and `ui/src/views` the view header with the file name, or the tabs from two open documents on (each with a close button, a middle click or Ctrl+W closing one; a `•` after the file name, or in place of a tab's close button, for unsaved changes, and Ctrl+S saving the displayed tab), and the More options menu (Open…, Recent files, Theme), the reading column, the "No file is open" title of the empty state, the preview of the opened document with its links, typography and code colours (`preview.css`), the source editor (`Editor.svelte`, ADR 0017: CodeMirror imported on demand from `codemirror.ts`, Markdown highlighting as classes coloured by `editor.css`, undo and redo, line numbers; shown by the mode switch of #27, mounted alone on `ui/editor-harness.html` for the `@ui` steps until then, with the header's file name, the error banner and Ctrl+S when the step opened a document in the mocked backend), and the light and dark theme tokens of `docs/style-guide.md` (`theme.css`, the dark values under `prefers-color-scheme: dark`, so the UI follows the system appearance live, unless the reader chose a theme: then `data-theme` on the root element wins).

Enforcement: `cargo xtask arch` (Rust crates, including `app`), `dependency-cruiser` (`.dependency-cruiser.cjs`, UI). Mermaid renders in the webview (ADR 0016): the backend emits `<pre class="mermaid">` blocks holding the escaped source, and the view turns them into diagrams (`ui/src/core/diagrams.ts` draws, `ui/src/views/diagrams.ts` imports `mermaid` and touches the DOM); syntax errors are caught there.

## Acceptance tests and 100 % coverage

### From issues to feature files

1. The issues are the source of truth for the Gherkin.
2. When work on a story starts, `cargo xtask features sync 12` copies the ` ```gherkin ` block of issue #12 to `features/<epic>/12-<slug>.feature`, tagged `@issue-12 @P0`.
3. The developer adds a layer tag to each scenario, or one for the whole feature: `@core`, `@ui`, `@e2e` or `@manual`. Tags stay in the repository and never go into the issue.
4. `cargo xtask features check` compares each feature file with its issue, ignoring tags and comments. Any difference fails CI: fix the issue or the file, never one without the other.
5. A feature file enters the repository in the pull request that implements its story, so everything in `features/` must pass.

### Layers of execution

| Tag | Runner | What it tests | Report |
| --- | --- | --- | --- |
| `@core` | `cucumber` (Rust) on the application layer, in-memory adapters, real renderer | Rules and observable results: content, errors, dirty state, rendered HTML | `target/acceptance/core.json` |
| `@ui` | `playwright-bdd` on the Vite UI in Chromium and WebKit, Tauri IPC mocked | What the user sees and does in the window | `target/acceptance/ui.json` |
| `@e2e` | `@cucumber/cucumber` driving WebdriverIO + `tauri-driver` on the release build, Linux under `xvfb` (`tests/e2e/`) | Real integration with the system: native window, process exit | `target/acceptance/e2e.json` |
| `@manual` | [Release checklist](release-checklist.md) | System results no test can observe. Only allowed in `features/packaging/` | — |

Pick the lowest layer that can observe the `Then`. Steps are written as domain sentences and reused across stories.

### The gate

- Each runner fails on undefined, pending or skipped steps.
- `cargo xtask acceptance report` reads the runners' Cucumber JSON reports and checks that every scenario of `features/` (each `Examples` row counted) ran in the runner of its layer and passed. It writes a per-story summary to the job summary. The `acceptance-gate` job is required to merge.

### Unit tests

Domain and use cases are developed test-first (`cargo nextest`, `vitest`). Line coverage must stay at 90 % or more on `domain`, `application` and `ui/src/core`; this complements the 100 % acceptance rule.

## Performance and lightness

Each budget is measured in CI; exceeding it blocks the pull request.

| Measure | Budget | Measured by |
| --- | --- | --- |
| Windows and Linux installer size | < 10 MB | `tauri build` artifacts, `build` CI job |
| JS loaded at startup (without Mermaid and the editor) | < 150 kB gzip | `size-limit` on the entry chunk of the Vite build, `ui/dist/assets/index-*.js`, the only script `index.html` loads (ADR 0016; about 24 kB when measured for #24) |
| Open a 1,000-line file until the preview shows | < 500 ms | timed `@e2e` test |
| Rust rendering of a 5,000-line file | < 20 ms | `criterion` benchmark of `ComrakRenderer` on prose, without images or code blocks (`cargo bench -p mdflip-infrastructure --bench render`, "render 5,000 lines"; about 8 ms when measured for #18 and #20) |
| Rust rendering of a 5,000-line file with 2,000 lines of highlighted code | < 300 ms | the same benchmark, "render 5,000 lines with 2,000 lines of code" (Rust code, grammars loaded; decision #100, ADR 0015; about 160 ms when measured for #20) |
| Preview ⇄ edit toggle | < 100 ms | timed `@ui` test |
| Typing latency on 5,000 lines | < 16 ms | `@ui` test with the browser Performance API: `keydown` to the change applied and laid out, median of 12 keystrokes, on a document of ordinary blocks (ADR 0017; 3 to 13 ms when measured for #28) |

How: system webview instead of a bundled Chromium; Mermaid imported only when a document has a `mermaid` block (its lazy chunks are not budgeted: the first diagram of a session loads about 650 kB gzip, mostly Mermaid's core and the ELK layout) and CodeMirror only on the first switch to edit mode; `syntect` loaded from precompiled dumps in a background thread; rendered HTML cached while the text is unchanged; first document rendered before the window first paints; release profile with LTO, one codegen unit, `opt-level = "s"`, stripped symbols. Known limit: WebView2 runs its own processes, so idle memory on Windows is a few tens to a hundred MB.

## Git flow

| Branch | From | Into | Merge | Use |
| --- | --- | --- | --- | --- |
| `main` | — | — | — | Released versions, tagged `vX.Y.Z` |
| `develop` | `main` | `release/*` | — | Integration, default branch |
| `feature/<issue>-<slug>` | `develop` | `develop` | squash | One story or tech task |
| `release/<x.y.z>` | `develop` | `main`, then `develop` | merge commit | Freeze, `@manual` checks, version, changelog |
| `hotfix/<x.y.z>` | `main` | `main`, then `develop` | merge commit | Urgent fix of a release |

Conventional Commits with the work item first in the description (`feat(files): #9 open a markdown file from disk`) and a `Refs: #9` trailer on every commit, one story per PR with `Closes #N` (checked by `cargo xtask trace check`), SemVer (`0.x` until the MVP milestone closes). Branches created by Claude sessions are named `claude/...` and are treated as `feature/*`.

## CI/CD (GitHub Actions)

`ci.yml` runs on pull requests to `develop` and `main` and on pushes to them:

| Job | Contents |
| --- | --- |
| `conventions` | PR title (Conventional Commits), branch name (git flow) |
| `rust-lint` | `cargo fmt --check`, `clippy -D warnings` (pedantic), `cargo xtask arch` (installs WebKitGTK, which `app` links) |
| `ui-lint` | ESLint, Prettier, svelte-check, dependency-cruiser, build, startup bundle budget |
| `unit` | `cargo nextest`, Rust coverage of domain and application, `vitest --coverage` |
| `features-check` | `cargo xtask features check` against the issues |
| `acceptance-core` | `@core` scenarios |
| `acceptance-ui` | `@ui` scenarios, Chromium and WebKit |
| `e2e` | Release build of the app, then the `@e2e` scenarios (Linux, `xvfb`, `tauri-driver`) |
| `build` | Installers on Linux (`.deb`) and Windows (`.msi`), installer size budget |
| `audit` | `cargo deny` (advisories, bans, sources), `pnpm audit` |
| `traceability` | Branch, PR title and body, every commit name the work item (`cargo xtask trace check`) |
| `docs` | Generated documentation blocks up to date, mapped code changed with its document (`cargo xtask docs check`) |
| `acceptance-gate` | Merges the reports, enforces 100 % |

`release.yml` runs on the `vX.Y.Z` tags (ADR 0008): it checks that the tagged commit is on `main` and that the tag matches the workspace version, builds the `.deb` on Linux and the `.msi` on Windows with the installer size budget, checks that the `.msi` carries the pinned upgrade code, and attaches them to a draft GitHub Release (a rerun never touches a published release). The owner runs the `@manual` scenarios of [release-checklist.md](release-checklist.md) on the draft, then publishes it. Installers are unsigned and there is no auto-update.

Still to come: `perf` (benchmarks and timings: it will run the `ComrakRenderer` benchmark, which exists, and the first timed `@e2e` test).

`features-sync.yml` runs daily and when an issue is edited, and opens or updates an issue when a delivered story's Gherkin no longer matches its feature file.

The agent workflows (`harness.yml`, `agent-*.yml`, `merge-gate.yml`, `digest.yml`, `docs-audit.yml`) are described in [harness.md](harness.md). `harness.yml` also runs on every push to `develop`, to send agent pull requests that conflict with it to a fix run. Its hourly run also assigns the owner whatever waits on them. Review threads are resolved by the fix runs and the merge gate, through the GraphQL API with `GITHUB_TOKEN`, except a reviewer question that waits on the owner. The merge gate also pushes a merge of `develop` into a pull request that is behind it, with `AGENTS_PUSH_TOKEN`. The developer workflows push agent branches with `AGENTS_PUSH_TOKEN`, as the Technical notes explain. A fix run that finds nothing to fix in the code re-runs the failed CI jobs once, which needs `actions: write`.

## Technical notes

Durable knowledge found during development or review: constraints, traps, reasons for non-obvious choices. One short paragraph each, with the issue that found it.

- GitHub Actions events created with `GITHUB_TOKEN` start no workflow, except `repository_dispatch` and `workflow_dispatch`. The harness chains its workflows with `repository_dispatch`, and pushes and opens pull requests with the Claude GitHub App token so that CI runs on them (#39). That app may not create or change workflow files, so branches are pushed with the owner's `AGENTS_PUSH_TOKEN` (#45). claude-code-action revokes its app token when it ends, so `agent-open-pr.yml` asks for a fresh one through the same OIDC exchange to open the pull request (#51). `actions/checkout` keeps the `GITHUB_TOKEN` as an `http.https://github.com/.extraheader` header, which git sends instead of the token in a push URL, so those pushes reset it with `git -c http.https://github.com/.extraheader= push` (#47).
- Run the `@e2e` suite inside `dbus-run-session`: without a session bus, the webview waits about 30 s for the desktop portal at every launch of the app (#8).
- Under `xvfb` there is no window manager, so WebDriver cannot close the native window like a user. `tests/e2e/support/x11.py` reads window titles and sends `WM_DELETE_WINDOW` through libX11 (`ctypes`, 64-bit layouts); the `xdotool` packaged by Ubuntu cannot send that message. `tauri-driver` launches `support/run-app.sh`, which records the app's stderr and exit code in `target/e2e-run/` (#8).
- Linux installers are `.deb` only: a Tauri AppImage bundles WebKitGTK and cannot meet the 10 MB budget (#8).
- The `.deb` package is named `md-flip` (Tauri derives it from `productName` in kebab case), so it is removed with `apt remove md-flip`; it installs `/usr/bin/mdflip` and the menu entry `/usr/share/applications/MdFlip.desktop` (category `Office`). The MSI upgrade code is pinned in `tauri.conf.json` to the value Tauri derives from the product name: changing it would install a second MdFlip beside the first instead of upgrading it (#35).
- `.md` and `.markdown` are associated with MdFlip through `bundle.fileAssociations` (ADR 0015). Tauri has no icon for an association: Windows draws the MdFlip icon for a ProgId without `DefaultIcon`, so the icon shows once MdFlip is the default app. On Linux the `.deb` installs no icon for `text/markdown`: the MIME database has one icon per type whatever the default app, and the icon must follow the user's choice of default app only, so Markdown files keep the theme's icon (#36).
- `rust-version` is 1.88: Tauri pulls in `time` and `quick-xml` (through `plist`), whose patched releases need it, and the MSRV-aware resolver would otherwise keep versions with advisories (#8).
- A debug build of `app` loads the Vite dev server (`devUrl`); only `pnpm tauri build` enables `tauri/custom-protocol` and embeds `ui/dist`. The e2e suite therefore runs on the release build (#8).
- `JsonSettingsStore` loads the file again at every use case, so the app keeps no copy of the settings in memory; the `SettingsState` lock in `app` makes each load-change-save atomic between commands. An open records its file while it still holds the session lock (lock order: session, then settings), so the newest recent file is always the displayed document. `open_recent_file` takes a path from the webview, so `OpenRecentFile` reads only paths already in the list (#16).
- The preview injects backend HTML with `{@html}`: only the `html` field of the open payload, which `ComrakRenderer` sanitized with `ammonia`. `comrak` already drops raw HTML (its `unsafe` option is off), `ammonia` removes scripts, `on*` attributes and `javascript:` links from what is left, and the CSP forbids inline scripts: three barriers. Inline styles are allowed since #24 (ADR 0016), for Mermaid; the preview HTML still carries none, because `ammonia` strips `style` and `<style>`. The `@ui` mock backend therefore returns the HTML the real renderer gives, written by hand in the steps (#18).
- `tauri-plugin-opener` injects by default a script that sends some link clicks (`target="_blank"`, Ctrl or Shift held) to its own `open_url` command. MdFlip builds it with `open_js_links_on_click(false)`: the webview holds no opener permission and every link goes through `follow_link`. `comrak`'s `header_id_prefix` would add an empty `<a class="anchor">` in each heading, so heading ids come from a heading adapter (`HeadingIds`) instead (#22).
- A task item is the only `<input>` that reaches the preview: `ammonia` keeps `checked` and always sets `type="checkbox"` and `disabled`, so it cannot be another kind of input or be ticked. Author CSS beats the `align` attribute of table cells, so `preview.css` left-aligns only the cells without one. A bare `www.` autolink gets the `http://` scheme from comrak; quotes in it are escaped in the URL (#19).
- The preview's typography lives in the global stylesheet `ui/src/views/preview.css`, every rule under `.preview`: Svelte scopes a component's `<style>` to the elements it renders itself, and the document's HTML comes from `{@html}`, so scoped rules never reach it. Vite emits all styles as a CSS file, never as `style` attributes (the CSP blocked them until ADR 0016). The `@ui` typography checks read computed styles; WebKit reports `font-family` without the quotes around family names and Chromium with them, so the steps accept both (#32).
- A synchronous Tauri command runs on the main thread, where the blocking native dialog would deadlock the event loop: `open_document` is `async` so that it runs on a worker thread. `@ui` tests mock the backend by installing `window.__TAURI_INTERNALS__` before the page loads (`tests/acceptance-ui/support/mock-backend.ts`), so the real gateway code runs (#9).
- The theme follows the system through the webview's `prefers-color-scheme`, in CSS only: no Rust, no IPC command, no listener. WebView2 reports the Windows app mode; WebKitGTK reports the GTK dark preference, which most desktops set with their dark style. Both update the media query while the app runs. Playwright emulates it with `page.emulateMedia({ colorScheme })` (#33). A chosen theme sets `data-theme` on the root element: the media block applies only under `:root:not([data-theme="light"])`, and `:root[data-theme="dark"]` repeats the same dark values, because a rule cannot be shared between a media query and a plain selector. The `@ui` step "MdFlip uses the dark theme" compares the two blocks (#34).
- Vitest returns an empty string for a `.css?raw` import unless its `css` option includes the file, and `vite.config.ts` is a quality gate config: checks on `theme.css` run in the `@ui` steps, which read the parsed rules from `document.styleSheets` (#34).
- Images (#21, ADR 0012): `ComrakRenderer` parses to the `comrak` AST, asks `RenderPreview` how to show each image node, then formats with a `create_formatter!` formatter that writes the `data:` URL itself (`comrak`'s `dangerous_url` would drop `data:image/svg+xml`) or a `<span class="image-placeholder">` with the alt text as plain text. `ammonia` checks URL schemes before it calls its `attribute_filter`, so `data` is added as a scheme and the filter removes it from every attribute but `img src`. A `data:` URL written in the Markdown never reaches the filter: `ImageSource` classifies it as unsupported, a placeholder. Only the document's folder and its subfolders are read (`../logo.png` is a placeholder), lexically: a symbolic link inside the folder is followed. Opening time grows with the local images, 10 MiB each at most, and their base64 goes through `ammonia` and the IPC payload.
- Each tab keeps its reading position in the view, not in the backend: there is one preview, and one scrolling document area, so `App.svelte` saves the area's `scrollTop` when it displays another tab and restores it after the next render (`tick`). Files are compared by `std::fs::canonicalize`, which on Windows gives a verbatim `\\?\C:\...` path: it is only a key, never shown. Ctrl+Tab is caught on the window and prevented, so the webview does not move the focus (#91). A tab is a `presentation` wrapper holding the `tab` button and its close button, since a button cannot hold another; the close button is transparent, not hidden, when not shown, so a pointer can reach it on hover, and is out of the Tab order (Ctrl+W closes from the keyboard). The middle button's `mousedown` is prevented so that it does not start autoscroll (#92).
- CodeMirror's `markdown()` bundles the HTML, CSS and JavaScript languages for raw HTML, which takes the editor chunk from 105 to 179 kB gzip: the editor uses `markdownLanguage` alone. The Markdown parser reparses a whole paragraph at each change, so one paragraph of 5,000 lines costs about 20 ms a keystroke; the latency budget is measured on headings, paragraphs, lists and code blocks. A typed character first reaches the DOM through the browser, and CodeMirror reads it back from a `MutationObserver`, so the latency step times the editor's own change (the harness records it), not the DOM mutation. CodeMirror's base theme comes in constructable stylesheets, which follow the document's stylesheets in the cascade, so each rule of `editor.css` has one class more than the rule it overrides. `size-limit` budgets only the entry chunk (`ui/dist/assets/index-*.js`), so the editor chunk stays outside the budget once #27 imports it on demand (#28).
- Launches (#12, ADR 0014): on Linux `tauri-plugin-single-instance` talks over the D-Bus session bus (name `<identifier>.SingleInstance`), so the `@e2e` suite needs `dbus-run-session`, and its callback runs on a D-Bus thread, not the main one: it opens the file there and only then focuses the window. A launch handed over while the app is still in its setup, before the settings exist, is dropped with a log line. Under `xvfb` there is no window manager, so GTK focuses the window with `XSetInputFocus`; `x11.py blur` and `x11.py focused` check that a second launch brings it to the front. The e2e `App.stop()` waits for the app process to end: while it lives it holds the single-instance name, and the next scenario's launch would hand over to it and exit. The `@ui` mock backend implements `transformCallback` so that the real `Channel` of the gateway runs.
- Code highlighting (#20, ADR 0015): MdFlip writes its own comrak `SyntaxHighlighterAdapter` over `syntect` instead of comrak's `SyntectAdapter`, which would wrap an unknown language in `Plain Text` spans, guess a language from a block's first line and add a class to `pre`. ammonia panics when `allowed_classes` and a `class` tag attribute are both set, so `class` is allowed on `span` and `code` and the one `attribute_filter` keeps only `image-placeholder`, `hl-*` (letters, digits, `-`, `_`) and `language-*`. Syntect scopes give several classes per token (`hl-storage hl-type hl-function hl-rust`); `preview.css` colours by the first atom (`hl-keyword` but not `hl-operator`, `hl-storage`, `hl-string`, `hl-entity`, `hl-support`, `hl-constant`, `hl-comment`) and never by `hl-function`, which `meta.function` spans put around a whole function. `SyntaxSet::load_defaults_newlines` takes under a millisecond: syntect compiles each grammar's regexes lazily, on its first block, so the warm-up at startup mostly saves the dump decoding.
- Mermaid (#24, ADR 0016): Mermaid lays a diagram out in the page before it returns the SVG, with `style` attributes and a `<style>` element, and measures its text there; under `style-src 'self'` the geometry came out wrong (flowchart and class diagrams a third too tall) with hundreds of CSP reports, which the `@ui` run on the Vite dev server, served without the CSP, does not show. A check on `ui/dist` served with the CSP of `tauri.conf.json` (Chromium and WebKit) gives the same `viewBox` as without a CSP and no violation. The SVG is put inside its `pre` (marked `data-drawn`) rather than replacing it, because Svelte's `{@html}` removes the nodes it inserted when the document changes. `mermaid.render` uses shared state in the page, so the drawer runs one render at a time, one document after the other, and skips a block that left the page. Mermaid's `aria-roledescription` of a class diagram is `classDiagram`, of a state diagram `stateDiagram`. `size-limit` with a `*.js` glob sums the lazy chunks too (1.56 MB for #24), so the startup budget names the entry chunk.
- Saving (#10, decision #117, ADR 0018): a rename over the file needs write access to its folder, not to the file, so a read-only file in a writable folder would be replaced. `StdFileStore::write` therefore opens the file for writing first, without truncating it, which asks the system whether this user may write it, and also refuses read-only permissions, which root may otherwise open for writing; the handle is closed before the rename, which Windows needs. `EditorBuffer.text` copies the whole document, so a view that feeds every change to `afterEdit` (the editor harness, and #27) reads the text at each keystroke; the latency budget is measured on the editor alone. Until #27, no edit reaches the window's screen, so Ctrl+S in the window finds nothing to save.
- A `@ui` step that needs the mocked backend must request the `backend` fixture: it is installed only when a step of the scenario asks for it, and without it every IPC call fails, which the theme gateway silently reads as System (#34).

## Generated reference

Rebuilt from the code by `cargo xtask docs generate`; the `docs` CI job fails when it is stale. Do not edit by hand.

### Crates

<!-- generated:crates -->
| Path | Crate | Internal dependencies | Description |
| --- | --- | --- | --- |
| `crates/domain` | `mdflip-domain` | none | MdFlip domain: entities, value objects and business rules. Depends on nothing but std. |
| `crates/application` | `mdflip-application` | `mdflip-domain` | MdFlip application layer: use cases and the ports (traits) they need. |
| `crates/infrastructure` | `mdflip-infrastructure` | `mdflip-application`, `mdflip-domain` | MdFlip infrastructure layer: adapters implementing the application ports. |
| `app` | `mdflip` | `mdflip-application`, `mdflip-domain`, `mdflip-infrastructure` | MdFlip desktop app: composition root, IPC commands and Tauri wiring. |
| `tests/acceptance-core` | `acceptance-core` | `mdflip-application`, `mdflip-domain`, `mdflip-infrastructure`, `xtask` | Acceptance tests of the @core scenarios in features/, run by cucumber against the application layer. |
| `xtask` | `xtask` | none | MdFlip project tooling: feature files, acceptance gate, architecture rules and the automated development harness. |
<!-- /generated:crates -->

### Feature files

<!-- generated:features -->
| Issue | Feature | Scenarios | Layers |
| --- | --- | --- | --- |
| #28 | Edit text with Markdown syntax highlighting | 4 | @ui |
| #10 | Save changes to a file | 3 | @ui |
| #12 | Open a Markdown file from the system | 5 | @core @ui @e2e |
| #16 | Reopen a recent file | 3 | @core @ui |
| #9 | Open a Markdown file from disk | 4 | @core @ui |
| #91 | Read several documents in tabs | 6 | @core @ui |
| #92 | Close a tab | 4 | @ui |
| #24 | Render Mermaid diagrams in preview | 2 | @ui |
| #35 | Install MdFlip on my system | 2 | @manual |
| #36 | Associate .md files with MdFlip | 2 | @manual |
| #37 | Set up the repository foundation and CI | 3 | @core |
| #39 | Set up the automated development harness | 7 | @core |
| #8 | Bootstrap the desktop app with an empty window | 2 | @e2e |
| #18 | Render a Markdown file on open | 4 | @core @ui |
| #19 | Render GitHub Flavored Markdown extensions | 3 | @core @ui |
| #20 | Highlight code blocks in preview | 3 | @core @ui |
| #21 | Display images with relative paths | 3 | @core |
| #22 | Follow links in a document | 4 | @core @ui |
| #32 | Read in a clean, elegant layout | 5 | @ui |
| #33 | Follow the system light or dark theme | 2 | @ui |
| #34 | Choose the theme manually | 2 | @ui |
<!-- /generated:features -->
