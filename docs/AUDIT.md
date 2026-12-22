# Ruhon audit

## Module map

| Module | Responsibility |
|---|---|
| `app` | Android UI, services, backup, tracker and reader integration |
| `data` | SQLDelight-backed repositories and persistent state |
| `domain` | Models, repository interfaces and interactor use cases |
| `source-api` | Public extension API |
| `source-local` | Local source implementation |
| `core:*` | Archive, common utilities, Metro and navigation foundations |
| `presentation-*` | Compose screens, widgets and shared presentation components |
| `i18n` | Base Android resources and Weblate translations |
| `rust` | UniFFI Rust core for CPU-sensitive data operations |

## CPU-heavy candidates

- Protobuf backup framing and entry counting in `app/src/main/java/eu/kanade/tachiyomi/data/backup/BackupStream.kt`; first Rust candidate.
- Backup restore/reconciliation in `BackupRestorer.kt`: repeated chapter and metadata joins; candidate after correctness benchmarks.
- Chapter synchronization and fetch-window calculations in `eu/kanade/domain/chapter/interactor/SyncChaptersWithSource.kt`.
- Library filtering/sorting and manga list derivation in presentation and domain library code.
- Chapter page image decoding in the reader and Coil/image decoder pipeline.
- Download queue cache and pending-deletion reconciliation.
- SQL queries and migration work; retain in SQLDelight rather than duplicate in Rust.
- XML/JSON parsing for tracker responses and extension metadata; remain Kotlin unless profiling proves a measurable gain.

## Rust port status

- `rust/` contains a UniFFI-exported backup frame scanner.
- Kotlin remains authoritative for protobuf payload decoding to preserve the exact serialized format.
- Rust and Kotlin share the same wire-framing vectors in tests.
- Benchmark: `cargo bench -p ruhon_core --bench backup`.

## FFI and release audit

- Rust exported operations do not throw across the FFI: invalid protobuf framing returns `entryCount = -1` and `metadataSize = -1`.
- `catch_unwind` converts Rust panics at the public UniFFI boundary into an invalid result; the exported function contains no `unsafe` blocks.
- UniFFI generated Kotlin is under `app/src/main/java/uniffi/ruhon_core/`.
- JNA and UniFFI classes are retained by release ProGuard rules.
- Native `libruhon_core.so` is copied into APK ABI directories by Gradle and verified by CI.
- Native ABIs: arm64-v8a, armeabi-v7a, x86 and x86_64.
- APK size must be measured from the release artifact after successful CI build; it cannot be measured locally until Android plugin resolution succeeds.
- Remote arm64-v8a release APK measured 37,214,821 bytes.
- The APK contains `lib/arm64-v8a/libruhon_core.so` (371,872 bytes).

## Tracker credentials still present

The fork retains these Mihon-era tracker OAuth/API client registrations until each provider is re-registered for `app.ruhon`:

| Tracker | Source |
|---|---|
| AniList | `data/track/anilist/AnilistApi.kt` |
| MyAnimeList | `data/track/myanimelist/MyAnimeListApi.kt` |
| Kitsu | `data/track/kitsu/KitsuApi.kt` |
| Shikimori | `data/track/shikimori/ShikimoriApi.kt` |
| Bangumi | `data/track/bangumi/BangumiApi.kt` |
| MangaUpdates | tracker integration; no OAuth client ID found in source |
| Comick | `data/track/comick/ComickApi.kt` |
| MangaBaka | `data/track/mangabaka/MangaBakaApi.kt` |
| Hikka | `data/track/hikka/HikkaApi.kt` |

Client registrations must be owned or approved by the Ruhon maintainer before public release. Values remain in source for compatibility and must not be copied into logs or documentation.
