//! # Track::Declaration::Claims::Table: domain name to the ordered rows that domain claims.

use std::collections::BTreeMap;

/// Domain name to the ordered `(method, kind)` rows that domain claims.
pub type Type = BTreeMap<String, Vec<(String, String)>>;
