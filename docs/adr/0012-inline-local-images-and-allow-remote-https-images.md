# 12. Inline local images in Rust and allow remote HTTPS images

- Status: accepted
- Date: 2026-12-22
- Decision: #77
- Story: #21

## Context

Story #21 shows images referenced by a document: relative to the document's folder, a placeholder with the alt text when one is missing, and remote `https://` images. The CSP of ADR 0009 allowed `img-src 'self' data:` and `ammonia` used its default allow-list, so neither local nor remote images could load: a relative `src` resolves against the app origin, not the document's folder. The owner chose A1 + B1 in #77, over the Tauri asset protocol with a scoped capability (A2) or a `read_image` IPC command (A3), and over allowing `http:` (B2) or an opt-in setting (B3).

## Decision

- `RenderPreview` takes a second port, `ImageStore` (adapter `StdImageStore`, `std::fs`), and decides how each image of the document is shown (`PreviewImage`): an `http(s)` source is kept (`Remote`); a relative source is percent-decoded, resolved against the document's folder, and read and inlined as `data:<mime>;base64,...` (`Inline`); anything else is a `Placeholder`. The rules are in the domain: `ImageSource`, `resolve_image`, `image_mime`, `data_url`.
- Supported: png, jpg/jpeg, gif, webp, svg, bmp, by extension; 10 MiB per image at most (`MAX_IMAGE_BYTES`). A missing, unreadable, unsupported or over-size image, an absolute path, a path leaving the document's folder (`..`), and every scheme other than `http(s)` (`file:`, `data:`, `javascript:`…) become `<span class="image-placeholder">` showing the alt text as plain text; the rest of the document renders. Such sources are never read.
- `MarkdownRenderer::render` takes the decision for each `src` as a callback; `ComrakRenderer` applies it in a `comrak` formatter, before `ammonia`.
- `ammonia` runs with its default list plus the `data` scheme for `img src` only, and only for `data:image/...` (an `attribute_filter` removes it elsewhere), and the `image-placeholder` class on `span`.
- CSP: `img-src 'self' data: https:`. Nothing else changes: no new IPC command, capability or asset-protocol scope; the `open_document`, `open_recent_file` and `follow_link` payloads keep their shape. Base64 is written by hand: no new dependency.

## Consequences

- The webview never reads the disk. Opening time and the IPC payload grow with the size of the local images (bounded per image); the 5,000-line rendering budget, measured without images, is unchanged.
- Known limit: nothing caps the number of images or their total size. A document with many large local images is read synchronously on open and inlined whole into the IPC payload (base64 adds a third), so the open can stall and the payload reach hundreds of MB. A total budget per document, with placeholders once it is spent, is a change of the performance budget and of the shown behaviour: it needs its own story or decision.
- SVG is shown only through `<img>`, where its scripts never run.
- Remote hosts see the reader's IP address when a document with remote images is opened; `http:` images are blocked by the CSP and show nothing.
- An image in a parent folder (`../img/logo.png`) is a placeholder; widening this is a new decision.
- The check is lexical: a symbolic link inside the document's folder is followed.
