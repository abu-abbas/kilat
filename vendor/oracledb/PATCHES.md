# Vendored rust-oracledb

Copy of https://github.com/oracle/rust-oracledb at revision
`b1adfff18b7240bfbe82b5148c0f114c6471feb6` (crate `oracledb` 26.0.0-beta.7),
UPL-1.0 OR Apache-2.0 (see LICENSE.txt). Only `src/`, `doc/` (included by
`src/lib.rs` as rustdoc), the manifest and license files are kept; the
examples, tests and dev-dependencies were dropped.

## Local patches

1. **10G password verifier** (`src/messages/auth.rs`, `src/constants.rs`,
   `des` dependency in `Cargo.toml`). Upstream thin mode rejects accounts
   whose only password hash is the pre-11g DES one with
   `not implemented: password verifier type 0x939`. Such accounts still exist
   on databases that were upgraded from 10g and never had the password reset.
   The patch adds `VERIFIER_TYPE_10G`, the DES-based hash
   (`password_hash_10g`, checked against published SCOTT/TIGER,
   SYSTEM/MANAGER and SYS/CHANGE_ON_INSTALL values) and an AES-128 O5LOGON
   path (`generate_verifier_10g`; combo key via PBKDF2 when the server sends
   `AUTH_PBKDF2_CSK_SALT`, as 12c+ servers do, else MD5). The 10G hash is
   case-insensitive, so the
   user name and password are upper-cased.

When moving to a newer upstream revision, re-apply these patches (search for
"Patched (gpui-like-toad)") or drop them if upstream gains 10G support.

2. **Authentication metadata validation** (`src/messages/auth.rs`,
   `validate_server_params`). Upstream `unwrap()`s the server's
   `AUTH_SESSKEY`, `AUTH_VFR_DATA`, `AUTH_PBKDF2_*` values, so a garbled or
   hostile response panicked or ran an unbounded PBKDF2. They are now checked
   (present, hex, AES block multiple, iteration counts 1..=10,000,000) when
   the verifier response is parsed, and a bad value is a normal connect
   error. Unit tests only; not run against a real server.

3. **Received byte counter** (`src/transport.rs`, `src/client/mod.rs`,
   `src/connection/conn_impl.rs`, `src/connection/mod.rs`). The transport
   counts the bytes it reads from the socket and `Connection::bytes_received`
   returns the total. Kilat's opt-in timing log divides a fetch's bytes by
   its wait to tell a slow link (bandwidth) apart from slow round trips.
   No behaviour change.

4. **Malformed server data is an error, not a crash** (`src/json.rs`,
   `src/read_buffer.rs`, `src/ora_type/{number,timestamp,interval_ds,interval_ym}.rs`,
   `src/dbobject/object.rs`, `src/transport.rs`, `src/messages/auth.rs`,
   `src/client/mod.rs`, `src/vector.rs`, `src/db_value.rs`). Upstream decodes what the server sends without
   checking its shape, so a broken or hostile server (or anyone in the
   middle of a plain `tcp` connection) could crash Kilat:
   - the OSON (JSON) decoder recursed without limit, so a container whose
     child pointed back at itself overflowed the stack; nesting is now
     bounded (`OSON_MAX_DEPTH`) and an unknown field id is an error;
   - DATE/TIMESTAMP, NUMBER, BINARY_FLOAT/DOUBLE and interval values were
     indexed without a length check; `FromBuf::valid` now checks the shape
     before `from_buf` runs on server bytes (`read_value` and object
     attributes);
   - a packet header announcing fewer bytes than the header itself
     panicked in `Packet::new`; it is now a dead connection;
   - an `AUTH_SESSKEY` that passed patch 2 but was shorter than the offsets
     the key derivation slices at (16 bytes on the 10G MD5 path or 11g/12c)
     is refused;
   - a redirect from a `tcps` listener to a plain `tcp` address is refused.
   - element counts of vectors and arrays (`src/vector.rs`, `src/db_value.rs`)
     reserve at most `PREALLOCATE_MAX` elements ahead, so a bogus count
     cannot reserve gigabytes and abort the process.
   Unit tests only (`malformed_tests`, `short_session_keys_are_refused`).
