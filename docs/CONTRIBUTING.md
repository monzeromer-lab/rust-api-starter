# Contributing

## How to contribute

1. Open an issue describing the change you want to make. For bug fixes, a minimal reproduction is enormously helpful.
2. Fork, branch from `main`, keep commits small and focused.
3. Run `cargo fmt --all`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace` before pushing.
4. Open a PR. CI must be green.

## What's in scope

- Bug fixes.
- Documentation improvements, including translations.
- Additional language support (new `.ftl` files under `locales/<lang>/`).
- Deployment recipes for platforms not yet covered.
- Incremental improvements to the reference domains.

## What's out of scope (for now)

- Additional database backends (v3.0 target).
- WebSocket / SSE support (v3.0 target).
- GraphQL layer (v3.0 target).
- File-upload infrastructure (v2.1 target).
- Translations of developer documentation (English only by design).

Before writing a large change, check the roadmap in [CHANGELOG.md](../CHANGELOG.md) or open an issue for alignment.

## Code style

- `cargo fmt` is the source of truth. No manual disagreements.
- Clippy warnings are errors in CI.
- Public items have rustdoc; prefer one-line summaries + a short explanation only when needed.
- Comments explain _why_, not _what_. Well-named identifiers carry the _what_.

## Commit messages

No rigid format, but prefer:

- Short imperative subject (`add orders repository`).
- Body explaining the _why_ when non-obvious.
- Reference issues with `Fixes #123` or `Refs #456`.

## PR review

A maintainer will request changes or merge within a few days for small PRs. For larger changes, expect multiple rounds of feedback focused on architecture — this template's value is the clarity of its structure, so changes that blur crate boundaries or skip the three-layer pattern will be pushed back on.

## Translations

We welcome translations for any locale with a maintainer willing to review them. Add `locales/<lang>/` files and the locale tag to `SUPPORTED_LOCALES` in `.env.example`, then open a PR. See [I18N_GUIDE.md](I18N_GUIDE.md).

## Security issues

Do not file security issues publicly. See [SECURITY.md](SECURITY.md) for the disclosure process.
