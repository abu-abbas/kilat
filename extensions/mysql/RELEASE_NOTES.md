# MySQL extension release notes

## [1.0.6](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.6) · 2026-12-20

Minimum Kilat version `0.1.80` (the first Kilat with **Trust server certificate** and **Allow unencrypted connection** for MySQL).

- A server on another machine must offer TLS with a certificate the operating system trusts, and is never retried unencrypted on its own. Turn on **Trust server certificate** for a self-signed server you know, or **Allow unencrypted connection** for a server without TLS on a network you trust. A server on this computer (localhost) works as before.
- After `COMMIT`, `ROLLBACK` or DDL typed in the editor, the next change waits for Commit again. Before, it was saved at once and Rollback could not undo it.
- In a table without a primary key, the grid uses a unique index on NOT NULL columns as the key, and refuses to change a row it cannot tell apart from another one (rows that differ only in TEXT, BLOB or JSON columns) instead of changing the wrong one.

## [1.0.5](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.5) · 2026-12-09

Minimum Kilat version `0.1.55`.

- Rebuilt with updated dependencies, including serde_json 1.0.157, which fixes security advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659) in the version used before. Nothing else changes.

## [1.0.4](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.4) · 2026-12-02

Minimum Kilat version `0.1.55`. Sort By on the data tab needs Kilat 0.1.73 and newer; with an older Kilat the extension keeps working without it.

- Supports Sort By on the data tab: the database sorts the whole MySQL table by one or more columns (`ORDER BY`), together with the filter and paging. Kilat 0.1.73 or newer tells you to update this extension if it is older than this version.

## [1.0.3](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.3) · 2026-11-25

Minimum Kilat version `0.1.55`.

- Fixes encrypted connections to older MySQL 5.7 servers that require a TLS 1.2 DHE-RSA cipher. If a server offers TLS and the handshake fails, Kilat reports the error without retrying unencrypted.

## [1.0.2](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.2) · 2026-11-24

Minimum Kilat version `0.1.55`. The Explain analyze button appears in Kilat 0.1.63 and newer; older versions keep working without it.

- Adds EXPLAIN ANALYZE (`ANALYZE` on MariaDB) for the Explain analyze button in Kilat. The statement is run inside a transaction that is always rolled back, and your own open transaction is left untouched. Tables on a non-transactional engine (MyISAM) keep any changes.

## [1.0.1](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.1) · 2026-11-24

Minimum Kilat version `0.1.55`.

- Tables without a primary key can now be edited and have rows deleted in the data tab. The row is found again by every column that compares exactly; if several rows are identical, one of them changes. After editing a value, refresh before editing the same row again.
- Checked against MariaDB 10.11 as well as MySQL 8.0.

## [1.0.0](https://github.com/abu-abbas/kilat/releases/tag/ext-mysql-1.0.0) · 2026-11-24

Minimum Kilat version `0.1.55`.

- First signed MySQL package for installation from Settings → Extensions.
- Connect to MySQL and MariaDB, browse tables, and run SQL from Kilat.
