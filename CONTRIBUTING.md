# Contributing

Use [Conventional Commits](https://www.conventionalcommits.org/) for both commit messages and pull request titles. Start with `type`, an optional `(scope)`, an optional `!` for a breaking change, a colon and space, and a nonempty subject: `type(scope)!: subject`. The allowed types are `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`, and `test`; headers are limited to 100 characters. Describe the motivation and scope in the body when useful.

Examples:

- `feat(viewer): add image rotation`
- `fix!: change the settings format`

Pull requests check titles, every commit message, and code; pushes to `master` check commit messages and code again. Warnings fail every check. Include validation notes and screenshots or GIFs for UI changes; reference the relevant OpenSpec change when applicable.

Please follow our [Code of Conduct](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md).

## Local lint checks

Install the existing Node dependencies with `npm ci --ignore-scripts`, then run:

```sh
uvx ruff@0.17.8 check .
uvx ruff@0.17.8 format --check .
npx --yes @biomejs/biome@2.6.12 ci --error-on-warnings .
npx --no-install tsc --noEmit
uvx --from actionlint-py==1.7.12.25 actionlint
cargo fmt --all -- --check
cargo clippy --locked --all-targets --target x86_64-apple-darwin -- -D warnings
(cd src-tauri && cargo fmt --all -- --check)
(cd src-tauri && cargo clippy --locked --all-targets -- -D warnings)
```

To format locally, run `uvx ruff@0.17.8 format .`, `npx --yes @biomejs/biome@2.6.12 format --write .`, and `(cd src-tauri && cargo fmt --all)`.

Clippy requires the platform dependencies needed to compile Tauri, and `rustup target add x86_64-apple-darwin` for the legacy macOS crate at the root. Optionally run `lefthook install` to run the same checks at commit time (filtered by the staged files) and before pushing.
