# ce-net-blood-core (`ce_net_core`)

Pure, fail-closed, C-ABI FFI-ready Blood `v0.0.23` core primitives for `ce://` routing, Ed25519 capability chains, Capability Graph trust, and AI delegation governance (`caps: []`).

## Architecture Overview

`ce_net_core` is the zero-capability (`caps: []`) kernel shared across CE-Net services, browsers, and mesh nodes. Every operation is deterministic, side-effect free, and fail-closed:

- **Addressing, Contract & Routing (`uri`, `contract`, `router`)**: Parses and canonicalizes `ce://` URIs, enforces the formal `ce://` Protocol Contract (blocking loopback `127.0.0.1:7780` leaks and raw HTTP, upgrading leaks deterministically, and verifying PQC+capability+digest transport envelopes), and resolves mesh vs. global `market.ce-net.com` routes while rejecting traversal and spoofed hosts.
- **Capabilities & Governance (`cap`, `governor`)**: Verifies Ed25519 capability envelopes, multi-hop attenuation chains, revocations, `TrustedBossCeo`-only delegation, worker sandboxing, and personal-signature locks.
- **Integrity, Graph & Trust (`integrity`, `graph`, `trust`)**: Validates BLAKE3/SHA-256 content receipts, replay nonces, acyclic Capability Graph dependencies, and peer-reviewed `TrustTier` promotion (blocking self-review).
- **Wire & FFI (`wire`, `ffi`)**: Encodes/decodes typed JSON cell envelopes and exports C-ABI `cenet_*` symbols for Rust and C hosts.

## Quickstart

```sh
blood test --engine vm
```

Run the full local verification suite:

```sh
blood test --engine vm && blood check && blood lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/uri.blood` | `parse_uri`, `canonicalize` | Strict `ce://` URI parser & canonicalizer with traversal rejection |
| `src/contract.blood` | `ContractError`, `is_loopback_router_leak`, `enforce_native_ce_uri`, `upgrade_router_leak_to_ce`, `CeTransportEnvelope`, `verify_contract_envelope` | Formal `ce://` Protocol Contract: loopback leak rejection/upgrade, raw HTTP prohibition & PQC/cap/digest envelope verification |
| `src/cap.blood` | `CapToken`, `scope_matches`, `verify_attenuation`, `verify_chain`, `verify_chain_strict`, `is_revoked` | Capability scopes, expiry, multi-hop attenuation, constant-time hex & revocation |
| `src/router.blood` | `RouteKind`, `RouteDecision`, `resolve_route`, `route_kind_code` | Global + local mesh `ce://` router with strict host validation |
| `src/integrity.blood` | `ContentReceipt`, `ReplayCheck`, `verify_content_receipt`, `is_fresh_request` | Content-addressed digest receipts & replay-nonce freshness (`MAX_FUTURE_SKEW_S`) |
| `src/graph.blood` | `CapNode`, `CapEdge`, `find_dependencies`, `has_cycle`, `find_providers` | Directed Capability Graph, Kahn's cycle detection & trust-ranked provider lookup |
| `src/trust.blood` | `TrustTier`, `ReviewAttestation`, `Contribution`, `evaluate_trust`, `can_auto_execute` | Open contribution trust ladder (`Unverified`..`Root`) blocking self-review |
| `src/governor.blood` | `AgentRole`, `IsolationProfile`, `DelegationRequest`, `is_personal_lock_scope`, `authorize_delegation` | Fail-closed Boss/CEO capability governor & AI isolation enforcer |
| `src/wire.blood` | `CellCallReq`, `CellCallResp`, `CellError`, `StateRecord` | Typed `@derive(std.Json)` cell wire & `state.store` envelopes with key-traversal guard |
| `src/ffi.blood` | `cenet_is_valid_ce_uri`, `cenet_scope_allows`, `cenet_route_kind` | C-ABI `@export` surface (`ffi: Ffi { symbols: ["cenet_*"] }`) |
| `src/tests.blood` | 34 VM unit & adversarial tests | Full regression suite covering every module & security boundary |
| `tools/verify-all-4-cores/` | `verify_all_4_cores` pure Blood CLI | Unified pure Blood 4-core verifier (`blood test --engine vm`, `check`, `lint`, optional staticlib) |

## FFI & Integration Guide

### Build Static Library & C Header

```sh
blood build ce_net_core --release --opt 3 \
  --emit staticlib --emit-header include/ce_net_core.h \
  -o dist/libce_net_core.a
```

### Rust Integration

Drop-in Rust bindings live in `bindings/`:

- **`bindings/ce_net_core.rs`**: Safe Rust wrappers (`is_valid_ce_uri`, `scope_allows`, `route_kind`, `RouteKind`, `last_trap_code`) over `libce_net_core.a`.
- **`bindings/build_rs_snippet.rs`**: Drop-in `build.rs` supporting prebuilt `CE_NET_CORE_LIB_DIR` or on-demand `blood build ce_net_core --release --opt 3 --emit staticlib`.

### Blood Package Integration

Pure Blood cells can depend on `ce_net_core` directly as a `Dep` in `package.blood` with zero FFI overhead.

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.23` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
