# Changelog

All notable changes to `ce-net-blood-core` (`ce_net_core`) are documented in this file.

## [0.4.0] - 2026-12-28

### Security Hardening (`fb1b5e3`)
- **`governor.blood`**: Fixed personal-signature lock and target bypasses in `authorize_delegation` and `is_personal_lock_scope`.
- **`cap.blood`**: Hardened hex validation (`is_valid_hex`, constant-time comparisons) and multi-hop revocation checks.
- **`integrity.blood`**: Hardened replay-nonce freshness and timestamp skew validation (`MAX_FUTURE_SKEW_S`).
- **`router.blood`**: Hardened host validation to prevent spoofed or malformed mesh peer routing.
- **`wire.blood`**: Blocked key traversal in `StateRecord` and wire envelope validation.
- Added comprehensive adversarial regression tests in `src/tests.blood` (30/30 VM tests passing).

### Added (`5775347`)
- **`governor.blood`**: Fail-closed Boss/CEO capability governor and AI isolation enforcer (`AgentRole`, `IsolationProfile`, `DelegationRequest`, `GovError`, `is_personal_lock_scope`, `authorize_delegation`). Enforces `TrustedBossCeo`-only delegation, blocks worker minting and unsandboxed workers, and enforces personal-signature locks.

## [0.3.0] - 2026-12-28

### Added (`8a45305`)
- **`graph.blood`**: Directed Capability Graph (`CapNode`, `CapEdge`, `find_dependencies`, Kahn's `has_cycle`, trust-ranked `find_providers`).
- **`trust.blood`**: Open contribution trust system (`TrustTier`, `ReviewAttestation`, `Contribution`, `evaluate_trust`, `can_auto_execute`) with strict self-review rejection.

## [0.2.0] - 2026-12-28

### Added (`0fdf26e`)
- **`integrity.blood`**: Content-addressed receipt verification (`DigestKind`, `ContentReceipt`, `verify_content_receipt`) and replay-nonce protection (`ReplayCheck`, `is_fresh_request`).

## [0.1.0] - 2026-12-28

### Added (`220b577`)
- Initial pure Blood `v0.0.23` (`caps: []`) implementation:
  - `uri.blood`: Native `ce://` URI parser and canonicalizer.
  - `cap.blood`: Ed25519 capability token envelope, scope matching, attenuation, and multi-hop chain verification.
  - `router.blood`: Global `ce://` mesh router.
  - `wire.blood`: Typed JSON cell call and `state.store` envelopes.
  - `ffi.blood` & `bindings/`: C-ABI exports (`cenet_*`) and drop-in Rust bindings.
