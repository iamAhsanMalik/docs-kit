# AI Agent & Engineering Standards (`docs-kit` / `dx-docs-kit`)

This file is the **single canonical source of truth** for every human contributor and AI coding agent (Claude Code, Cursor, GitHub Copilot, Gemini CLI, Windsurf, Codex, OpenCode, Zed) working on `dx-docs-kit`.

## 1. Architecture & Isolation Contract

1. **CSS Layer & Scope Isolation (`@layer dx-kit.*`):**
   - Never break or override `dx-docs-kit`'s layered CSS architecture (`kit-bridge.css`, `kit-extensions.css`, `@layer dx-kit.*`).
   - Host preview demos (headless or styled) must never bleed styles into the docs shell, and docs shell styles must never clobber component demos.
2. **Vertical-Slice & Composite Component Segregation:**
   - Keep shell primitives (`DocsShell`, `Sidebar`, `PackageSwitcher`, `PreviewWindow`, `DocHeader`, `PropsTable`, `CodeBlock`, etc.) modular in focused submodules under `src/` and `crates/`.
   - Never dump unrelated UI widgets or monolithic layouts into a single file.
3. **350-Line File Cap:**
   - Keep every new or refactored `.rs` file **≤ 350 lines**.
   - If a file genuinely requires more lines, document why at the top of the file with `// ALLOW_LARGE_FILE: <specific technical reason>` within the first 10 lines; otherwise split into composite submodules.
4. **Compact / Collapsed Sidebar & Responsive UX:**
   - Every navigation control (including package switchers and popovers) MUST work cleanly in both expanded and collapsed (`icon-only`) desktop sidebar states as well as mobile drawers, with zero text wrapping or clipped popovers.

## 2. Non-Negotiable Rust Standards

1. **Zero `unsafe`:** Never introduce `unsafe` blocks.
2. **Zero Panics & Zero Leaks in Production Code:** Never use `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`, `Box::leak`, or `Vec::leak` in library/render code (unit tests only).
3. **Zero `document::eval`:** Use typed `web-sys` APIs gated behind `#[cfg(target_arch = "wasm32")]`.
4. **Strict Formatting & Clippy:** Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
5. **Clippy Suppression Policy:** Every `#[allow(clippy::...)]` MUST have a single-line `//` rationale immediately above it.

## 3. Mandatory Pre-PR Gate & Commit Hygiene

- Run `./scripts/pre-pr.sh` before pushing or opening any PR (or install the git hook once via `git config core.hooksPath .githooks`).
- Use Conventional Commits (`feat(shell): ...`, `fix(sidebar): ...`, `chore(ci): ...`) and keep PRs focused on a single concern.
- Verify both Rust/WASM compilation and Playwright E2E/WCAG checks pass before merge.
