# PostgreSQL extension release notes

## [1.0.4](https://github.com/abu-abbas/kilat/releases/tag/ext-postgres-1.0.4) · 2026-12-20

Minimum Kilat version `0.1.80` (the first Kilat with **Trust server certificate** and **Allow unencrypted connection** for PostgreSQL).

- A server on another machine must offer TLS with a certificate the operating system trusts, so the password cannot be read by a machine in the middle. Turn on **Trust server certificate** for a self-signed server you know, or **Allow unencrypted connection** for a server without TLS on a network you trust. A server on this computer (localhost) works as before.
- `COMMIT` or `ROLLBACK` typed in the editor now ends the transaction cleanly instead of failing on Kilat's savepoint and blocking the next writes.

## [1.0.3](https://github.com/abu-abbas/kilat/releases/tag/ext-postgres-1.0.3) · 2026-12-09

Minimum Kilat version `0.1.55`.

- Rebuilt with updated dependencies, including serde_json 1.0.157, which fixes security advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659) in the version used before. Nothing else changes.

## [1.0.2](https://github.com/abu-abbas/kilat/releases/tag/ext-postgres-1.0.2) · 2026-12-02

Minimum Kilat version `0.1.55`. Sort By on the data tab needs Kilat 0.1.73 and newer; with an older Kilat the extension keeps working without it.

- Supports Sort By on the data tab: the database sorts the whole PostgreSQL table by one or more columns (`ORDER BY`), together with the filter and paging. Kilat 0.1.73 or newer tells you to update this extension if it is older than this version.

## [1.0.1](https://github.com/abu-abbas/kilat/releases/tag/ext-postgres-1.0.1) · 2026-11-24

Minimum Kilat version `0.1.55`. The Explain analyze button appears in Kilat 0.1.63 and newer; older versions keep working without it.

- Adds EXPLAIN ANALYZE (`EXPLAIN (ANALYZE, BUFFERS)`) for the Explain analyze button in Kilat. The statement is run inside a transaction that is always rolled back, and your own open transaction is left untouched.

## [1.0.0](https://github.com/abu-abbas/kilat/releases/tag/ext-postgres-1.0.0) · 2026-11-24

Minimum Kilat version `0.1.55`.

- First signed PostgreSQL package for installation from Settings → Extensions.
- Connect to PostgreSQL, browse schemas and tables, and run SQL from Kilat.
