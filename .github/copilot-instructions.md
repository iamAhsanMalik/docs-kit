Follow all Rust, Dioxus 0.8, CSS `@layer dx-kit.*` isolation, composite modularity, and WCAG 2.1 AA standards defined in `AGENTS.md` at the repository root.

Non-negotiables:
- Never use `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, `Box::leak`, `Vec::leak`, or `document::eval` in production code.
- Keep new or refactored `.rs` files <= 350 lines (or add `// ALLOW_LARGE_FILE: <reason>` in the top 10 lines).
- Preserve expanded, collapsed (icon-only), and mobile sidebar/popover ergonomics.
- Run `./scripts/pre-pr.sh` before opening any pull request and use Conventional Commits.
