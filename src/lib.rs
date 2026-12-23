//! A double-entry ledger in memory. Every request carries a key, and sending
//! the same request again returns the first receipt instead of paying twice.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub from: String,
    pub to: String,
    /// In the smallest unit, for example cents.
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// The position in the journal, starting at 1.
    pub number: usize,
    pub payment: Payment,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyKey,
    ZeroAmount,
    SameAccount,
    UnknownAccount(String),
    AccountExists(String),
    InsufficientFunds {
        available: i128,
        needed: u64,
    },
    /// The key was already used for a different payment.
    KeyReused {
        receipt: Receipt,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => write!(f, "a payment needs a key"),
            Self::ZeroAmount => write!(f, "the amount must be more than zero"),
            Self::SameAccount => write!(f, "an account cannot pay itself"),
            Self::UnknownAccount(name) => write!(f, "there is no account called {name}"),
            Self::AccountExists(name) => write!(f, "{name} is already open"),
            Self::InsufficientFunds { available, needed } => {
                write!(f, "needs {needed} but only {available} is available")
            }
            Self::KeyReused { receipt } => {
                write!(f, "this key already belongs to payment {}", receipt.number)
            }
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    /// Can never go below zero.
    Customer,
    /// The outside world. It goes negative as money comes in.
    External,
}

#[derive(Debug, Default)]
pub struct Ledger {
    accounts: HashMap<String, (AccountKind, i128)>,
    journal: Vec<Payment>,
    keys: HashMap<String, usize>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, name: &str, kind: AccountKind) -> Result<(), Error> {
        if self.accounts.contains_key(name) {
            return Err(Error::AccountExists(name.into()));
        }
        self.accounts.insert(name.into(), (kind, 0));
        Ok(())
    }

    /// Makes a payment once per key.
    ///
    /// A refused payment does not use up its key, so it can be tried again
    /// after the cause is fixed.
    pub fn pay(&mut self, key: &str, payment: Payment) -> Result<Receipt, Error> {
        if key.is_empty() {
            return Err(Error::EmptyKey);
        }
        if let Some(&number) = self.keys.get(key) {
            let receipt = Receipt {
                number,
                payment: self.journal[number - 1].clone(),
            };
            return if receipt.payment == payment {
                Ok(receipt)
            } else {
                Err(Error::KeyReused { receipt })
            };
        }

        // Check everything before changing anything.
        if payment.amount == 0 {
            return Err(Error::ZeroAmount);
        }
        if payment.from == payment.to {
            return Err(Error::SameAccount);
        }
        let amount = i128::from(payment.amount);
        let (kind, available) = self.account(&payment.from)?;
        self.account(&payment.to)?;
        if kind == AccountKind::Customer && available < amount {
            return Err(Error::InsufficientFunds {
                available,
                needed: payment.amount,
            });
        }

        for (name, change) in [(&payment.from, -amount), (&payment.to, amount)] {
            if let Some((_, balance)) = self.accounts.get_mut(name) {
                *balance += change;
            }
        }
        self.journal.push(payment.clone());
        let number = self.journal.len();
        self.keys.insert(key.into(), number);
        Ok(Receipt { number, payment })
    }

    pub fn balance(&self, name: &str) -> Result<i128, Error> {
        self.account(name).map(|(_, balance)| balance)
    }

    pub fn journal(&self) -> &[Payment] {
        &self.journal
    }

    /// True if all balances sum to zero and match the journal.
    pub fn is_balanced(&self) -> bool {
        let mut replayed: HashMap<&str, i128> = HashMap::new();
        for p in &self.journal {
            *replayed.entry(&p.from).or_default() -= i128::from(p.amount);
            *replayed.entry(&p.to).or_default() += i128::from(p.amount);
        }
        self.accounts.values().map(|(_, b)| b).sum::<i128>() == 0
            && self
                .accounts
                .iter()
                .all(|(name, (_, b))| replayed.get(name.as_str()).copied().unwrap_or(0) == *b)
    }

    fn account(&self, name: &str) -> Result<(AccountKind, i128), Error> {
        self.accounts
            .get(name)
            .copied()
            .ok_or_else(|| Error::UnknownAccount(name.into()))
    }
}
