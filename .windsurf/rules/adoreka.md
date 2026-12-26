# Windsurf Rules (`docs-kit`)

Follow [`AGENTS.md`](../../AGENTS.md) as the single source of truth.

- Preserve `@layer dx-kit.*` CSS isolation and expanded/collapsed/mobile sidebar ergonomics.
- Keep new or refactored `.rs` files <= 350 lines (or add `// ALLOW_LARGE_FILE: <reason>`).
- Zero `unsafe`, zero `.unwrap()`/`.expect()`/`panic!()`, zero `Box::leak`/`Vec::leak`, zero `document::eval`.
- Run `./scripts/pre-pr.sh` before every PR and use Conventional Commits.
