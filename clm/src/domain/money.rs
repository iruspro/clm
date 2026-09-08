//! Monetary primitives: [`Money`] (an amount in a currency) and [`Currency`].
//!
//! Amounts are stored as integer **minor units** (e.g. cents), never as floats,
//! so that arithmetic is exact and totals always balance.

mod error;

use std::fmt::{self, Display, Formatter, Write as _};
use std::ops::Neg;

pub use self::error::MoneyError;

/// Separates groups of three digits in the whole part of an amount.
const GROUP_SEPARATOR: char = ',';

/// A monetary amount in a specific currency.
///
/// The amount is held in the currency's **minor unit** (the smallest
/// indivisible unit). For example, the minor unit of USD is the cent, so
/// `Money::new(150, Currency::USD)` represents $1.50.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    /// Amount in minor units (e.g. cents for USD, satoshis for BTC).
    amount: i64,
    currency: Currency,
}

impl Money {
    /// Creates a `Money` value from an `amount` in minor units and its `currency`.
    pub fn new(amount: i64, currency: Currency) -> Self {
        Money { amount, currency }
    }

    /// Creates a zero amount in the given `currency`.
    ///
    /// Handy as the starting value when summing amounts of one currency.
    pub fn zero(currency: Currency) -> Self {
        Money {
            amount: 0,
            currency,
        }
    }

    /// Returns the amount in minor units (e.g. `150` for $1.50).
    pub fn amount(self) -> i64 {
        self.amount
    }

    /// Returns the currency this amount is denominated in.
    pub fn currency(self) -> Currency {
        self.currency
    }

    /// Adds two amounts. Fails on currency mismatch or `i64` overflow.
    pub fn checked_add(self, rhs: Money) -> Result<Money, MoneyError> {
        if self.currency != rhs.currency {
            return Err(MoneyError::CurrencyMismatch {
                left: self.currency,
                right: rhs.currency,
            });
        }
        let amount = self
            .amount
            .checked_add(rhs.amount)
            .ok_or(MoneyError::Overflow)?;
        Ok(Money::new(amount, self.currency))
    }

    /// Subtracts `rhs` from `self`. Fails on currency mismatch or `i64` overflow.
    pub fn checked_sub(self, rhs: Money) -> Result<Money, MoneyError> {
        if self.currency != rhs.currency {
            return Err(MoneyError::CurrencyMismatch {
                left: self.currency,
                right: rhs.currency,
            });
        }
        let amount = self
            .amount
            .checked_sub(rhs.amount)
            .ok_or(MoneyError::Overflow)?;
        Ok(Money::new(amount, self.currency))
    }

    /// Sums an iterator of amounts, failing on currency mismatch or overflow.
    ///
    /// Returns `Ok(None)` for an empty iterator — an empty sum has no currency,
    /// so there is no meaningful zero to return. All items must share one currency.
    pub fn try_sum(items: impl IntoIterator<Item = Money>) -> Result<Option<Money>, MoneyError> {
        let mut iter = items.into_iter();
        let Some(first) = iter.next() else {
            return Ok(None);
        };

        iter.try_fold(first, Money::checked_add).map(Some)
    }

    /// Returns `true` if the amount is greater than zero.
    pub fn is_positive(self) -> bool {
        self.amount > 0
    }

    /// Returns `true` if the amount is less than zero.
    pub fn is_negative(self) -> bool {
        self.amount < 0
    }

    /// Returns `true` if the amount is exactly zero.
    pub fn is_zero(self) -> bool {
        self.amount == 0
    }
}

/// Writes the amount for a human: the currency's symbol, the whole part in
/// groups of three, and one digit per decimal the currency has.
///
/// Honours the width and alignment of the format spec, counting **characters**
/// rather than bytes, so `{:>12}` lines amounts up in a column.
///
/// Alignment defaults to left, as for any other string — ask for `{:>12}`
/// rather than `{:12}` to get a column.
impl Display for Money {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let decimals = usize::from(self.currency.decimals());

