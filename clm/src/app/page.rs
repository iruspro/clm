//! Pages of the application, and the few things they all draw.

pub mod account;
pub mod accounts;
pub mod group;
pub mod help;
pub mod home;
pub mod journal;
pub mod summary;
pub mod transaction;

use ratatui::style::{Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::Block;

use crate::domain::money::Money;

/// Separates the per-currency totals of a group, or of a whole kind.
const TOTAL_SEPARATOR: &str = " · ";

/// A split's frame. The focused one is highlighted, so it is clear which split
/// the keys act on.
pub fn pane(title: String, focused: bool) -> Block<'static> {
    let border = if focused {
        Style::new().yellow()
    } else {
        Style::new().dark_gray()
    };

    Block::bordered()
        .title(Line::from(title).bold())
        .border_style(border)
}

/// Sums `amounts` per currency, in a stable order.
///
/// A list of accounts can hold several currencies, and those totals cannot be
/// added together — so each currency keeps its own.
pub fn totals(amounts: impl Iterator<Item = Money>) -> Vec<Money> {
    let mut totals: Vec<Money> = Vec::new();

    for amount in amounts {
        let running = totals
            .iter_mut()
            .find(|total| total.currency() == amount.currency());

        match running {
            // A total passing `i64` is not worth losing the line over; keep
            // the sum so far.
            Some(total) => *total = total.checked_add(amount).unwrap_or(*total),
            None => totals.push(amount),
        }
    }

    totals.sort_by_key(|total| total.currency().as_u16());
    totals
}

/// Totals as one column: `€1,234.00 · $500.00`.
pub fn show(totals: &[Money]) -> String {
    totals
        .iter()
        .map(Money::to_string)
        .collect::<Vec<_>>()
        .join(TOTAL_SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::money::Currency;

    /// An amount in `currency`, in minor units.
    fn money(amount: i64, currency: Currency) -> Money {
        Money::new(amount, currency)
    }

    #[test]
    fn amounts_of_one_currency_are_added_up() {
        let summed = totals([money(100, Currency::EUR), money(23, Currency::EUR)].into_iter());
        assert_eq!(summed, vec![money(123, Currency::EUR)]);
    }

    #[test]
    fn each_currency_keeps_its_own_total() {
        // They cannot be added together without a rate, so a list holding both
        // comes back as two totals rather than one.
        let summed = totals(
            [
                money(100, Currency::USD),
                money(200, Currency::EUR),
                money(50, Currency::USD),
            ]
            .into_iter(),
        );

        assert_eq!(summed.len(), 2);
        assert!(summed.contains(&money(150, Currency::USD)));
        assert!(summed.contains(&money(200, Currency::EUR)));
    }

    #[test]
    fn the_order_does_not_depend_on_what_came_first() {
        // Sorted by discriminant, so a redraw cannot shuffle the columns about
        // just because a different account was read first.
        let one = totals([money(1, Currency::BTC), money(1, Currency::EUR)].into_iter());
        let other = totals([money(1, Currency::EUR), money(1, Currency::BTC)].into_iter());

        assert_eq!(one, other);
        assert_eq!(one[0].currency(), Currency::EUR);
    }

    #[test]
    fn a_total_past_i64_keeps_the_sum_so_far() {
        // A line on screen is not worth losing to an overflow no real ledger
        // reaches; the running total stops rather than the draw failing.
        let summed = totals([money(i64::MAX, Currency::EUR), money(1, Currency::EUR)].into_iter());
        assert_eq!(summed, vec![money(i64::MAX, Currency::EUR)]);
    }

    #[test]
    fn show_separates_the_totals_it_is_given() {
        let text = show(&[money(100, Currency::EUR), money(200, Currency::USD)]);
        assert_eq!(text, "€1.00 · $2.00");
        assert_eq!(show(&[]), "");
    }
}
