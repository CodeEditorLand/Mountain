//! # Track::Declaration::Claims::Table: domain name to the ordered rows that domain claims.

/// Domain name to the ordered `(method, kind)` rows that domain claims.
pub type ClaimsTable = BBTreeMap<String, Vec<(String, String)>>;

use bbtree::unsync::BBTreeMap;
