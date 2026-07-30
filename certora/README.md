# base-precompiles-certora

Certora Sunbeam verification harness for [`AssetV1`](../crates/common/precompiles/src/b20_asset/logic/v1.rs),
the asset B-20 precompile's first frozen implementation.

The harness links the **real, unmodified** `AssetV1` logic. Nothing in
`base-common-precompiles` is forked or feature-gated, and no prover summaries are
used; only the two driven ports the logic talks to are replaced:

| Production                          | Harness                  |
| ----------------------------------- | ------------------------ |
| `AssetAccounting` (EVM storage)     | [`MockAssetAccounting`]  |
| `PolicyAccounting` (registry slots) | [`MockPolicyAccounting`] |

`AssetV1::transfer` is generic over both, so [`MockToken`] substitutes them at
compile time.

## Rules

| Rule                                   | Property                                       |
| -------------------------------------- | ---------------------------------------------- |
| `rule_transfer_credits_receiver`       | `balanceOf(to)` grows by exactly `amount`      |
| `rule_transfer_debits_sender`          | `balanceOf(from)` shrinks by exactly `amount`  |
| `rule_transfer_conserves_total`        | the two balances sum to the same value         |
| `rule_self_transfer_preserves_balance` | `from == to` leaves the balance untouched      |

All four assume the call succeeded. `transfer` has a dozen revert paths and none
of them writes state, so a balance property's content lives entirely on the
success path.

All four verify (`unsat`) against `AssetV1`.

## Modelling restrictions

`U256` is `ruint`'s four-limb `Uint<256, 4>`, and full-width limb arithmetic is
expensive for the solver, so the harness verifies a **`u64`-wide fragment**:

- Balances and `amount` are nondeterministic `u64` values constrained to `< 2^63`,
  so every intermediate sum is exactly representable and the model never truncates
  a value the logic writes. Two branches do become unreachable: below `2^63`, the
  `checked_sub` and `checked_add` overflow arms in `transfer_inner` cannot fire.
  Both are revert paths, so neither matters to a rule that assumes success — but
  the fragment is lossless for these four rules, not for `transfer_inner` itself.
- Addresses are `u64` values widened to a word, so the space explored is `2^64`
  rather than `2^160`. Zero and non-zero both stay reachable, which is all the
  `InvalidSender` / `InvalidReceiver` guards distinguish.
- One `policy_id` is shared across policy scopes, and `PolicyVersion::V1` is
  fixed.

## Running

```sh
cargo build --release
certoraSorobanProver asset_transfer_deltas.conf
certoraSorobanProver asset_transfer_invariants.conf
```

`.cargo/config.toml` pins `wasm32-unknown-unknown`, so no `--target` is needed —
and that is the only target that links, since the `cdylib` resolves its `CVT_*`
imports from the prover.

## Mutation check

`asset_transfer_mutation.conf` runs two rules against a deliberately faulted
`AssetV1`. The fault sits commented out in `transfer_inner` beside the line it
replaces; uncomment it to reproduce.

It over-credits the receiver by one, so `credits_receiver` is violated while
`debits_sender` — whose slot the fault cannot reach — still verifies. The
surviving control is the point: a suite failing wholesale would indicate a broken
harness rather than a detected fault. It also settles non-vacuity, since an
assertion that *can* be violated is necessarily reachable.

## Requirements

`certoraSorobanProver` ships with `certora-cli`:

```sh
rustup target add wasm32-unknown-unknown
pip install -U certora-cli
```
