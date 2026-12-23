# Back up or move your diary

**A JSON backup restores your diary.** CSV files are for spreadsheets. Signing in to an AI account or restoring Plus recovers access to online features. Your meals and weigh-ins stay on the original device until you transfer them.

For a normal update through the same channel, keep your installed app. [Update the GitHub APK in place](../README.md#updating-an-existing-github-install) or use your app store.

## Save a copy

Open **More → Backup and export → Save backup**. Use a folder only you control. JSON and CSV files are unencrypted and can include measurements, foods, preferences and a saved birthday.

| Device | Where to find the backup |
| --- | --- |
| Android 10 or later | **Downloads → OpenMacro**. Copy the JSON file somewhere safe before clearing storage or changing phones. |
| Android 8 or 9 | Choose a destination in Android’s file picker. Choose JSON for a backup. The ZIP contains spreadsheets. |
| iPhone store build | Use **Copy backup to Files…** and choose a folder outside OpenMacro. The local copy is under **On My iPhone → OpenMacro**. Saving again on the same day can replace that local file. |

Keep a second copy outside the app before removing it. Avoid sharing the file in email, a public issue or a support message.

## Restore on another phone or edition

1. Save the original diary. If the destination already has entries you want to keep, back those up separately too. **Restoring replaces the receiving diary. It cannot merge two histories.**
2. Transfer the JSON file privately. The GitHub APK and Google Play app can both stay installed on Android. They have different app IDs and separate storage.
3. Open the destination app. Choose **Restore a backup** at setup or **More → Backup and export → Restore from file** after setup. On iPhone, **Review last backup** opens the most recent copy stored by that app.
4. Check the date, food entry count and weigh-ins. Choose **Cancel** if they look wrong. Choose **Replace my data** only when the correct file and destination are selected.
5. Open **Log** and compare a recent day and an older one. Check your saved foods, recipes, weight and goals before removing either installation or deleting any backup.

[Android restore preview](screenshots/play-restore.png) · [iPhone restore preview](screenshots/iphone-restore.png)

## What stays separate

- A backup carries logged entries, foods, recipes, favourites and supported preferences. Personal AI keys, account sessions, pending photos, purchases and Health Connect permissions stay outside it.
- Check connections on the receiving device. A restore keeps its own connection settings and clears pending AI retries. Store editions have no field for a personal provider key.
- To recover a store subscription, use the original store account and AI email, then [restore purchases](SUPPORTER.md#manage-or-restore-a-subscription). A diary backup cannot unlock Plus.

## If something looks wrong

| What happened | What to check |
| --- | --- |
| The new app opens on an empty day | Check the selected date and which Android edition you opened. The original diary may still be in the other app. |
| The file picker shows only a ZIP or CSV | Create a fresh JSON backup in the original app. Renaming a spreadsheet won’t convert it. |
| The backup is rejected | Keep the file untouched. Check the app version and whether the file finished copying. Try an updated destination app and re-open the preview. |
| The local iPhone backup is hard to find | Try **Review last backup** on the original phone, then copy it to a separate folder in Files. |

If you need [support](https://slothkiwistudio.com/openmacro/support/), include the edition, version, device, operating system and the error message with personal details removed. Keep the backup private.
