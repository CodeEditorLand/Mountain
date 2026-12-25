//! # LibraryMountain::Test::WebviewNative::Contract: static native-webview gates
//!
//! Each child owns one test. These read Mountain source text and run without a
//! live app, WebView2 or a window.

#[path = "Contract/Builder_Disables_Browser_Accelerators.rs"]
pub mod Builder_Disables_Browser_Accelerators;

#[path = "Contract/Windows_Disables_Default_Context_Menus.rs"]
pub mod Windows_Disables_Default_Context_Menus;

#[path = "Contract/Every_Webview_Window_Uses_Native_Policy.rs"]
pub mod Every_Webview_Window_Uses_Native_Policy;

#[path = "Contract/Native_Menus_Have_No_Browser_Items.rs"]
pub mod Native_Menus_Have_No_Browser_Items;
