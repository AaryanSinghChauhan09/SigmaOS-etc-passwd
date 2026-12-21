# Changelog

## Unreleased

### Added

- Add /etc/gshadow parsing to accounts module (2026-12-06, `d2f6fa3`)
- Add persistent store and CLI over the component model (2026-12-06, `c45f5df`)

### Changed

- Drop unused CRUD store; lib exposes real account parsers (2026-12-07, `fde6a2c`)
- Parse real /etc/passwd, /etc/shadow, /etc/group (2026-12-06, `83c9ef7`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `3813ba5`)
