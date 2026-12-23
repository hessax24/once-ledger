//! A customer's connection drops, so their app sends the payment again.

use once_ledger::{AccountKind, Error, Ledger, Payment};

fn main() -> Result<(), Error> {
    let mut ledger = Ledger::new();
    ledger.open("bank", AccountKind::External)?;
    ledger.open("ada", AccountKind::Customer)?;
    ledger.open("shop", AccountKind::Customer)?;
    let pay = |from: &str, to: &str, amount| Payment {
        from: from.into(),
        to: to.into(),
        amount,
    };

    ledger.pay("deposit-1", pay("bank", "ada", 5_000))?;
    for attempt in 1..=3 {
        let receipt = ledger.pay("order-77", pay("ada", "shop", 1_999))?;
        println!("attempt {attempt}: payment number {}", receipt.number);
    }
    println!(
        "ada has {}, the shop has {}",
        ledger.balance("ada")?,
        ledger.balance("shop")?
    );
    println!("books balance: {}", ledger.is_balanced());
    Ok(())
}
