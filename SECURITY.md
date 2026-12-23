# Security

Report security issues privately through [GitHub’s security page](https://github.com/SilverCrocus/OpenMacro/security). Include the edition, version, platform and steps using invented data. If private reporting is unavailable, use [OpenMacro support](https://slothkiwistudio.com/openmacro/support/) to arrange a private report. Never include a working key, password, email code, request token, purchase receipt, backup or personal health information.

## Where data goes

The diary, targets, profile and weight history live on the device. You can track without an account. The OpenMacro app has no ads or third-party analytics. The [studio website](https://slothkiwistudio.com/privacy/#website) has its own traffic and performance measurements.

| Action | What leaves the phone |
| --- | --- |
| Enter a meal, weigh in, scan a barcode locally or search a suburb | These operations use local data. Barcode decoding keeps the camera frames on the device. |
| Choose **Check online** after a barcode miss | Open Food Facts receives the product code and network information, including the IP address. |
| Open the map or ask for directions | OpenFreeMap supplies tiles for the visible area. Directions pass the selected destination to your maps app. |
| Enable Health Connect on Android | Android mediates access to the types you allow. Review permissions and previously shared records in Health Connect. The iPhone edition has no HealthKit connection. |
| Check for an update | The GitHub APK contacts GitHub Releases on launch and on a manual check. Store editions use their respective store. |
| Export or restore | You choose where copies go. [JSON backups and CSV exports](docs/BACKUP.md) are unencrypted. They can contain private health information. |

### AI in the GitHub APK

In **More → AI logging**, confirm the provider and destination before enabling access. The key is stored separately from the diary. The provider receives the key for authentication and the content you submit. **Test** sends a banana example. Changing the destination requires fresh consent. The provider’s own pricing and retention terms apply.

A second opinion can resend a photo for up to a day. **Turn off AI** stops retries and keeps the saved key. **Remove key** also removes it from the app. Neither can recall a submission already sent. If a key is exposed, revoke it at the provider.

### AI in the Australian store builds

**More → AI logging** offers optional email verification. Supabase in Sydney handles the AI account, usage limits and subscription checks. Purelymail delivers sign-in codes. The provider key stays on the server. The store apps have no personal key settings.

After you allow sharing, submitted meal photos, menu pages, descriptions and corrections pass through OpenMacro’s service to OpenAI. A correction may include earlier input and the estimate. The service removes image metadata. Anything visible in the image can still be read. Keep faces, receipts, addresses and medical details out of submissions.

OpenMacro keeps account, purchase and request records needed for access, limits and reports. Its server does not save your meal text, photos or estimates. OpenAI can process content outside Australia and may retain it for abuse monitoring, normally for up to 30 days with exceptions. See the [OpenMacro privacy policy](https://slothkiwistudio.com/openmacro/privacy/) and [OpenAI data controls](https://developers.openai.com/api/docs/guides/your-data).

### Control your data

- **More → Privacy** explains device storage, online features and permission choices. Backups exclude AI keys, sessions, pending photos and device connections.
- In the store editions, you can turn off sharing, sign out or [delete your AI account](https://slothkiwistudio.com/openmacro/delete/). Deletion leaves the local diary and separately saved files intact.
- [Manage subscriptions](docs/SUPPORTER.md#manage-or-restore-a-subscription) with the store that billed you. Account deletion and uninstalling the app leave automatic renewal in place.

## Verify an Android download

Download the APK and `SHA256SUMS` from the **same [GitHub release](https://github.com/SilverCrocus/OpenMacro/releases)**. Compare the hash of your file to its line in `SHA256SUMS`. With Android SDK Build Tools, also verify the signature. For example, from the download directory on macOS or Linux use the following commands for the 0.13.1 phone APK.

```sh
apk=openmacro-0.13.1-arm64-v8a.apk
shasum -a 256 "$apk"
apksigner verify --print-certs "$apk"
```

The expected SHA-256 fingerprint of the **GitHub APK signing certificate** is `6866357359aceaae0a21c79435a4efd3e0c8bfc6ad78af099176869992765d32`. Compare the certificate digest from `apksigner` to that fingerprint. Compare the file hash from `shasum` to the matching line in `SHA256SUMS`. The [release workflow](.github/workflows/release.yml) checks the same signing identity on every GitHub update. Google Play uses separate signing. If verification fails, keep the installed app and recheck the source of the download.

## Upgrading from 0.11.0

- The GitHub APK now uses the Android release variant. Android debugging is disabled. Version 0.12.0 opts out of Android cloud backups. Device transfer behaviour can [vary by manufacturer](https://developer.android.com/identity/data/autobackup). Keep a separate, private JSON backup before changing devices.
- Previous AI access needs fresh consent for the selected service. Review the destination under **More → AI logging**. Changing a custom address requires approval again.
- Barcode matching starts on the device. If you choose **Check online** after a miss, Open Food Facts receives the code and your IP address. Camera frames stay local for barcode decoding.
