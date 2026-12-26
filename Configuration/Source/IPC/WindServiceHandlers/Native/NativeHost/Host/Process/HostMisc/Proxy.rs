//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy: nativeHost proxy and registry atoms
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one proxy helper.
//! - `Proxy_Bypass`, `Env_Proxy`, `Reg_Query_Rows` and `Windows_Proxy_Settings`
//!   are pure parsing/matching helpers (unit-tested on every host);
//!   `Reg_Query_Key` is the Windows `reg query` runner.
//! - Windows system proxy resolution reads the per-user IE/WinINET settings
//!   (`HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings`)
//!   through `reg query`, so `Read_Proxy_Config_With_Package` and
//!   `Resolve_Proxy_With_Package` answer real Windows proxy data. Proxy
//!   environment variables (and `NO_PROXY`/`no_proxy`) win over the registry;
//!   `ProxyServer` userinfo credentials are stripped from resolved entries and
//!   reported as `username`/`password` on enabled `platform` endpoints.
//! - `AutoConfigURL` is classified (`none`/`http`/`https`/`file`/`invalid`) and
//!   reported; it is never fetched or evaluated. WPAD discovery reports `{
//!   "state": "unsupported" }` because no DHCP/DNS probe runs.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//! - No PAC JavaScript engine and no WPAD probe: evaluating `FindProxyForURL`
//!   would need a JavaScript runtime or a network/DHCP dependency that this
//!   crate does not carry.

pub mod Read_Proxy_Config_With_Package;

pub mod Scutil_Proxy_Output;

pub mod Scutil_Proxy_Fields;

pub mod Proxy_Entries;

pub mod Resolve_Proxy_With_Package;

pub mod Reg_Query_Value;

pub mod Windows_Get_String_Reg_Key;

pub mod Proxy_Bypass;

pub mod Env_Proxy;

pub mod Reg_Query_Rows;

pub mod Windows_Proxy_Settings;

#[cfg(windows)]
pub mod Reg_Query_Key;
