//! Buying packs of Crowns for real money.
//!
//! Steam goes here once the game has an app id and a publisher key. Its
//! microtransactions take two steps: the server opens an order (`InitTxn`),
//! the player approves it in the Steam overlay, and the server collects it
//! (`FinalizeTxn`). Crowns may only be credited after the second step, with
//! Steam's order id as the ledger's reference so that no order pays twice.
//! Both steps are web requests, so they must not run on the hub's thread: a
//! `Steam` variant would start the order from `charge` and come back to the
//! hub with an event of its own. It also needs a message that tells the server
//! that the player has approved, which the protocol does not have yet.
//! <https://partner.steamgames.com/doc/features/microtransactions>

use crate::random;
use protocol::{Pack, Problem};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payments {
    /// Nothing can be bought.
    Closed,
    /// Hands out packs for free. Only for trying the store.
    Test,
}

/// Proof of a payment.
#[derive(Debug)]
pub struct Receipt {
    /// Goes into the ledger, so that test money can be told from real money.
    pub reason: &'static str,
    /// Never the same twice.
    pub reference: String,
}

impl Payments {
    pub fn open(self) -> bool {
        self != Payments::Closed
    }

    pub fn charge(self, pack: &Pack) -> Result<Receipt, Problem> {
        match self {
            Payments::Closed => Err(Problem::PaymentsClosed),
            Payments::Test => Ok(Receipt {
                reason: "test-pack",
                reference: format!("test-pack/{}/{}", pack.id, random::hex::<16>()),
            }),
        }
    }
}
