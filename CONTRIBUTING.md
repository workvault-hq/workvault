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
- Include “How to test” steps in the PR description

