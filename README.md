# ce-net-blood-core (`ce_net_core`)

Globally reusable, C-ABI FFI-ready native Blood `v0.0.23` core primitives for `ce-net` (`caps: []` — zero host capabilities required, pure & deterministic).

## Modules

- `src/uri.blood` (`ce_net_core.uri`): Native `ce://` URI parser and canonicalizer supporting `ce://cell/<api>/<op>`, `ce://site/<slug>[/<path>]`, `ce://files/<path>`, `ce://repo/<name>[/<path>]`, and `ce://<app>[/<path>]`, with strict scheme/host validation and path-traversal rejection.
- `src/cap.blood` (`ce_net_core.cap`): Native Ed25519 capability token envelope (`CapToken`, `@derive(std.Json)`), structured scope matching (`net.scale:*`, `host.room:read`, `*:*`), fail-closed expiry/validity checks, parent->child attenuation verification, and multi-hop chain + revocation verification (`verify_chain`, `verify_chain_strict`, `is_revoked`).
- `src/router.blood` (`ce_net_core.router`): Native global `ce://` mesh router (`resolve_route`, `route_kind_code`) supporting `ce://market` (global + local mesh), `ce://cell/<api>/<op>`, `ce://site/<slug>`, `ce://files/<path>`, `ce://repo/<name>`, and `ce://<app>`, with fail-closed rejection of unsafe/unknown schemes and missing mesh peers.
- `src/wire.blood` (`ce_net_core.wire`): Typed `ce-net` cell call wire envelopes (`CellCallReq`, `CellCallResp`, `CellError`) and scoped `state.store` record envelope (`StateRecord`) with `@derive(std.Json)` encoding/decoding and strict invariant validation.
- `src/ffi.blood` (`ce_net_core.ffi`): C-ABI exports (`cenet_is_valid_ce_uri`, `cenet_scope_allows`, `cenet_route_kind`) for staticlib/cdylib linking from Rust or C (`package.blood`: `ffi: Ffi { symbols: ["cenet_*"] }`).
- `src/tests.blood` (`ce_net_core.tests`): Unit tests covering URI parsing/canonicalization/rejection, capability authorization/attenuation/multi-hop chains/revocation, mesh router resolution, JSON wire round-trips, and C-ABI FFI exports.

## Rust FFI Bindings

Drop-in Rust bindings matching `dungeon-blood-kernel`:
- `bindings/ce_net_core.rs`: Safe Rust wrappers (`is_valid_ce_uri`, `scope_allows`, `route_kind`, `RouteKind`, `last_trap_code`) over `libce_net_core.a`.
- `bindings/build_rs_snippet.rs`: Drop-in `build.rs` supporting prebuilt `CE_NET_CORE_LIB_DIR` or on-demand `blood build ce_net_core --release --opt 3 --emit staticlib`.

## Verify

```sh
blood test --engine vm
blood check
blood lint
```
