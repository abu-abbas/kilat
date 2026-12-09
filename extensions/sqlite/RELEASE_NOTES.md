# SQLite extension release notes

## [1.0.2](https://github.com/abu-abbas/kilat/releases/tag/ext-sqlite-1.0.2) · 2026-12-09

Minimum Kilat version `0.1.52`.

- Rebuilt with updated dependencies, including serde_json 1.0.157, which fixes security advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659) in the version used before. Nothing else changes.

## [1.0.1](https://github.com/abu-abbas/kilat/releases/tag/ext-sqlite-1.0.1) · 2026-12-02

Minimum Kilat version `0.1.52`. Sort By on the data tab needs Kilat 0.1.73 and newer; with an older Kilat the extension keeps working without it.

- Supports Sort By on the data tab: the database sorts the whole SQLite table by one or more columns (`ORDER BY`), together with the filter and paging. Kilat 0.1.73 or newer tells you to update this extension if it is older than this version.

## [1.0.0](https://github.com/abu-abbas/kilat/releases/tag/ext-sqlite-1.0.0) · 2026-11-23

Minimum Kilat version `0.1.52`.

- First signed SQLite package for installation from Settings → Extensions.
- Open local SQLite files, browse tables and run SQL. Edit data when the connection allows writes.
