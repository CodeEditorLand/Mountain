//! # Track::Predicate::Forms::Fn: the predicate forms one expression states, with no effect-claim table.

/// The predicate forms one expression states, with no effect-claim table.
pub fn Fn(Expression:&syn::Expr) -> Predicate {

	With(Expression, &Table::new())
}

use crate::Track::Declaration::Claims::Table::ClaimsTable as Table;

use super::{super::Enum::TrackPredicateType as Predicate, With::Fn as With};
