# Markdown for Mitos

Run `:markdown.headings` to jump to one of the first 200 headings in a saved workspace file. Use `mih` to select the section body and `mah` to include its heading. A section includes its subsections.

Run `:markdown.toc` to insert a linked outline above the current line. It uses simple lowercase anchors and numbers duplicates. These commands recognize `#` headings outside fenced code blocks. Headings with inline formatting can produce different anchors on different sites.

## Install

Check that `ms --health --summary` shows plugin API 0.4, then run

```fish
ms --install-plugin mitos-editor/markdown.ms
```

If you still use API 0.3, pin [v0.3.0](https://github.com/mitos-editor/markdown.ms/releases/tag/v0.3.0) in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml). If you still use API 0.2, pin [v0.1.0](https://github.com/mitos-editor/markdown.ms/releases/tag/v0.1.0).

In an open editor, run `:plugin-reload markdown`.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_markdown.wasm -o plugin.wasm
ms --package-plugin . markdown.tar.gz
```
