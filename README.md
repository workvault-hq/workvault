# WorkVault

WorkVault is a **milestone-based freelance marketplace escrow** built on **Stellar + Soroban**.

Clients fund escrow for a job, freelancers submit milestone work, and funds are released per milestone. If things go wrong, either party can open a dispute and a neutral arbiter can resolve it.

## Why Soroban

WorkVault pushes the trust boundary on-chain:

- Funds are **locked in a Soroban contract** (not in a database)
- Milestone state transitions are enforced by contract rules
- Dispute outcomes are recorded on-chain with events for indexing
- Platform fees are applied deterministically on release

## Monorepo layout

```
contracts/   # Soroban contracts (Rust)
backend/     # API + indexer (Node.js/TypeScript)
frontend/    # Web app (Next.js/TypeScript)
docs/        # Design + contributor docs
```

## Architecture (high level)

```
Client (Freighter) ─┐
                    ├─> Frontend (Next.js) ──> Backend (API/Indexer) ──┐
Freelancer (Wallet) ┘                                                   │
                                                                        │
                         Soroban RPC  <──────────────>  Escrow Contract ┘
```

## Quickstart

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

## Contributing

See `CONTRIBUTING.md` and `GIT_GUIDELINE.md`.

## License

MIT — see `LICENSE`.
