# Android Studio

Android Studio is a SigmaOS component providing a functional domain model for `android-studio2` with validated state, deterministic storage, and typed errors.

## Description

Android Studio IDE compatibility layer for SigmaOS

## Domain model

- `IDE` — domain entity

## API

- `new()`

## Testing

```sh
cargo test
```

Tests are deterministic, isolated, and self-validating.
