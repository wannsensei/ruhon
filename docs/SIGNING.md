# Signing Ruhon release APKs

## Create a keystore

```bash
keytool -genkeypair \
  -v \
  -keystore ruhon-release.jks \
  -alias ruhon \
  -keyalg RSA \
  -keysize 4096 \
  -validity 36500
```

Keep the keystore and both passwords outside the repository.

## Encode the keystore

```bash
base64 -w0 ruhon-release.jks > ruhon-release.jks.base64
```

## Add GitHub Actions secrets

In the repository settings, create:

- `RUHON_KEYSTORE_BASE64`: the complete base64 text.
- `RUHON_KEYSTORE_PASSWORD`: the keystore password.
- `RUHON_KEY_ALIAS`: the key alias, for example `ruhon`.
- `RUHON_KEY_PASSWORD`: the key password.

Delete local copies of the base64 file and keystore when they are no longer needed.

GitHub Actions uses the configured release key when all four secrets are present. If they are absent or incomplete, the workflow builds with the Android debug key and prints a warning. Never commit a keystore, password or base64-encoded keystore.
