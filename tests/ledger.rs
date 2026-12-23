use once_ledger::{AccountKind, Error, Ledger, Payment};

fn payment(from: &str, to: &str, amount: u64) -> Payment {
    Payment {
        from: from.into(),
        to: to.into(),
        amount,
    }
}

fn ledger() -> Ledger {
    let mut l = Ledger::new();
    l.open("bank", AccountKind::External).unwrap();
    l.open("ada", AccountKind::Customer).unwrap();
    l.open("ben", AccountKind::Customer).unwrap();
    l.pay("deposit", payment("bank", "ada", 1_000)).unwrap();
    l
}

#[test]
fn a_retry_pays_once_and_returns_the_same_receipt() {
    let mut l = ledger();
    let first = l.pay("k1", payment("ada", "ben", 400)).unwrap();
    let again = l.pay("k1", payment("ada", "ben", 400)).unwrap();
    assert_eq!(first, again);
    assert_eq!(l.balance("ben"), Ok(400));
    assert_eq!(l.journal().len(), 2);
}

#[test]
fn a_retry_works_even_after_the_money_is_gone() {
    let mut l = ledger();
    let first = l.pay("k1", payment("ada", "ben", 1_000)).unwrap();
    assert_eq!(l.pay("k1", payment("ada", "ben", 1_000)), Ok(first));
}

#[test]
fn one_key_cannot_mean_two_payments() {
    let mut l = ledger();
    l.pay("k1", payment("ada", "ben", 400)).unwrap();
    let result = l.pay("k1", payment("ada", "ben", 401));
    assert!(matches!(result, Err(Error::KeyReused { .. })));
    assert_eq!(l.balance("ben"), Ok(400));
}

#[test]
fn a_refused_payment_changes_nothing_and_frees_its_key() {
    let mut l = ledger();
    let short = Err(Error::InsufficientFunds {
        available: 0,
        needed: 50,
    });
    assert_eq!(l.pay("k1", payment("ben", "ada", 50)), short);
    assert_eq!(l.journal().len(), 1);
    l.pay("k2", payment("ada", "ben", 50)).unwrap();
    assert!(l.pay("k1", payment("ben", "ada", 50)).is_ok());
}

#[test]
fn bad_requests_are_refused() {
    let mut l = ledger();
    assert_eq!(l.pay("", payment("ada", "ben", 1)), Err(Error::EmptyKey));
    assert_eq!(l.pay("k", payment("ada", "ben", 0)), Err(Error::ZeroAmount));
    assert_eq!(
        l.pay("k", payment("ada", "ada", 1)),
        Err(Error::SameAccount)
    );
    assert_eq!(
        l.pay("k", payment("ada", "zoe", 1)),
        Err(Error::UnknownAccount("zoe".into()))
    );
    assert_eq!(
        l.open("ada", AccountKind::External),
        Err(Error::AccountExists("ada".into()))
    );
    assert_eq!(l.balance("ada"), Ok(1_000));
}

#[test]
fn the_books_balance_after_thousands_of_random_requests() {
    let mut l = ledger();
    let names = ["bank", "ada", "ben"];
    let mut seed: u64 = 42;
    let mut random = |limit: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % limit
    };
    for _ in 0..5_000 {
        // Few keys, so many requests are retries or clashes.
        let key = format!("r{}", random(1_500));
        let (from, to) = (names[random(3) as usize], names[random(3) as usize]);
        let _ = l.pay(&key, payment(from, to, random(300)));
        assert!(l.balance("ada").unwrap() >= 0 && l.balance("ben").unwrap() >= 0);
    }
    assert!(l.journal().len() > 100);
    assert!(l.is_balanced());
}
