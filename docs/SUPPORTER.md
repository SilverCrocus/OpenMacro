# Optional support for OpenMacro

**Proposal only.** [OpenMacro 0.13.1](releases/0.13.1.md) keeps tracking free and lets people connect their own provider. There are no paid products. Consider an optional one-time purchase of extra colours after the free app is ready for store testing. Cost and evaluate any hosted AI service separately.

## What you can try now

Open **More → Display → App colours** in the web demo or a debug build. Try Sea Glass or Citrus, switch appearance and tap **Dashboard**. The dial, week, diary and food search use the same palette. Switch back to Midnight Mint at any time. Restarting the app or refreshing the demo also restores Midnight Mint. Your appearance, units and saved diary are independent of the preview.

Native release builds hide the preview. There is no checkout, payment SDK, permanent unlock, server, usage meter or change to existing AI requests. No purchase information belongs in the user-editable backup.

## Check dashboard contrast

Start [the local demo with Chrome and Puppeteer Core](../promo/nearby/README.md#record-locally). With the same `CHROME` and `NODE_PATH` settings, run `node scripts/check-themes.cjs` from the repository root. A fresh browser checks the rendered tab labels, current day and macro labels against their backgrounds at a minimum ratio of 4.5 to 1. It tests Dark, Light and System on both dark and light devices. Also try each palette from Display and check the diary, food search and settings at a narrow width.

## Proposed first offer

- **Free.** Keep the Midnight Mint palette, dark and light appearances, tracking, adaptive targets, progress, Nearby, data export and the option to connect your own AI provider. A provider may charge the user for their own API usage.
- **OpenMacro Supporter.** One optional non-consumable purchase to keep the two extra palettes. Preview a complete day and switch appearance before spending anything. Offer it from Display after a user chooses a palette. Keep it out of setup and logging.
- **Possible future hosted AI.** Let people log a photo without setting up an API key. Test a small pack of scans first. Consider a monthly allowance only if repeat use supports it. Never bundle unlimited inference with a one-time purchase.

Keep the code open. An official store purchase is a convenient way to support maintenance. People who compile the source can modify the colours themselves.

## Before enabling Supporter

Use native store products and the store's localised price. Confirm the product and payout setup in each store and test with sandbox accounts. Review [Apple's in-app purchase rules](https://developer.apple.com/app-store/review/guidelines/#in-app-purchase), [Google Play payments policy](https://support.google.com/googleplay/android-developer/answer/9858738?hl=en) and [one-time products](https://developer.android.com/google/play/billing/one-time-products) before release.

| Event | Experience and verification |
| --- | --- |
| Products unavailable | Leave every free action available. Never guess a price. |
| Buy | Present the store sheet once. Disable duplicate taps while it is open. |
| Cancel, fail or await approval | Keep the original palette. Show an actionable message if needed. Pending purchases do not unlock anything. |
| Confirmed | Verify product, app, account context and transaction. Grant once, then finish or acknowledge. Re-delivery must be safe. |
| Reinstall or new device | Reload the same store account's purchases. Offer **Restore purchases** and report the result. Don't promise portability between stores. |
| Offline | Let existing verified owners keep their selection until the next authoritative result. A timeout cannot establish a refund. |
| Refunded or revoked | On confirmation, return to Midnight Mint. Keep meals, weight history, settings and exports intact. |

For iOS, check [verified current entitlements](https://developer.apple.com/documentation/storekit/transaction/currententitlements) and transaction updates. Reserve [store sync](https://developer.apple.com/documentation/storekit/appstore/sync%28%29) for explicit restore. For Android, follow [Play Billing integration](https://developer.android.com/google/play/billing/integrate) and [purchase verification](https://developer.android.com/google/play/billing/security). Verify tokens on a backend before granting, grant only completed purchases and acknowledge the non-consumable. Keep the GitHub APK independent of Play Billing.

## What would make hosted AI worth paying for?

1. **Convenience first.** Start with a meal photo and a reviewable portion. Show the number of scans left, who processes the image and what will be sent before asking for permission. Keep corrections, manual entry and personal keys available.
2. **Measure the improvement.** Use the [photo evaluation](AI_PHOTO_EVAL.md) with a held-out set. Add weighed Australian restaurant meals and label examples separately. Compare calories, protein, fat and carbs, time to a corrected plate, failures and cost per usable result against the current bring-your-own-key path. Accuracy claims need evidence for each metric.
3. **Keep provider keys on the server.** Never ship a shared secret. Limit the approved operations, enforce per-user and service budgets, remove location metadata, avoid logging meal contents and define deletion and retention. Do not send the rest of a diary to estimate one meal. Revisit explicit consent, the privacy policy, store disclosures and deletion controls before processing real user data. See [Apple's privacy guidelines](https://developer.apple.com/app-store/review/guidelines/#privacy).
4. **Test the cost ceiling.** Use actual store proceeds after deductions. Subtract processing, infrastructure, support, retries and failed requests. Model full redemption, more expensive second opinions and provider price changes. Use a server ledger, charge at most once per successful result and retry safely. Review the store rules for consumable credits and restoration before offering packs.

No pricing, model, limits, provider agreement or commercial commitments have been set.
