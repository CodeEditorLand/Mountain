//! # Track::Predicate::Forms::Fn: the predicate forms one expression states, with no effect-claim table.

use crate::Track::Declaration::Claims::Table::Type as Table;
use super::With::Fn as With;
use super::super::Enum::Type as Predicate;

/// The predicate forms one expression states, with no effect-claim table.
pub fn Fn(Expression:&syn::Expr) -> Predicate {
	With(Expression, &Table::new())
}
