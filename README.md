# rowan-demo-vault

A minimal Anchor program that creates one SOL vault PDA per owner. Anyone can deposit native SOL into a vault; `total_deposited` tracks cumulative deposits. Withdrawal is intentionally missing as the demo task.

## Toolchain

- Anchor CLI / `anchor-lang` / `anchor-spl`: 1.2.2
- Agave / Solana CLI: 4.4.1
- Rust: 1.95.0
- Node.js: 24

## Build and test

```sh
anchor build
anchor test
```
