//! Budget: rendering a 5,000-line file takes less than 20 ms
//! (`docs/architecture.md`, "Performance and lightness").
//!
//! `cargo bench -p mdflip-infrastructure --bench render`.

use criterion::{Criterion, criterion_group, criterion_main};
use mdflip_application::{MarkdownRenderer as _, PreviewImage};
use mdflip_infrastructure::ComrakRenderer;
use std::fmt::Write as _;
use std::hint::black_box;

/// A 5,000-line document mixing the standard Markdown elements.
fn document() -> String {
    let mut text = String::new();
    for n in 0..500 {
        let _ = write!(
            text,
            "# Section {n}\n\
             \n\
             Some *emphasis*, some **bold** and a [link](https://example.com/{n}).\n\
             continued on a second line.\n\
             \n\
             - first item\n\
             - second item with `code`\n\
             \n\
             > A quote.\n\
             \n"
        );
    }
    text
}

fn render_5000_lines(c: &mut Criterion) {
    let text = document();
    assert_eq!(text.lines().count(), 5_000);
    c.bench_function("render 5,000 lines", |b| {
        b.iter(|| ComrakRenderer.render(black_box(&text), &|_| PreviewImage::Remote));
    });
}

criterion_group!(benches, render_5000_lines);
criterion_main!(benches);
