//! Sets the userdata base directory (once, from Tauri's PathResolver).

pub fn Fn(Path:String) { let _ = super::Base::Const.set(Path); }
