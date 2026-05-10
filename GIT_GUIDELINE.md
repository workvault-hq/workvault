# Git Guideline

## Branch strategy

- `main`: protected, releases
- `develop`: integration
- Feature branches: `feat/<issue-number>-<short-desc>`
- Fix branches: `fix/<issue-number>-<short-desc>`
- Docs branches: `docs/<issue-number>-<short-desc>`

PRs target `develop`. Maintainers promote `develop` → `main`.

## Commit convention

Conventional Commits:

- `feat:` feature
- `fix:` bug fix
- `docs:` documentation
- `test:` tests
- `chore:` tooling/CI
- `refactor:` refactors

