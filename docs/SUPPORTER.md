# OpenMacro Plus in Australia

You can track food, scan barcodes, use the Australian chain menus, set goals and export your diary without signing in or paying. Plus covers optional AI features in the [Australian store builds](RELEASE.md#australian-store-submissions). The [GitHub APK](../README.md#github-apk) uses your own provider and has no OpenMacro subscription.

## The offer

| What you want to do | Free | Plus |
| --- | --- | --- |
| Use the offline tracker and edit portions by hand | Included | Included |
| Estimate a meal from a photo | One successful photo per day with verified email, without a note | Counts towards ten AI actions per day |
| Describe food, add a note to a photo or ask AI to correct a result | Use manual entry or edits | One action per successful request |
| [Scan a restaurant menu](EAT_OUT_NEAR_ME.md#scan-the-menu) | Browse the built-in menus or enter food manually | Up to two scans within the ten daily actions |
| Subscribe | No subscription needed | A$7.99 per month or A$59.99 per year |

The allowance resets at **midnight in Sydney** and follows your AI account across devices. For example, after two menu scans and a meal photo, Plus has seven actions left for photos, descriptions or corrections and no further menu scans that day. Choosing a share of a dish or changing grams by hand uses no extra action.

The store shows the current price, renewal date and trial eligibility before you confirm. Eligible annual subscribers get seven days free. The annual charge follows unless you cancel in time. Monthly subscriptions have no introductory trial. Both plans renew automatically.

## Try a meal photo

1. Open **More → AI logging**, enter your email and use the latest eight-digit code. It expires after ten minutes. Check spam and wait at least a minute before requesting another.
2. Read the [sharing notice](../SECURITY.md#ai-in-the-australian-store-builds). Sharing is optional. To use the free estimate, choose **+ → AI** and submit a single meal photo without a note.
3. Check the foods and quantities. If you know the total weight, tap **I weighed the food**, enter the weight of the estimated foods without the plate and tap **Use weight**. Review the totals before logging.
4. Use **Report this AI estimate** if something is wrong. A report attaches a reason to the request without sending the photo or text again.

Estimates need a connection. Failed requests can trigger a temporary retry limit. A shared service budget or credit expiry can pause estimates and new purchases, even on a paid plan. Store renewals can continue during a pause. The offline tracker remains available. [Contact support](https://slothkiwistudio.com/openmacro/support/) if a paid feature is unavailable.

## Manage or restore a subscription

| If you want to… | What to do |
| --- | --- |
| Recover an active plan | Use the store account that made the purchase and the same OpenMacro email. Choose **More → AI logging → Restore purchases** before considering another purchase. |
| Stop renewal | Open **More → AI logging → Manage subscription** or use [Google Play](https://support.google.com/googleplay/answer/7018481?hl=en-AU) or [Apple subscriptions](https://support.apple.com/en-au/118428). Cancel before the next charge. For Apple, allow at least 24 hours before the trial or billing period ends. |
| Stop sharing photos | Choose **Turn off sharing** under **More → AI logging**. |
| Remove the optional account | Choose **Delete AI account** or use the [deletion page](https://slothkiwistudio.com/openmacro/delete/). Cancel separately if you also want billing to stop. |
| Recover meals on a new phone | [Restore your JSON backup](BACKUP.md). A purchase restores access to Plus. It doesn’t transfer your diary. |

## Existing colour previews

The [web preview](DEVELOPMENT.md#build-and-test) and debug builds in this repository can try Sea Glass and Citrus in **More → Display → App colours**. The selection resets on restart. Native release builds hide the previews. These palettes are separate from Plus.

## Check dashboard contrast

Start the [local browser tests](DEVELOPMENT.md#browser-checks) and run `node scripts/check-themes.cjs` from the repository root. It checks the tab labels, current day and macro labels against a minimum ratio of 4.5 to 1 in Dark, Light and System appearances. Also try each palette on a narrow screen.
