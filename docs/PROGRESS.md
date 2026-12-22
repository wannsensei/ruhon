# Progress

## Completed

- Repository audit and CPU-heavy module inventory.
- Ruhon application identity and `app.ruhon` application ID.
- Updater disabled by default and for every distribution.
- Rust UniFFI backup-frame foundation and benchmark.
- Android NDK/cargo-ndk Gradle integration for all configured APK ABIs.
- GitHub Actions Rust, NDK, signing fallback and arm64 APK Rust-library checks.
- Signing instructions.
- Rust benchmark target compiles and Rust formatting, clippy and tests pass locally.

## In progress

- Generate Android-specific `libruhon_core.so` and add the runtime backup call after Gradle plugin resolution is available.

## Verification

- Rust formatting, clippy and unit tests pass locally.
- Gradle verification is blocked locally: plugin `com.mikepenz.aboutlibraries.plugin.android:15.3.0` could not be resolved in repeated builds. CI setup steps are configured to install Rust and the Android NDK.
- APK assembly and arm64 APK inspection are not available until Gradle plugin resolution succeeds.
- Device/emulator behavior has not been checked; an Android device or emulator is required.

## Failures

- None recorded yet.
