//! [`Magnitude`] — a strictly positive [`Money`] amount: the size of a posting,
//! with the debit/credit direction carried separately by
//! [`Side`](crate::domain::side::Side).

mod error;

pub use error::MagnitudeError;

use crate::domain::money::Money;

/// A strictly positive monetary amount — the magnitude of a posting.
///
/// A posting's direction lives in [`Side`](crate::domain::side::Side), so its size is
/// always positive: zero and negative amounts are rejected. Holding a
/// `Magnitude` guarantees its inner [`Money`] is greater than zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Magnitude(Money);

impl Magnitude {
    /// Wraps a [`Money`] amount, requiring it to be strictly positive.
    ///
    /// Returns [`MagnitudeError::NonPositive`] if `raw_amount` is zero or negative.
    pub fn new(raw_amount: Money) -> Result<Self, MagnitudeError> {
        if !raw_amount.is_positive() {
            return Err(MagnitudeError::NonPositive);
        }
        Ok(Magnitude(raw_amount))
    }

    /// Consumes the value and returns the inner [`Money`].
    pub fn to_money(self) -> Money {
        self.0
    }

    /// Wraps a [`Money`] amount without validating it.
    ///
    /// For trusted input only (e.g. a value already validated and then loaded
    /// from storage). Passing a non-positive amount yields a `Magnitude` that
    /// breaks the positivity invariant.
    pub fn new_unchecked(raw_amount: Money) -> Self {
        Magnitude(raw_amount)
    }
}

/// Fallible conversion, equivalent to [`Magnitude::new`].
impl TryFrom<Money> for Magnitude {
    type Error = MagnitudeError;

    fn try_from(value: Money) -> Result<Self, Self::Error> {
        Magnitude::new(value)
    }
}

impl AsRef<Money> for Magnitude {
    fn as_ref(&self) -> &Money {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::money::Currency;

    /// A euro amount, in cents.
    fn eur(amount: i64) -> Money {
        Money::new(amount, Currency::EUR)
    }

    #[test]
    fn new_accepts_a_positive_amount() {
        let magnitude = Magnitude::new(eur(150)).expect("positive");
        assert_eq!(magnitude.to_money(), eur(150));
    }

    #[test]
    fn new_refuses_zero() {
        // A posting of nothing moves nothing; it would balance either side
        // while saying something happened.
        assert!(matches!(
            Magnitude::new(eur(0)),
            Err(MagnitudeError::NonPositive)
        ));
    }

    #[test]
    fn new_refuses_a_negative_amount() {
        // Direction belongs to `Side`. A negative magnitude would let one
        // posting mean two different things at once.
        assert!(matches!(
            Magnitude::new(eur(-150)),
            Err(MagnitudeError::NonPositive)
        ));
    }
}
