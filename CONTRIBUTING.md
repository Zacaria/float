# Contributing

Use [Conventional Commits](https://www.conventionalcommits.org/) for both commit messages and pull request titles. Start with `type`, an optional `(scope)`, an optional `!` for a breaking change, a colon and space, and a nonempty subject: `type(scope)!: subject`. The allowed types are `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`, and `test`; headers are limited to 100 characters. Describe the motivation and scope in the body when useful.

Examples:

- `feat(viewer): add image rotation`
- `fix!: change the settings format`

Pull request titles and every commit in the pull request are checked automatically using commitlint's conventional configuration. Include validation notes and screenshots or GIFs for UI changes; reference the relevant OpenSpec change when applicable.
