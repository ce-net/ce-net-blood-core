# Contributing to `ce-net-blood-core`

Thank you for helping strengthen the open-source CE-Net Blood core! This package is pure, deterministic, and capability-free (`caps: []`) so every contributor can verify changes locally in seconds.

## 1. Install Blood `0.0.23`

Install the Blood `0.0.23` toolchain (macOS / Linux) and verify your version:

```sh
blood --version
# Expected: blood 0.0.23 (...)
```

If you are on a CE-Net node, `blood` is preinstalled at `~/.local/bin/blood`. For fresh workstations, follow the Blood release instructions to place `blood 0.0.23` on your `PATH`.

## 2. Run Verification Locally

Before opening a pull request, all three checks must pass with zero warnings or errors:

```sh
blood test --engine vm
blood check
blood lint
```

## 3. Coding & Security Standards

- **Keep `caps: []`**: Core logic must remain pure, deterministic, and free of host I/O or ambient authority.
- **Fail-closed by default**: Reject malformed hex, control characters, path traversal, expired tokens, and unverified delegations.
- **Constant-time comparisons**: Use `hex_eq_ct` / byte-level checks when comparing digests, keys, or tokens.
- **Test every edge case**: Add unit and adversarial regression tests in `src/tests.blood` for every new feature or security fix.

## 4. Submit a Pull Request

1. Fork or branch from `main`: `git checkout -b feat/your-change`.
2. Keep commits focused, descriptive, and passing `blood test --engine vm`, `blood check`, and `blood lint`.
3. Open a Pull Request on GitHub or `ce://git` with a clear summary of the change and the verified test output.

## 5. Publish to the CE-Net Capability Graph & Peer Review

To register a new capability or version on the live `ce://market` Capability Graph:

```sh
# 1. Submit your capability (starts at Community trust tier)
ce-market-cli contribute <capability_id> <ce://uri> <publisher_id> <64_char_digest_hex> "<short description>"

# 2. Obtain an independent peer review (self-review is rejected by trust.blood)
ce-market-cli review <capability_id> <independent_reviewer_id> <64_char_digest_hex> approve
```

Contributions that pass independent peer review promote up the `TrustTier` ladder (`Community -> Verified -> Audited`) and become discoverable across the CE-Net mesh.
