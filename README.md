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

## Verified test output

```text
Found a 'test' script in the Anchor.toml. Running it as a test suite!

Running test suite: "/work/Anchor.toml"

  vault
    ✔ initializes the vault (53ms)
    ✔ deposits SOL and updates the balance and total (56ms)
    ✔ rejects a zero deposit with ZeroAmount
    ✔ lets a second user deposit into someone else's vault


  4 passing (138ms)
```
