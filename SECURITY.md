# Security

Please report security problems privately. Use **Report a vulnerability** on the repository's [Security tab](https://github.com/SilverCrocus/OpenMacro/security). Include what you found and how to reproduce it. You'll get a reply as soon as possible.

## Where data goes

- The diary and profile live on your device. OpenMacro has no account server. Manual backups and CSV files contain private information. Store them securely.
- **More → Privacy** explains optional network features, including map tiles and directions. Android users can also manage Health Connect.
- **More → AI logging** ties access to one service on the device. The app stores the key separately from the diary in a folder excluded from automatic backup. The service receives your key for authentication, along with submitted content or an example when you select **Test**. A second opinion can resend a photo for up to a day. Turning off AI cancels pending retries. It cannot recall a request that has already left the device.
- OpenMacro backup files exclude keys, pending photos, AI configuration and Health Connect settings. Restoring an older backup leaves device connections alone.
- The direct-download Android app checks GitHub Releases for updates. The Play build leaves updates to the store.

## Verify an Android download

Download the APK and `SHA256SUMS` from the **same [GitHub release](https://github.com/SilverCrocus/OpenMacro/releases)**. Compare the hash of your file to its line in `SHA256SUMS`. With Android SDK Build Tools, also verify the signature. For example, from the download directory on macOS or Linux use the following commands for the 0.13.0 phone APK.

```sh
apk=openmacro-0.13.0-arm64-v8a.apk
shasum -a 256 "$apk"
apksigner verify --print-certs "$apk"
```

The SHA-256 fingerprint of the **signing certificate** for the GitHub APKs is `6866357359aceaae0a21c79435a4efd3e0c8bfc6ad78af099176869992765d32`. Each APK has its own file hash. The signing identity stays the same between these updates. If verification fails, keep the installed app and recheck the source of the download.

## Upgrading from 0.11.0

- The GitHub APK now uses the Android release variant. Android debugging is disabled. Version 0.12.0 opts out of Android cloud backups. Device transfer behaviour can [vary by manufacturer](https://developer.android.com/identity/data/autobackup). Keep a separate, private JSON backup before changing devices.
- Previous AI access needs fresh consent for the selected service. Review the destination under **More → AI logging**. Changing a custom address requires approval again.
- Barcode matching starts on the device. If you choose **Check online** after a miss, Open Food Facts receives the code and your IP address. Camera frames stay local for barcode decoding.
