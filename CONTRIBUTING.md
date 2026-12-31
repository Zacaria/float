# Contributing

Use [Conventional Commits](https://www.conventionalcommits.org/) for both commit messages and pull request titles. Start with `type`, an optional `(scope)`, an optional `!` for a breaking change, a colon and space, and a nonempty subject: `type(scope)!: subject`. The allowed types are `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`, and `test`; headers are limited to 100 characters. Describe the motivation and scope in the body when useful.

Examples:

- `feat(viewer): add image rotation`
- `fix!: change the settings format`

Pull requests check titles, every commit message, and code. Include validation notes and screenshots or GIFs for UI changes; reference the relevant OpenSpec change when applicable.

Please follow our [Code of Conduct](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md).

## Local lint checks

Install the existing Node dependencies with `npm ci --ignore-scripts`, then run:

```sh
uvx ruff@0.17.8 check .
uvx ruff@0.17.8 format --check .
npx --yes @biomejs/biome@2.6.12 ci .
(cd src-tauri && cargo fmt --all -- --check)
(cd src-tauri && cargo clippy --locked --all-targets -- -D warnings)
```

To format locally, run `uvx ruff@0.17.8 format .`, `npx --yes @biomejs/biome@2.6.12 format --write .`, and `(cd src-tauri && cargo fmt --all)`.

Clippy requires the platform dependencies needed to compile Tauri. Optionally run `lefthook install` to check staged files and commit messages at commit time, and all code before pushing.
