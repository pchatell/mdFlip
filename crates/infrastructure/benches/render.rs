//! Budgets (`docs/architecture.md`, "Performance and lightness"):
//! - rendering a 5,000-line prose file takes less than 20 ms;
//! - rendering a 5,000-line file of which 2,000 lines are highlighted Rust
//!   code takes less than 300 ms (decision #100, ADR 0015).
//!
//! `cargo bench -p mdflip-infrastructure --bench render`.

use criterion::{Criterion, criterion_group, criterion_main};
use mdflip_application::{MarkdownRenderer as _, PreviewImage};
use mdflip_infrastructure::{ComrakRenderer, warm_up_highlighting};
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

/// A 5,000-line document of 200 sections, each with 10 lines of Rust code in
/// a fenced block: 2,000 highlighted code lines.
fn document_with_code() -> String {
    let mut text = String::new();
    for n in 0..200 {
        let _ = write!(
            text,
            "# Section {n}\n\
             \n\
             Some *emphasis*, some **bold** and a [link](https://example.com/{n}).\n\
             \n\
             - first item\n\
             - second item with `code`\n\
             \n\
             > A quote.\n\
             \n\
             ```rust\n\
             /// Adds the section number.\n\
             pub fn section_{n}(values: &[u32]) -> Vec<u32> {{\n\
             \x20   let offset: u32 = {n};\n\
             \x20   let mut out = Vec::with_capacity(values.len());\n\
             \x20   for value in values {{\n\
             \x20       out.push(value + offset); // \"shifted\"\n\
             \x20   }}\n\
             \x20   assert!(out.len() == values.len());\n\
             \x20   out\n\
             }}\n\
             ```\n\
             \n\
             Some closing text for the section.\n\
             continued on a second line.\n\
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

fn render_5000_lines_with_code(c: &mut Criterion) {
    let text = document_with_code();
    assert_eq!(text.lines().count(), 5_000);
    let code_lines = text
        .split("```")
        .skip(1)
        .step_by(2)
        .map(|block| block.lines().count() - 1)
        .sum::<usize>();
    assert_eq!(code_lines, 2_000);
    // The grammars are already loaded, as the app does at startup.
    warm_up_highlighting();
    c.bench_function("render 5,000 lines with 2,000 lines of code", |b| {
        b.iter(|| ComrakRenderer.render(black_box(&text), &|_| PreviewImage::Remote));
    });
}

criterion_group!(benches, render_5000_lines, render_5000_lines_with_code);
criterion_main!(benches);
