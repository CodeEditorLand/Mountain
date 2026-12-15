//! Sets the localhost plugin base URL (once, at startup).

pub fn Fn(URL:String) { let _ = super::URL.set(URL); }
