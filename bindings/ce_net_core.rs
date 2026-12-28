//! Drop-in safe Rust FFI bindings for `libce_net_core.a` (built by `blood 0.0.23`).
//!
//! ABI matches `ce_net_core` `@export("cenet_*")` symbols built with:
//! `blood build ce_net_core --release --opt 3 --emit staticlib --emit-header include/ce_net_core.h`

/// Typed route classification returned by [`route_kind`].
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RouteKind {
    Rejected = 0,
    Market = 1,
    Cell = 2,
    Site = 3,
    Files = 4,
    Repo = 5,
    App = 6,
}

impl RouteKind {
    /// Convert a raw C-ABI code into a [`RouteKind`] (fail-closed to [`RouteKind::Rejected`]).
    #[inline]
    pub const fn from_u8(code: u8) -> Self {
        match code {
            1 => Self::Market,
            2 => Self::Cell,
            3 => Self::Site,
            4 => Self::Files,
            5 => Self::Repo,
            6 => Self::App,
            _ => Self::Rejected,
        }
    }
}

#[link(name = "ce_net_core", kind = "static")]
unsafe extern "C" {
    pub fn cenet_is_valid_ce_uri(uri_ptr: *const u8, uri_len: usize) -> u8;
    pub fn cenet_scope_allows(
        granted_ptr: *const u8,
        granted_len: usize,
        required_ptr: *const u8,
        required_len: usize,
    ) -> u8;
    pub fn cenet_route_kind(uri_ptr: *const u8, uri_len: usize) -> u8;

    pub fn blood_last_trap_code() -> i32;
}

#[inline]
fn slice_ptr(s: &[u8]) -> (*const u8, usize) {
    if s.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (s.as_ptr(), s.len())
    }
}

/// Returns `true` iff `uri` is a valid canonical `ce://` URI.
#[inline]
pub fn is_valid_ce_uri(uri: &str) -> bool {
    let (ptr, len) = slice_ptr(uri.as_bytes());
    unsafe { cenet_is_valid_ce_uri(ptr, len) != 0 }
}

/// Returns `true` iff `granted` capability scope authorizes `required` scope (fail-closed).
#[inline]
pub fn scope_allows(granted: &str, required: &str) -> bool {
    let (gp, gl) = slice_ptr(granted.as_bytes());
    let (rp, rl) = slice_ptr(required.as_bytes());
    unsafe { cenet_scope_allows(gp, gl, rp, rl) != 0 }
}

/// Classify a `ce://` URI into its [`RouteKind`] (`RouteKind::Rejected` on any invalid/unsafe URI).
#[inline]
pub fn route_kind(uri: &str) -> RouteKind {
    let (ptr, len) = slice_ptr(uri.as_bytes());
    RouteKind::from_u8(unsafe { cenet_route_kind(ptr, len) })
}

/// Return the last Blood runtime trap code on the current thread (`0` = no trap).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
