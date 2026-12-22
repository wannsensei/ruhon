# Progress

## Completed

- Repository audit and CPU-heavy module inventory.
- Ruhon application identity and `app.ruhon` application ID.
- Updater disabled by default and for every distribution.
- Rust UniFFI backup-frame foundation and benchmark.
- Android NDK/cargo-ndk Gradle integration for all configured APK ABIs.
- GitHub Actions Rust, NDK, signing fallback and arm64 APK Rust-library checks.
- Signing instructions.

## In progress

- Add a runtime call from backup metadata parsing to Rust while retaining Kotlin decoding compatibility.

## Verification

- Rust formatting, clippy and unit tests pass locally.
- Gradle verification is blocked locally: plugin `com.mikepenz.aboutlibraries.plugin.android:15.3.0` could not be resolved and the Gradle daemon was killed on an earlier retry. CI setup steps are configured to install Rust and the Android NDK.
- APK assembly and arm64 APK inspection are not available until Gradle plugin resolution succeeds.
- Device/emulator behavior has not been checked; an Android device or emulator is required.

## Failures

- None recorded yet.
