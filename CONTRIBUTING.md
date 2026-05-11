# Contributing

Thanks for contributing to WorkVault!

## Repo structure

- `contracts/`: Soroban smart contracts (Rust)
- `backend/`: Node.js/TypeScript API + indexing helpers
- `frontend/`: Next.js web app
- `docs/`: design docs and runbooks

## Development

### Contracts

```bash
cd contracts
cargo test
```

### Backend

```bash
cd backend
npm install
npm run dev
```

### Frontend

```bash
cd frontend
npm install
npm run dev
```

## Pull requests

- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`)
- Link issues: `Closes #123`
- Include "How to test" steps in the PR description

## Issue labels

Look for these labels when choosing where to start:

- `good first issue`: Small, well-scoped tasks that are friendly to new contributors.
- `help wanted`: Maintainers would welcome community help on this issue.
- `documentation`: Docs-only changes such as setup notes, guides, or clarifications.

## First PR checklist

Before opening your first pull request:

- Pick an issue with `good first issue`, `help wanted`, or `documentation`.
- Comment on the issue if you need clarification before starting.
- Keep the change focused on the linked issue.
- Run the relevant command for the area you changed.
- Include a short "How to test" section in the PR description.
