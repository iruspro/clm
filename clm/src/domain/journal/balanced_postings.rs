//! [`BalancedPostings`] — the postings of a journal entry, validated to balance
//! per currency (which implies at least two postings).

mod error;

use std::collections::HashMap;

pub use error::BalancedPostingsError;

use crate::domain::journal::posting::Posting;
use crate::domain::money::Money;

/// A set of postings guaranteed to balance per currency.
///
/// "Balanced" means that **within each currency** the debits and credits sum to
/// zero (using [`Posting::signed`](crate::domain::journal::posting::Posting::signed)).
/// Currencies balance independently, so a cross-currency entry is valid
/// only if each currency nets to zero on its own. Because magnitudes are
/// positive, balancing implies at least two postings.
#[derive(Debug, Clone)]
pub struct BalancedPostings(Vec<Posting>);

impl BalancedPostings {
    /// Validates and wraps a set of postings.
    ///
    /// Returns [`BalancedPostingsError::TooFew`] if there are fewer than two
    /// postings, [`BalancedPostingsError::Unbalanced`] if any currency's debits
    /// and credits do not net to zero, or [`BalancedPostingsError::Money`] if
    /// summing the amounts overflows.
    pub fn new(raw_postings: Vec<Posting>) -> Result<Self, BalancedPostingsError> {
        if raw_postings.len() < 2 {
            return Err(BalancedPostingsError::TooFew);
        }

        if !BalancedPostings::is_balanced(&raw_postings)? {
            return Err(BalancedPostingsError::Unbalanced);
        }

        Ok(BalancedPostings(raw_postings))
    }

    /// Consumes the value and returns the inner postings.
    pub fn into_vec(self) -> Vec<Posting> {
        self.0
    }

    /// Wraps postings without validating them.
    ///
    /// For trusted input only (e.g. a value already validated and then loaded
    /// from storage). Passing too few or unbalanced postings yields a value that
    /// breaks the invariant.
    pub fn new_unchecked(raw_postings: Vec<Posting>) -> Self {
        BalancedPostings(raw_postings)
    }

    /// Returns `true` if, within every currency, the signed amounts sum to zero.
    ///
    /// Returns [`BalancedPostingsError::Money`] if summing overflows.
    fn is_balanced(postings: &[Posting]) -> Result<bool, BalancedPostingsError> {
        let mut totals: HashMap<_, Money> = HashMap::new();

        for posting in postings {
            let m = posting.signed();
            let entry = totals
                .entry(m.currency())
                .or_insert_with(|| Money::zero(m.currency()));
            *entry = entry.checked_add(m)?;
        }

        Ok(totals.values().all(|&sum| sum.is_zero()))
    }
}

/// Fallible conversion, equivalent to [`BalancedPostings::new`].
impl TryFrom<Vec<Posting>> for BalancedPostings {
    type Error = BalancedPostingsError;

    fn try_from(value: Vec<Posting>) -> Result<Self, Self::Error> {
        BalancedPostings::new(value)
    }
}

impl AsRef<Vec<Posting>> for BalancedPostings {
    fn as_ref(&self) -> &Vec<Posting> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ids::AccountId;
    use crate::domain::journal::posting::Magnitude;
    use crate::domain::money::Currency;
    use crate::domain::side::Side;

    /// A posting of `amount` minor units of `currency`, on `side`.
    fn posting(side: Side, amount: i64, currency: Currency) -> Posting {
        Posting::new(
            AccountId::new(),
            side,
            Magnitude::new(Money::new(amount, currency)).expect("a positive amount"),
        )
    }

    /// A euro posting, in cents.
    fn eur(side: Side, amount: i64) -> Posting {
        posting(side, amount, Currency::EUR)
    }

    /// A dollar posting, in cents.
    fn usd(side: Side, amount: i64) -> Posting {
        posting(side, amount, Currency::USD)
    }

    // region: How many
    #[test]
    fn a_single_posting_is_too_few() {
        // Money has to come from somewhere and go somewhere; one posting only
        // ever says half of that.
        assert!(matches!(
            BalancedPostings::new(vec![eur(Side::Debit, 100)]),
            Err(BalancedPostingsError::TooFew)
        ));
    }

    #[test]
    fn no_postings_at_all_is_too_few() {
        // Caught by the count, before the balance check — an empty set sums to
        // zero and would otherwise look perfectly balanced.
        assert!(matches!(
            BalancedPostings::new(Vec::new()),
            Err(BalancedPostingsError::TooFew)
        ));
    }
    // endregion

    // region: Balance
    #[test]
    fn a_debit_and_an_equal_credit_balance() {
        let postings = vec![eur(Side::Debit, 100), eur(Side::Credit, 100)];
        assert!(BalancedPostings::new(postings).is_ok());
    }

    #[test]
    fn one_debit_against_several_credits_balances() {
        let postings = vec![
            eur(Side::Debit, 100),
            eur(Side::Credit, 70),
            eur(Side::Credit, 30),
        ];
        assert!(BalancedPostings::new(postings).is_ok());
    }

    #[test]
    fn sides_that_do_not_agree_are_refused() {
        let postings = vec![eur(Side::Debit, 100), eur(Side::Credit, 99)];
        assert!(matches!(
            BalancedPostings::new(postings),
            Err(BalancedPostingsError::Unbalanced)
        ));
    }

    #[test]
    fn two_postings_on_the_same_side_are_refused() {
        // Both debits: the total is 200 on one side and nothing on the other.
        let postings = vec![eur(Side::Debit, 100), eur(Side::Debit, 100)];
        assert!(matches!(
            BalancedPostings::new(postings),
            Err(BalancedPostingsError::Unbalanced)
        ));
    }
    // endregion

    // region: Several currencies
    #[test]
    fn each_currency_balances_on_its_own() {
        // No rate is applied, so the euros must answer to the euros and the
        // dollars to the dollars.
        let postings = vec![
            eur(Side::Debit, 100),
            eur(Side::Credit, 100),
            usd(Side::Debit, 250),
            usd(Side::Credit, 250),
        ];
        assert!(BalancedPostings::new(postings).is_ok());
    }

    #[test]
    fn one_currency_off_fails_the_whole_entry() {
        let postings = vec![
            eur(Side::Debit, 100),
            eur(Side::Credit, 100),
            usd(Side::Debit, 250),
            usd(Side::Credit, 200),
        ];
        assert!(matches!(
            BalancedPostings::new(postings),
            Err(BalancedPostingsError::Unbalanced)
        ));
    }

    #[test]
    fn currencies_do_not_cancel_each_other_out() {
        // 100 cents of euro debited and 100 cents of dollar credited nets to
        // zero only if the two are added together, which they must not be.
        let postings = vec![eur(Side::Debit, 100), usd(Side::Credit, 100)];
        assert!(matches!(
            BalancedPostings::new(postings),
            Err(BalancedPostingsError::Unbalanced)
        ));
    }
    // endregion

    // region: Overflow
    #[test]
    fn a_total_past_i64_is_reported_rather_than_wrapped() {
        // Wrapping could bring a runaway total back to zero and let an entry
        // that does not balance be stored as one that does.
        let postings = vec![
            eur(Side::Debit, i64::MAX),
            eur(Side::Debit, i64::MAX),
            eur(Side::Credit, i64::MAX),
            eur(Side::Credit, i64::MAX),
        ];
        assert!(matches!(
            BalancedPostings::new(postings),
            Err(BalancedPostingsError::Money(_))
        ));
    }
    // endregion
}
