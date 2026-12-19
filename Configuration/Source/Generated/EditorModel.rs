//! # Editor::Model: the generated editor position projection
//!
//! ## Contract
//!
//! - `Position`: a line/column pair (`line_number`, `column`), both `u32`.
//! - `with(<Line>, <Column>) -> Position`: returns the receiver unchanged
//!   when both values match, otherwise a new `Position` with the given
//!   values.
//! - `delta(<LineDelta>, <ColumnDelta>) -> Position`: adds the deltas with
//!   saturating addition and clamps each coordinate to at least 1.
//! - `equals`, `is_before`, `is_before_or_equal`, `compare`: compare
//!   positions by line and column (equality and ordering).
//! - `MUST NOT` be edited by hand: `build.rs` writes this file from the
//!   editor plan (mechanism: generated output).
//!
//! ## Limits
//!
//! - `to_json` returns a `Position`, not serialized JSON.
//! - `compare` casts `u32` coordinates to `i32`, so coordinates above
//!   `i32::MAX` wrap.
//! - Coordinates are not validated as nonzero; `with` accepts any `u32`.
//! - `UNSUPPORTED` names only the refused member (`is_iposition`).
//!
//! Cohesive mechanism: `Position` and its free helper functions are one
//! generated projection of the editor position type.

/// A line and column in an editor document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    /// Line number.
    pub line_number: u32,
    /// Column number.
    pub column: u32,
}
impl Position {
    /// Returns `self` unchanged when both values match, otherwise a new
    /// `Position` with `new_line_number` and `new_column`.
    pub fn with(&self, new_line_number: u32, new_column: u32) -> Position {
        if ((new_line_number == self.line_number) && (new_column == self.column)) {
            return self.clone();
        } else {
            return Position {
                line_number: new_line_number,
                column: new_column,
            };
        }
    }
    /// Returns a copy with the current line and column unchanged.
    pub fn with_default(&self) -> Position {
        self.with(self.line_number, self.column)
    }
    /// Adds the deltas with saturating addition, clamping each coordinate to
    /// at least 1.
    pub fn delta(&self, delta_line_number: u32, delta_column: u32) -> Position {
        return self
            .with(
                ::core::cmp::max(
                    1,
                    (self.line_number).saturating_add(delta_line_number),
                ),
                ::core::cmp::max(1, (self.column).saturating_add(delta_column)),
            );
    }
    /// Returns `delta(0, 0)`: unchanged when both coordinates are at least 1,
    /// otherwise clamped to 1.
    pub fn delta_default(&self) -> Position {
        self.delta(0, 0)
    }
    /// Returns `true` when both positions have the same line and column.
    pub fn equals(&self, other: &Self) -> bool {
        return equals(
            ::core::option::Option::Some((self).clone()),
            ::core::option::Option::Some((other).clone()),
        );
    }
    /// Returns `true` when `self` sorts before `other` by line, then column.
    pub fn is_before(&self, other: &Self) -> bool {
        return is_before(self, other);
    }
    /// Returns `true` when `self` sorts before or equal to `other` by line,
    /// then column.
    pub fn is_before_or_equal(&self, other: &Self) -> bool {
        return is_before_or_equal(self, other);
    }
    /// Returns a copy of the position.
    pub fn clone(&self) -> Position {
        return Position {
            line_number: self.line_number,
            column: self.column,
        };
    }
    /// Formats the position as `(<line>,<column>)`.
    pub fn to_string(&self) -> String {
        return ::std::format!(
            "{}{}", ::std::format!("{}{}", ::std::format!("{}{}", ::std::format!("{}{}",
            "(", self.line_number), ","), self.column), ")"
        );
    }
    /// Returns a copy of the position; the return type is `Position`, not
    /// serialized JSON.
    pub fn to_json(&self) -> Position {
        return Position {
            line_number: self.line_number,
            column: self.column,
        };
    }
    /// The members this projection refused, by their Rust name.
    ///
    /// A refusal is part of the API: a reader can see which
    /// upstream behaviour has no native counterpart yet instead of
    /// assuming the generated type is complete.
    pub const UNSUPPORTED: &[&str] = &["is_iposition"];
}
/// Compares two optional positions: both `None` is `true`, exactly one
/// `None` is `false`, and two `Some` positions compare by line and column.
pub fn equals(
    a: ::core::option::Option<Position>,
    b: ::core::option::Option<Position>,
) -> bool {
    if ((a).is_none() && (b).is_none()) {
        return true;
    }
    return (((!((a).is_none()) && !((b).is_none()))
        && (match (a).as_ref() {
            Some(Value) => Value.line_number,
            None => Default::default(),
        }
            == match (b).as_ref() {
                Some(Value) => Value.line_number,
                None => Default::default(),
            }))
        && (match (a).as_ref() {
            Some(Value) => Value.column,
            None => Default::default(),
        }
            == match (b).as_ref() {
                Some(Value) => Value.column,
                None => Default::default(),
            }));
}
/// Returns `true` when `a` sorts before `b` by line, then column.
pub fn is_before(a: &Position, b: &Position) -> bool {
    if (a.line_number < b.line_number) {
        return true;
    }
    if (b.line_number < a.line_number) {
        return false;
    }
    return (a.column < b.column);
}
/// Returns `true` when `a` sorts before or equal to `b` by line, then
/// column.
pub fn is_before_or_equal(a: &Position, b: &Position) -> bool {
    if (a.line_number < b.line_number) {
        return true;
    }
    if (b.line_number < a.line_number) {
        return false;
    }
    return (a.column <= b.column);
}
/// Compares by line, then column, returning the line difference unless lines
/// are equal, in which case the column difference.
pub fn compare(a: &Position, b: &Position) -> i32 {
    let a_line_number = (a.line_number as i32);
    let b_line_number = (b.line_number as i32);
    if (a_line_number == b_line_number) {
        let a_column = (a.column as i32);
        let b_column = (b.column as i32);
        return (a_column - b_column);
    }
    return (a_line_number - b_line_number);
}
/// Returns a copy of `pos`.
pub fn lift(pos: &Position) -> Position {
    return Position {
        line_number: pos.line_number,
        column: pos.column,
    };
}

