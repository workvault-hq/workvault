# Architecture

## Components

- `contracts/workvault-escrow`: Soroban contract that holds funds, tracks milestones, and resolves disputes
- `backend`: API + indexing helpers (will evolve to track contract events and serve the UI)
- `frontend`: Next.js UI (wallet connect, job board, job detail, milestone flows)

## Contract events

The escrow contract emits events under the topic:

`("work", <event>, <job_id>)`

Planned event names:
- `created`, `funded`, `accepted`, `submitted`, `released`, `dispute`, `resolved`