        // Split the *magnitude*, not the signed amount: `-5` cents divided by
        // 100 is `0` with a remainder of `-5`, which would print as `0.-5`.
        // `unsigned_abs` rather than `abs` because `i64::MIN.abs()` overflows —
        // it has no positive counterpart.
        let magnitude = self.amount.unsigned_abs();
        let scale = 10u64.pow(self.currency.decimals().into());
        let (whole, fraction) = (magnitude / scale, magnitude % scale);

        let mut buf = String::new();
        if self.is_negative() {
            buf.push('-');
        } else if f.sign_plus() {
            buf.push('+');
        }
        buf.push_str(self.currency.symbol());
        write_grouped(&mut buf, whole);
        if decimals > 0 {
            // `{:0decimals$}` pads with leading zeros to the currency's scale,
            // so 5 cents is `.05` and one satoshi is `.00000001`.
            write!(buf, ".{fraction:0decimals$}")?;
        }

        // `pad`, not `pad_integral`: the latter is the numeric hook and measures
        // the buffer in bytes, so a `€` amount — three bytes for one column —
        // would come out two short of the width asked for.
        f.pad(&buf)
    }
}

/// Negates the amount, keeping the currency. Used to flip a posting between
/// debit and credit. Infallible in practice (overflows only at `i64::MIN`,
/// which is unreachable for real amounts), so it's an operator rather than a
/// `checked_*` method.
impl Neg for Money {
    type Output = Money;

    fn neg(self) -> Self::Output {
        Money::new(-self.amount, self.currency)
    }
}

/// A supported currency.
///
/// The currency determines how many decimal places an amount has — see
/// [`Currency::decimals`].
///
/// The discriminants are part of the storage format (see
/// [`as_u16`](Currency::as_u16) / [`TryFrom<u16>`](Currency::try_from)), so they
/// are written out explicitly and must never be renumbered.
// ISO 4217 codes are conventionally uppercase; keep them as the variant names.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Currency {
    /// Euro; minor unit the cent.
    EUR = 0,
    /// US dollar; minor unit the cent.
    USD = 1,
    /// Russian rouble; minor unit the kopek.
    RUB = 2,
    /// Ukrainian hryvnia; minor unit the kopiyka.
    UAH = 3,
    /// Bitcoin; minor unit the satoshi, of which there are 100,000,000.
    BTC = 4,
}

impl Currency {
    /// All supported currencies — the single source of truth for the variant list.
    pub const ALL: [Currency; 5] = [
        Currency::EUR,
        Currency::USD,
        Currency::RUB,
        Currency::UAH,
        Currency::BTC,
    ];

    /// Number of decimal places in this currency's minor unit.
    ///
    /// For example, USD has 2 (1 dollar = 100 cents) and BTC has 8
    /// (1 bitcoin = 100,000,000 satoshis).
    pub fn decimals(self) -> u8 {
        match self {
            Currency::EUR | Currency::USD | Currency::RUB | Currency::UAH => 2,
            Currency::BTC => 8,
        }
    }

    /// The symbol [`Money`] writes in front of an amount.
    ///
    /// The match is exhaustive on purpose: a currency added above fails to
    /// compile here until it is given a symbol.
    pub fn symbol(self) -> &'static str {
        match self {
            Currency::EUR => "€",
            Currency::USD => "$",
            Currency::RUB => "₽",
            Currency::UAH => "₴",
            Currency::BTC => "₿",
        }
    }

    /// The currency's standard short code (ISO 4217 for fiat, common ticker for crypto).
    pub fn code(self) -> &'static str {
        match self {
            Currency::EUR => "EUR",
            Currency::USD => "USD",
            Currency::RUB => "RUB",
            Currency::UAH => "UAH",
            Currency::BTC => "BTC",
        }
    }

    /// Parses a currency from its [`code`](Currency::code), ignoring case
    /// (`"usd"`, `"USD"`, `"Usd"` all work). Returns `None` for an unknown code.
    pub fn from_code(code: &str) -> Option<Currency> {
        Currency::ALL
            .into_iter()
            .find(|c| c.code().eq_ignore_ascii_case(code))
    }

    /// Encodes the currency as its stable discriminant, for storage.
    ///
    /// The inverse is [`TryFrom<u16>`](Currency::try_from).
    pub fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Decodes a currency from its stored discriminant, the inverse of
