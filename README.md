# pmlang-lsp

A Language Server Protocol implementation for PMLang, providing editor intelligence for `.pmlang` files.

Built on [`tower-lsp-server`](https://github.com/tower-lsp-community/tower-lsp-server). Communicates over stdio, following the standard LSP lifecycle.

## Status

Early development. Currently implements document synchronization and diagnostics from the parser. Hover, completions, and embedded DSL support are planned.

## Part of

[Parsec](https://github.com/parseclab) — an open-source ecosystem for mathematical computation and visualization.

## License

MIT
