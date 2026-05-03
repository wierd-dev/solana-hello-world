# solana-hello-world

A minimal Anchor program — my first walk through Solana program
development. Two instructions: `initialize` creates a per-user
counter PDA, and `say_hello` increments it and logs a greeting.

The point isn't the program (it's trivial) — it's the surrounding
scaffolding: `Anchor.toml`, the IDL pipeline, mocha tests, the
local validator dance. If you've never set up an Anchor project
before, this is a copy-paste starter that compiles, deploys, and
has one passing test.

## Prereqs

- Solana CLI (1.18+)
- Anchor (0.31+)
- Node 20+ / yarn

## Build & test

```bash
yarn install
anchor build
anchor test
```

`anchor test` spins up a local validator, deploys the program,
runs the test suite, and tears the validator down.

## Layout

```
programs/hello/src/lib.rs    program code
tests/hello.ts               mocha test
Anchor.toml                  cluster + script config
```

## What I learned

- `declare_id!()` must match the keypair under `target/deploy/`
  or you'll get `DeclaredKeyMismatch` at runtime
- PDAs derived from `[seed, user.key().as_ref()]` are
  per-user automatically — no extra plumbing needed
- `init_if_needed` requires the `init-if-needed` feature on
  `anchor-lang` in `Cargo.toml`

## License

MIT
