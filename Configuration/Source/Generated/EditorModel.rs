#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub line_number: u32,
    pub column: u32,
}
impl Position {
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
    /// The upstream defaults, applied in one call.
    pub fn with_default(&self) -> Position {
        self.with(self.line_number, self.column)
    }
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
    /// The upstream defaults, applied in one call.
    pub fn delta_default(&self) -> Position {
        self.delta(0, 0)
    }
    pub fn equals(&self, other: &Self) -> bool {
        return equals(
            ::core::option::Option::Some((self).clone()),
            ::core::option::Option::Some((other).clone()),
        );
    }
    pub fn is_before(&self, other: &Self) -> bool {
        return is_before(self, other);
    }
    pub fn is_before_or_equal(&self, other: &Self) -> bool {
        return is_before_or_equal(self, other);
    }
    pub fn clone(&self) -> Position {
        return Position {
            line_number: self.line_number,
            column: self.column,
        };
    }
    pub fn to_string(&self) -> String {
        return ::std::format!(
            "{}{}", ::std::format!("{}{}", ::std::format!("{}{}", ::std::format!("{}{}",
            "(", self.line_number), ","), self.column), ")"
        );
    }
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
pub fn is_before(a: &Position, b: &Position) -> bool {
    if (a.line_number < b.line_number) {
        return true;
    }
    if (b.line_number < a.line_number) {
        return false;
    }
    return (a.column < b.column);
}
pub fn is_before_or_equal(a: &Position, b: &Position) -> bool {
    if (a.line_number < b.line_number) {
        return true;
    }
    if (b.line_number < a.line_number) {
        return false;
    }
    return (a.column <= b.column);
}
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
pub fn lift(pos: &Position) -> Position {
    return Position {
        line_number: pos.line_number,
        column: pos.column,
    };
}

