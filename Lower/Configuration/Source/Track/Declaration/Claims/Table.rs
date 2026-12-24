//! # Track::Declaration::Claims::Table: domain name to the ordered rows that domain claims.

/// Domain name to the ordered `(method, kind)` rows that domain claims.
pub type Type = BTreeMap<String, Vec<(String, String)>>;

use std::collections::BTreeMap;
