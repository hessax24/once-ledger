# once-ledger

Someone taps **Pay**, the connection drops, and their app tries again. Did they pay twice?

In this small double-entry ledger, no. Every payment carries a key, and the same key can only pay once.

```text
$ cargo run -q --example retry
attempt 1: payment number 2
attempt 2: payment number 2
attempt 3: payment number 2
ada has 3001, the shop has 1999
books balance: true
```

## Rules

| Situation | Result |
|---|---|
| New key | The payment is made |
| Same key, same payment | The first receipt again, and no money moves |
| Same key, different payment | An error, because one of the two is a mistake |
| Payment refused | Nothing changes, and the key can be used again |

Every payment takes from one account and adds to another, so all balances always sum to zero. A test sends 5,000 random requests, many with repeated keys, and checks that the books still balance.

## Using it

```rust
ledger.pay("order-77", Payment { from: "ada".into(), to: "shop".into(), amount: 1_999 })?;
```

Amounts are whole numbers of the smallest unit, such as cents.

## Limits

- Everything is in memory. A real system must save the key and the payment in the same database transaction, or a crash between them brings the problem back.
- It handles one currency, and keys never expire.

## Tests

```sh
cargo test
```
