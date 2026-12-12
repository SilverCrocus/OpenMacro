# Security

Please report security problems privately rather than in a public issue: use **Report a vulnerability** on the repository's [Security tab](https://github.com/SilverCrocus/OpenMacro/security). Include what you found and how to reproduce it. You'll get a reply as soon as possible.

## Where data goes

- The diary and profile live on your device. OpenMacro has no account server. Manual backups and CSV files contain private information. Store them securely.
- **More → Privacy** explains optional network features, including map tiles and directions. Android users can also manage Health Connect.
- **More → AI logging** ties access to one service on the device. The app stores the key separately from the diary in a folder excluded from automatic backup. The service receives your key for authentication, along with submitted content or an example when you select **Test**. A second opinion can resend a photo for up to a day. Turning off AI cancels pending retries. It cannot recall a request that has already left the device.
- OpenMacro backup files exclude keys, pending photos, AI configuration and Health Connect settings. Restoring an older backup leaves device connections alone.
- The direct-download Android app checks GitHub Releases for updates. The Play build leaves updates to the store.