/// [`as_u16`](Currency::as_u16).
///
/// Returns [`MoneyError::UnknownCurrency`] for a value no variant claims.
impl TryFrom<u16> for Currency {
    type Error = MoneyError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Currency::ALL
            .into_iter()
            .find(|currency| currency.as_u16() == value)
            .ok_or(MoneyError::UnknownCurrency(value))
    }
}

/// Appends `whole` to `out`, separating every three digits from the right:
/// `1234567` becomes `1,234,567`.
fn write_grouped(out: &mut String, whole: u64) {
    let digits = whole.to_string();
    for (i, digit) in digits.chars().enumerate() {
        // Digits are ASCII, so the char index and the byte length are
        // comparable: `digits.len() - i` is how many digits are still to come.
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(GROUP_SEPARATOR);
        }
        out.push(digit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A euro amount, in cents.
    fn eur(amount: i64) -> Money {
        Money::new(amount, Currency::EUR)
    }

    /// A dollar amount, in cents — for the mismatches.
    fn usd(amount: i64) -> Money {
        Money::new(amount, Currency::USD)
    }

    // region: Arithmetic
    #[test]
    fn checked_add_sums_amounts_of_one_currency() {
        assert_eq!(
            eur(150).checked_add(eur(75)).expect("one currency"),
            eur(225)
        );
    }

    #[test]
    fn checked_sub_takes_one_amount_from_another() {
        assert_eq!(
            eur(150).checked_sub(eur(75)).expect("one currency"),
            eur(75)
        );
    }

    #[test]
    fn subtracting_more_than_there_is_goes_negative() {
        // Money is signed on purpose: a credit-normal account's raw balance is
        // negative, so this is an ordinary result and not an error.
        assert_eq!(
            eur(75).checked_sub(eur(150)).expect("one currency"),
            eur(-75)
        );
    }

    #[test]
    fn arithmetic_refuses_two_currencies() {
        // The amounts are equal as numbers; only the currency differs, so a
        // rate would be needed to combine them and the domain has none.
        assert!(matches!(
            eur(150).checked_add(usd(150)),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
        assert!(matches!(
            eur(150).checked_sub(usd(150)),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
    }

    #[test]
    fn arithmetic_reports_overflow_rather_than_wrapping() {
        // Wrapping would turn a huge total into a small one and still balance,
        // which is the one failure a ledger must never hide.
        assert!(matches!(
            eur(i64::MAX).checked_add(eur(1)),
            Err(MoneyError::Overflow)
        ));
        assert!(matches!(
            eur(i64::MIN).checked_sub(eur(1)),
            Err(MoneyError::Overflow)
        ));
    }
    // endregion

    // region: Summing
    #[test]
    fn try_sum_adds_every_item() {
        let sum = Money::try_sum([eur(100), eur(20), eur(3)]).expect("one currency");
        assert_eq!(sum, Some(eur(123)));
    }

    #[test]
    fn try_sum_of_nothing_is_none_rather_than_zero() {
        // An empty sum has no currency, so there is no zero to name.
        assert_eq!(Money::try_sum([]).expect("no items to disagree"), None);
    }

    #[test]
    fn try_sum_refuses_a_mixed_iterator() {
        assert!(matches!(
            Money::try_sum([eur(100), usd(100)]),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
    }
    // endregion

    // region: Display
    #[test]
    fn display_writes_the_symbol_and_the_currency_s_decimals() {
        assert_eq!(eur(150).to_string(), "€1.50");
        assert_eq!(eur(0).to_string(), "€0.00");
    }

    #[test]
    fn display_pads_the_fraction_to_the_currency_s_scale() {
        // Five cents is `.05`, not `.5` — the remainder needs leading zeros.
        assert_eq!(eur(5).to_string(), "€0.05");
    }

    #[test]
    fn display_groups_the_whole_part_in_threes() {
        assert_eq!(
            Money::new(123_456_789, Currency::EUR).to_string(),
            "€1,234,567.89"
        );
        // Exactly three digits takes no separator.
        assert_eq!(eur(10_000).to_string(), "€100.00");
    }

    #[test]
    fn display_puts_the_sign_before_the_symbol() {
        // The magnitude is split, not the signed amount: `-5 / 100` is `0` with
        // a remainder of `-5`, which would otherwise print as `€0.-5`.
        assert_eq!(eur(-5).to_string(), "-€0.05");
        assert_eq!(eur(-150).to_string(), "-€1.50");
    }

    #[test]
    fn display_honours_the_currency_s_own_scale() {
        // BTC has eight decimals, so one satoshi is not one cent.
        assert_eq!(Money::new(1, Currency::BTC).to_string(), "₿0.00000001");
    }

    #[test]
    fn display_counts_width_in_characters_not_bytes() {
        // `€` is one column but three bytes. Measured in bytes — which is what
        // `pad_integral` does — this would come out two characters short, and a
        // column of euro amounts would sit ragged against a column of dollars.
        assert_eq!(format!("{:>10}", eur(150)), "     €1.50");
        assert_eq!(format!("{:>10}", usd(150)), "     $1.50");
    }

    #[test]
    fn display_lines_amounts_up_whatever_their_symbol() {
        let column: Vec<usize> = [eur(150), usd(150), Money::new(1, Currency::BTC)]
            .iter()
            .map(|amount| format!("{amount:>16}").chars().count())
            .collect();

        assert_eq!(column, vec![16, 16, 16]);
    }

    #[test]
    fn display_writes_the_plus_flag_before_the_symbol() {
        assert_eq!(format!("{:+}", eur(150)), "+€1.50");
        // The sign a negative amount already has is not doubled.
        assert_eq!(format!("{:+}", eur(-150)), "-€1.50");
    }

    #[test]
    fn display_survives_the_amount_with_no_positive_counterpart() {
        // `i64::MIN.abs()` overflows, so the impl uses `unsigned_abs`.
        assert!(eur(i64::MIN).to_string().starts_with("-€"));
    }
    // endregion

    // region: Storage encoding
    #[test]
    fn currency_discriminants_are_the_ones_already_in_the_database() {
        // These are the stored format. Renumbering them would silently reread
        // every existing row as a different currency.
        assert_eq!(Currency::EUR.as_u16(), 0);
        assert_eq!(Currency::USD.as_u16(), 1);
        assert_eq!(Currency::RUB.as_u16(), 2);
        assert_eq!(Currency::UAH.as_u16(), 3);
        assert_eq!(Currency::BTC.as_u16(), 4);
    }

    #[test]
    fn every_currency_round_trips_through_its_discriminant() {
        for currency in Currency::ALL {
            let decoded = Currency::try_from(currency.as_u16()).expect("a discriminant just made");
            assert_eq!(decoded, currency);
        }
    }

    #[test]
    fn an_unclaimed_discriminant_is_refused() {
        // A value from a hand-edited row or a newer schema; guessing would put
        // an amount in the wrong currency.
        let unknown = Currency::ALL.len() as u16;
        assert!(matches!(
            Currency::try_from(unknown),
            Err(MoneyError::UnknownCurrency(_))
        ));
    }

    #[test]
    fn all_lists_every_variant_exactly_once() {
        // `ALL` drives both decoding and the currency picker, so a variant
        // missing from it would be unreachable rather than merely absent.
        let mut codes: Vec<&str> = Currency::ALL.iter().map(|c| c.code()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), Currency::ALL.len());
    }
    // endregion

    // region: Codes
    #[test]
    fn from_code_ignores_case() {
        assert_eq!(Currency::from_code("usd"), Some(Currency::USD));
        assert_eq!(Currency::from_code("USD"), Some(Currency::USD));
        assert_eq!(Currency::from_code("Usd"), Some(Currency::USD));
    }

    #[test]
    fn from_code_refuses_a_code_no_currency_claims() {
        assert_eq!(Currency::from_code("GBP"), None);
        assert_eq!(Currency::from_code(""), None);
    }

    // endregion
}
