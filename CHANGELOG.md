# Changelog

## Unreleased

### Added

- Add IDE manager CLI (2026-12-07, `d895d6f`)
- Implement IDE modules; fix lib.rs typos and config name (2026-12-06, `4597d1f`)

### Fixed

- bail on project with no active target instead of type error (2026-12-08, `a0d265f`)
- handle project with no targets instead of panicking on active() (2026-12-08, `af5d657`)
- Fix clippy field_reassign_with_default in plugins cmd (2026-12-07, `8ef30b2`)
- declare thiserror dep + minimal main entry for scaffold build (2026-11-17, `9522f35`)

### Changed

- scope Path import to test module (2026-12-07, `0d89f55`)
- clippy fixes in plugin tests (unused mut, ptr_arg) (2026-12-07, `0db8fe9`)
- Clippy cleanups: drop dead Buffer::load, add is_empty (2026-12-06, `1c63568`)
