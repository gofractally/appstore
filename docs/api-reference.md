# API reference

The API explorer shows parameter types, examples and return values. The descriptions in this reference apply to the schema versions bundled with this release.

## Reading the types

A question mark marks an optional value. In a GraphQL query, an exclamation mark means a value must be present. Square brackets describe a list. In a service signature, `u32` and `u64` are unsigned integers. Preserve all digits when passing a 64-bit ID through JavaScript.

## Actions

### add

`add(app: AccountNumber)`

Put an app on the sender’s dock. A regular app needs a listing. For a default app this restores a previously hidden icon. Adding an app twice fails.

- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

```
{"app":"tickets"}
```

### initPreAdded

`initPreAdded(apps: [AccountNumber])`

Seed the network’s default dock during installation. Only the App Store account can call this. Upgrades preserve any existing choice, including an intentionally empty list.

- **apps**  Ordered list of up to 24 distinct, nonzero app accounts. An empty list gives new users no default apps.

```
{"apps":["tokens","ipfs","appstore"]}
```

### install

`install(folder: string, expected: string, schemas: [string])`

Check an atomic code-and-site upgrade against the exact staged folder. The owner includes the code approvals, Files deployment, schema registrations, this check and release together. A mismatch rolls back the transaction. A query service must be the app’s delegated +1 account and registered HTTP server.

- **folder**  Staging path in the signing account’s Files. Use /name or /apps/<publisher-app>/name. The entire path can occupy up to 286 UTF-8 bytes.
- **expected**  Exact 59-character folder CID shown at approval. A different CID stops the release even if the path stayed the same.
- **schemas**  Complete ServiceSchema texts in ascending subaccount order, starting with the primary service. Each must match the original server/*.schema.json bytes. The combined limit is 256 KiB. Queries, indexers and validators must expose serveSys, index and verifySys respectively.

```
JSON.stringify({ folder: "/apps/pside/r1", expected: stagedCid, schemas: [serviceSchemaText, querySchemaText] })
```

### list

`list(folder: string, name: string, line: string, category: string)`

Publish or update the sender’s catalog card. Both the deployed site and the listing folder must exist. A card remains visible only while its recorded site CID is current.

- **folder**  Absolute Files path under the publishing account, at most 160 UTF-8 bytes. Use /site for an entire release or /site/listing for a separate listing folder.
- **name**  Display name, 1–40 UTF-8 bytes. Trim both ends and omit control characters.
- **line**  Optional one-line summary, at most 100 UTF-8 bytes. Use an empty string to omit it. Otherwise trim both ends and omit control characters.
- **category**  Choose one lowercase category key from games, productivity, money, social, tools, media, developer, network.

```
{"folder":"/site","name":"Event passes","line":"Keep your passes in one place.","category":"tools"}
```

### listIfReady

`listIfReady(folder: string, name: string, line: string, category: string) → bool`

Use in a package’s postinstall and postboot steps so either installation order can create the card. Malformed listing data still fails.

- **folder**  Absolute Files path under the publishing account, at most 160 UTF-8 bytes. Use /site for an entire release or /site/listing for a separate listing folder.
- **name**  Display name, 1–40 UTF-8 bytes. Trim both ends and omit control characters.
- **line**  Optional one-line summary, at most 100 UTF-8 bytes. Use an empty string to omit it. Otherwise trim both ends and omit control characters.
- **category**  Choose one lowercase category key from games, productivity, money, social, tools, media, developer, network.

**Returns**  True once the listing is current, including an unchanged listing. False if the site or folder is still missing.

```
{"folder":"/site","name":"Event passes","line":"Keep your passes in one place.","category":"tools"}
```

### refresh

`refresh(app: AccountNumber) → bool`

Anyone can remove a stale listing after the app changes its site outside the normal release process. This leaves a current listing intact.

- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

**Returns**  True if a stale row was removed. False if the row was current or missing.

```
{"app":"tickets"}
```

### release

`release(folder: string, expected: string)`

Publish a staged folder as the sender’s /site. Files checks the sender’s explicit release action and exact CID. A current whole-site listing follows the update. Use list for a new or stale card. Site publication alone leaves service code untouched.

- **folder**  Staging path in the signing account’s Files. Use /name or /apps/<publisher-app>/name. The entire path can occupy up to 286 UTF-8 bytes.
- **expected**  Exact 59-character folder CID shown at approval. A different CID stops the release even if the path stayed the same.

```
{"folder":"/apps/pside/r1","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu"}
```

### remove

`remove(app: AccountNumber)`

Remove an app from the sender’s dock. Default apps are hidden per account. An ordinary removal reduces the app’s add count. Existing reviews survive.

- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

```
{"app":"tickets"}
```

### removeReview

`removeReview(app: AccountNumber)`

Delete the sender’s review and update the rating totals. The author can still remove it after taking the app off their dock.

- **app**  App account being reviewed.

```
{"app":"tickets"}
```

### review

`review(app: AccountNumber, stars: u8, text: string)`

Create or replace the sender’s single public review of an app currently on their dock. Editing replaces the old rating and time, so one account contributes one vote.

- **app**  App account being reviewed.
- **stars**  Whole stars from 1 through 5.
- **text**  Up to 1,000 Unicode characters of plain text. An empty string gives a star-only rating. Use LF for line breaks, trim both ends and omit control characters and bidirectional overrides or isolates.

```
{"app":"tickets","stars":5,"text":"The gate scan worked offline."}
```

### setFeatured

`setFeatured(apps: [AccountNumber])`

Choose the featured row in display order. Only the App Store account can change it. The catalog displays current listings from this list.

- **apps**  Ordered list of up to four distinct, nonzero app accounts. Use an empty list to clear the featured row.

```
{"apps":["tickets","tokens"]}
```

### setPreAdded

`setPreAdded(apps: [AccountNumber])`

Replace the default dock for everyone. Only the App Store account can send this. Identical lists leave the change stamp untouched.

- **apps**  Ordered list of up to 24 distinct, nonzero app accounts. An empty list gives new users no default apps.

```
{"apps":["tokens","ipfs","appstore"]}
```

### unlist

`unlist()`

Withdraw the sender’s own listing. The deployed site, existing dock entries and user reviews remain available independently.

```
{}
```

## Events

### added

`added(audience: Audience, account: AccountNumber, app: AccountNumber, on: bool, count: u64)`

A user added or removed a regular app. History includes the resulting total, so an indexer can replace its previous count.

- **audience**  Public history event. The audience permits every reader.
- **account**  Account whose dock changed.
- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.
- **on**  True for an addition, false for a removal.
- **count**  Number of accounts that explicitly added the app after this change.

### featuredSet

`featuredSet(audience: Audience, apps: [AccountNumber])`

The store published a replacement featured list. Preserve its order when rebuilding the front page.

- **audience**  Public history event. The audience permits every reader.
- **apps**  Ordered list of up to four distinct, nonzero app accounts. Use an empty list to clear the featured row.

### listed

`listed(audience: Audience, app: AccountNumber, name: string, line: string, category: u8, folder_id: string, published: u32, updated: u32)`

A publisher created or changed a listing. Use folder_id to inspect the exact revision. A metadata-only edit can leave the revision time unchanged.

- **audience**  Public history event. The audience permits every reader.
- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.
- **name**  Display name, 1–40 UTF-8 bytes. Trim both ends and omit control characters.
- **line**  Optional one-line summary, at most 100 UTF-8 bytes. Use an empty string to omit it. Otherwise trim both ends and omit control characters.
- **category**  Zero-based category index. Values 0 through 7 map in order to games, productivity, money, social, tools, media, developer, network.
- **folder_id**  CID of the folder holding the listing at publication time.
- **published**  First publication of the current listing in Unix seconds.
- **updated**  Last change to the listing folder CID in Unix seconds.

### preAddedSet

`preAddedSet(audience: Audience, apps: [AccountNumber])`

The network changed the ordered default dock. Refresh each user’s view with that account’s hidden icons applied.

- **audience**  Public history event. The audience permits every reader.
- **apps**  Ordered list of up to 24 distinct, nonzero app accounts. An empty list gives new users no default apps.

### reviewRemoved

`reviewRemoved(audience: Audience, account: AccountNumber, app: AccountNumber, stars: u8, reviews: u64, sum: u64)`

An author deleted a review. Apply the new totals and remove that author’s entry. This event carries the old stars, without review text.

- **audience**  Public history event. The audience permits every reader.
- **account**  Account that wrote the review.
- **app**  App account being reviewed.
- **stars**  Stars on the deleted review, 1–5.
- **reviews**  Number of reviews remaining after this change.
- **sum**  Total stars across all remaining reviews. Divide by reviews for a mean only when reviews is positive.

### reviewed

`reviewed(audience: Audience, account: AccountNumber, app: AccountNumber, stars: u8, was: u8, time: u32, reviews: u64, sum: u64)`

An author created or edited a review. Read its text from the review list. The totals already include the new rating and exclude any previous vote.

- **audience**  Public history event. The audience permits every reader.
- **account**  Account that wrote the review.
- **app**  App account being reviewed.
- **stars**  Whole stars from 1 through 5.
- **was**  Previous stars on edit, or 0 for a new review.
- **time**  Block time in Unix seconds.
- **reviews**  Number of reviews remaining after this change.
- **sum**  Total stars across all remaining reviews. Divide by reviews for a mean only when reviews is positive.

### shown

`shown(audience: Audience, account: AccountNumber, app: AccountNumber, on: bool)`

A default app was hidden or restored for an account. The explicit add count stays unchanged.

- **audience**  Addressed to the account whose default icon changed.
- **account**  Account whose dock changed.
- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.
- **on**  True when restored, false when hidden.

### unlisted

`unlisted(audience: Audience, app: AccountNumber)`

A listing left the catalog through withdrawal or cleanup of a stale site. Its account can still exist and keep serving its site.

- **audience**  Public history event. The audience permits every reader.
- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

## Actions

### serveSys

`serveSys(request: HttpRequest, _socket: i32?, user: AccountNumber?) → HttpReply?`

HTTP service entry point for App Store pages, listing images, signer modules and prepared PQL. Only the network HTTP service can invoke it. Forwarded requests carrying X-Psibase-Via use visitor permissions.

- **request**  The routed HTTP request, with path, headers, content type and raw body.
- **_socket**  Optional HTTP connection handle. This handler does not use it.
- **user**  Account authenticated by HTTP, absent for visitors. Never infer this from a URL parameter.

**Returns**  The selected response with status, headers and body, or no response when none of the handlers match.

```
GET /listing/tickets/icon
```

## UI events

### Mine

`Mine(account: AccountNumber, app: AccountNumber, on: bool, added: u64)`

A live update addressed to the account whose dock changed. Update membership and the displayed add count together. Other users refresh counts when they next read the card.

- **account**  Account whose dock changed.
- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.
- **on**  True when present after add or restore. False after removal or hiding.
- **added**  New number of explicit adds. Zero for a default app.

```
{"account":"alice","app":"tickets","on":true,"added":12}
```

### Reviewed

`Reviewed(account: AccountNumber, app: AccountNumber, stars: u8, time: u32, bars: [u32; 5])`

A review changed. The author and app account receive this event. Update the histogram immediately and fetch public review text only for views that need it.

- **account**  Account that wrote the review.
- **app**  App account being reviewed.
- **stars**  New rating from 1–5, or 0 when removed.
- **time**  Unix seconds of creation or replacement. Zero when removed.
- **bars**  Five vote counts ordered from one star to five stars. Reverse the array for the descending GraphQL display order.

```
{"account":"alice","app":"tickets","stars":4,"time":1770000000,"bars":[0,0,1,2,4]}
```

### Listing

`Listing(app: AccountNumber, listed: bool)`

A public signal to refresh the affected app and catalog lists. Fetch current listing contents when the value is true.

- **app**  Exact account name of the app, such as tickets. Use the account even if its display name changes.
- **listed**  True for a new or edited listing. False when the store removed the listing.

```
{"app":"tickets","listed":true}
```

### FeaturedSet

`FeaturedSet(apps: [AccountNumber; ≤ 4])`

Public replacement of the featured row. Reuse cached cards for accounts already held and fetch only missing cards.

- **apps**  Ordered list of up to four distinct, nonzero app accounts. Use an empty list to clear the featured row.

```
{"apps":["tokens","tickets"]}
```

### PreAddedSet

`PreAddedSet(apps: [AccountNumber; ≤ 24])`

Public update to the network’s default dock. Recalculate each account’s own dock so its hidden apps stay hidden.

- **apps**  Ordered list of up to 24 distinct, nonzero app accounts. An empty list gives new users no default apps.

```
{"apps":["tokens","ipfs"]}
```

## Client

### request_release

`request_release(tx: u64, name: String, expected: String)`

Ask the App Store to release a website from the calling app’s Files folder. Only a direct request from the originating plugin is accepted. Retry with the same folder and CID after the publisher responds.

- **tx**  Handle of the active transaction opened by the calling app’s own plugin. The publisher submits it after approval.
- **name**  Single folder name under /apps/<calling-app>/ in the signed-in account’s Files. Use 1–255 ASCII letters, digits, underscores, dots or hyphens. Begin with a letter, digit or underscore.
- **expected**  Exact 59-character folder CID shown at approval. A different CID stops the release even if the path stayed the same.

**Returns**  The matching request is appended to the caller’s transaction on an approved retry. A pending request asks for user interaction. A refusal or stale request cannot authorize publication.

```
{"tx":7,"name":"release-42","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu"}
```

### release_request

`release_request(id: String) → ReleaseRequest`

Load a pending site-only approval for the trusted App Store prompt. Requests that also change listing fields or code must use the matching review interface.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.

**Returns**  The caller, publishing account, full staging path, CID and request ID.

```
{"id":"0123456789abcdef0123456789abcdef"}
```

### answer_release

`answer_release(id: String, allow: bool)`

Accept or decline the currently displayed site-only request. The ID and scope must match an unanswered request.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.
- **allow**  True to authorize this one reviewed request on retry. False to decline. Either choice resolves the prompt.

**Returns**  The decision is saved for the original caller’s retry and the prompt is dismissed. No transaction is submitted here.

```
{"id":"0123456789abcdef0123456789abcdef","allow":false}
```

### request_listing

`request_listing(tx: u64, name: String, expected: String, listing: Listing)`

Request publication and a listing update in the same transaction. The App Store checks the card before opening a prompt, and any edits require another review.

- **tx**  Handle of the active transaction opened by the calling app’s own plugin. The publisher submits it after approval.
- **name**  Single folder name under /apps/<calling-app>/ in the signed-in account’s Files. Use 1–255 ASCII letters, digits, underscores, dots or hyphens. Begin with a letter, digit or underscore.
- **expected**  Exact 59-character folder CID shown at approval. A different CID stops the release even if the path stayed the same.
- **listing**  Public card containing title, summary and a category key. The publisher must approve these exact values.

**Returns**  The matching request is appended to the caller’s transaction on an approved retry. A pending request asks for user interaction. A refusal or stale request cannot authorize publication.

```
{"tx":7,"name":"release-42","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu","listing":{"title":"Event passes","summary":"Keep your passes together.","category":"tools"}}
```

### publication_request

`publication_request(id: String) → Publication`

Inspect a pending website request, with or without an updated card. Use installation_request for a release containing executable services.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.

**Returns**  The release and an optional listing. An absent listing means the caller did not request new card text.

```
{"id":"0123456789abcdef0123456789abcdef"}
```

### answer_listing

`answer_listing(id: String, allow: bool)`

Record the publisher’s decision on the website and catalog card together. This method accepts only a pending listing request without service code.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.
- **allow**  True to authorize this one reviewed request on retry. False to decline. Either choice resolves the prompt.

**Returns**  The decision is saved for the original caller’s retry and the prompt is dismissed. No transaction is submitted here.

```
{"id":"0123456789abcdef0123456789abcdef","allow":false}
```

### request_install

`request_install(tx: u64, name: String, expected: String, listing: Option<Listing>, modules: Modules)`

Request one atomic service upgrade and website release. The owner reviews the exact module and schema fingerprints. The transaction covers the primary service and each approved query, index or validator subaccount.

- **tx**  Handle of the active transaction opened by the calling app’s own plugin. The publisher submits it after approval.
- **name**  Single folder name under /apps/<calling-app>/ in the signed-in account’s Files. Use 1–255 ASCII letters, digits, underscores, dots or hyphens. Begin with a letter, digit or underscore.
- **expected**  Exact 59-character folder CID shown at approval. A different CID stops the release even if the path stayed the same.
- **listing**  Public card containing title, summary and a category key. The publisher must approve these exact values. Omit the value when no listing change is requested.
- **modules**  The 32-byte digest of each stored module paired with its exact schema text. Place the primary service first, then each remaining subaccount in ascending order. The combined schema limit is 256 KiB.

**Returns**  The matching request is appended to the caller’s transaction on an approved retry. A pending request asks for user interaction. A refusal or stale request cannot authorize publication.

```
{ tx, name: "release-42", expected: stagedCid, listing: null, modules: { hashes: [Array.from(serviceSha256)], schemas: [serviceSchemaText] } }
```

### installation_request

`installation_request(id: String) → Installation`

Read what the user is about to authorize. The trusted approval view can inspect any current publication. Check that service and schema fingerprints correspond to the reviewed build.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.

**Returns**  The release and optional listing, plus parallel arrays of hexadecimal Wasm and schema digests. A website-only request has empty arrays.

```
{"id":"0123456789abcdef0123456789abcdef"}
```

### answer_install

`answer_install(id: String, allow: bool)`

Accept or decline a pending code installation, including its exact publication and any card update. Site-only requests require their own answer method.

- **id**  The pending request’s 32 lowercase hexadecimal characters. Valid for the signed-in publisher on this chain for less than five minutes. Only the App Store view may open it.
- **allow**  True to authorize this one reviewed request on retry. False to decline. Either choice resolves the prompt.

**Returns**  The decision is saved for the original caller’s retry and the prompt is dismissed. No transaction is submitted here.

```
{"id":"0123456789abcdef0123456789abcdef","allow":false}
```

### live

`live(query: Vec<u8>) → Live`

Subscribe from the App Store view to the fields it needs. The plugin fetches missing data and folds relevant events into the subscription. Include user when displaying account-specific results.

- **query**  Binary PQL request prepared against schema/live.bin. Compile the operation once and supply its encoded variables for each subscription.

**Returns**  A stream of Live frames. Decode each answer with the same prepared query and handle field errors.

```
query Dock { user myApps { account name } }
```

### categories

`categories() → Vec<String>`

Get the App Store’s category keys in their display order. Use the exact lowercase key when filtering or listing.

**Returns**  The ordered keys games, productivity, money, social, tools, media, developer, network.

### apps

`apps(category: String, search: String, page: Page) → Connection<Card>`

Read a page of currently listed apps ordered by normalized name, then account. Use pageInfo.endCursor to continue because the service may scan past stale listings.

- **category**  Category key from categories, or an empty string for all categories. At most 20 UTF-8 bytes after trimming.
- **search**  Case-insensitive display-name prefix. Empty matches all names. At most 40 UTF-8 bytes after trimming. Omit quotes, backslashes and control characters.
- **page**  Forward page. Give first and optionally after from pageInfo.endCursor. Leave last and before unset. The service caps results at 48 cards per request.

**Returns**  Cards with cursors and forward pagination details. A page can be short even with more results.

```
{"category":"tools","search":"event","page":{"first":24}}
```

### featured

`featured() → Vec<Card>`

Read the network’s curated selection in display order. Accounts without current listings are skipped.

**Returns**  Up to four cards. An empty list means there are no available featured listings.

### app

`app(account: String) → Option<AppPage>`

Open one app’s full catalog page, including publisher information, screenshots, dependencies, terms and rating. A signed-in reader also gets their dock and review state.

- **account**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

**Returns**  The current page, or no value for an unavailable listing.

```
{"account":"tickets"}
```

### my_apps

`my_apps() → Vec<Card>`

Read the signed-in account’s dock in display order. Default apps appear first. Visitors get an empty list.

**Returns**  Up to 200 cards. A saved app without a listing has its account and default status but an empty name.

### add

`add(account: String) → String`

Submit a signed action to put the selected app on the current account’s dock. This can restore a hidden default app.

- **account**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

**Returns**  The confirmation text “Added to your dock” after submission.

```
{"account":"tickets"}
```

### remove

`remove(account: String) → String`

Submit a signed dock removal. The user can add the app again later, including a hidden default app.

- **account**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

**Returns**  The confirmation text “Removed from your dock” after submission.

```
{"account":"tickets"}
```

### reviews

`reviews(account: String, page: Page) → Connection<Review>`

Read public reviews newest first. The reviewer account is the cursor for the next page.

- **account**  App account being reviewed.
- **page**  Forward page. Give first and optionally after from pageInfo.endCursor. Leave last and before unset. Use the previous reviewer’s account as cursor. The service caps results at 20 reviews.

**Returns**  Review edges with a forward cursor and a flag for further results.

```
{"account":"tickets","page":{"first":10}}
```

### review

`review(account: String, stars: u8, text: String) → String`

Submit the signed-in account’s review, replacing its previous vote if any. The plugin normalizes line endings and trims the text before validating it.

- **account**  App account being reviewed.
- **stars**  Whole stars from 1 through 5.
- **text**  Up to 1,000 Unicode characters of plain text. An empty string gives a star-only rating. Use LF for line breaks, trim both ends and omit control characters and bidirectional overrides or isolates.

**Returns**  The confirmation text “Your review is posted” after submission.

```
{"account":"tickets","stars":4,"text":"Check-in was quick."}
```

### remove_review

`remove_review(account: String) → String`

Remove the signed-in author’s own review, including after they removed the app from their dock.

- **account**  App account being reviewed.

**Returns**  The confirmation text “Your review is removed” after submission.

```
{"account":"tickets"}
```

### changed

`changed(account: String)`

The plugin sends this notification to its views after a successful add, remove or review command. Use it as a signal to update the indicated app.

- **account**  Account of the app that changed. The reviewer or dock owner is determined separately by the signed-in session.

**Returns**  One-way notification. The recipient sends no reply.

```
{"account":"tickets"}
```

## Queries

### app

`app(account: String!): AppPage`

Watch one listing, with its profile, screenshots, dependencies, terms and rating. Select user in the same operation as mine or myReview so a sign-in change never attributes a result to the wrong person.

- **account**  Exact account name of the app, such as tickets. Use the account even if its display name changes.

**Returns**  The current page. An unlisted app yields null. Check field errors to distinguish a failed read.

```
query Details { user app(account: "tickets") { card { name } mine myReview { stars } } }
```

### apps

`apps(first: Int!, category: String!, search: String!): Apps`

Watch the beginning of the catalog ordered by display name. Combine an exact category with a name prefix. Increasing first reuses the pages already read.

- **first**  Requested number of items, clamped to 1–480. Increase first to expand a live list using cached pages.
- **category**  Category key from categories, or an empty string for all categories. At most 20 UTF-8 bytes after trimming.
- **search**  Case-insensitive display-name prefix. Empty matches all names. At most 40 UTF-8 bytes after trimming. Omit quotes, backslashes and control characters.

**Returns**  A list of card edges and hasNextPage. A field error can yield null.

```
query Browse { apps(first: 12, category: "tools", search: "") { edges { node { account name } } hasNextPage } }
```

### cards

`cards(accounts: [String!]!): [Card]`

Resolve multiple app accounts together and retain their input positions. Use this to update a small set of cards without walking the full catalog.

- **accounts**  At most 200 account names. A longer list fails the field. Invalid or unlisted accounts keep their positions.

**Returns**  One card or null per input, in order. Check field errors when the entire result is null.

```
query Cards { cards(accounts: ["tokens","appstore"]) { account name } }
```

### categories

`categories: [String!]!`

Read the ordered names of categories that the store accepts. Keep these keys even when translating labels.

**Returns**  The category keys games, productivity, money, social, tools, media, developer, network.

```
query Categories { categories }
```

### featured

`featured: [Card!]`

Watch the store’s handpicked apps. Changes to the featured list or to the underlying listings refresh the result.

**Returns**  Up to four public cards in featured order.

```
query Featured { featured { name account } }
```

### myApps

`myApps: [Card!]`

Watch the active user’s dock, including changes made on other devices. Account-only entries survive a withdrawn listing. Use user from this same operation to identify the owner.

**Returns**  Up to 200 cards in dock order. Visitors get an empty list. An empty card name indicates no current listing.

```
query MyDock { user myApps { account name preAdded } }
```

### reviews

`reviews(app: String!, first: Int!): Reviews`

Follow the newest public reviews. The reviewing user and the app account receive review changes. Other readers refresh by opening the query again.

- **app**  App account being reviewed.
- **first**  Requested number of items, clamped to 1–480. Increase first to expand a live list using cached pages.

**Returns**  A newest-first review list and hasNextPage. Render the text as plain text.

```
query Feedback { reviews(app: "tickets", first: 10) { reviews { account stars text } hasNextPage } }
```

### user

`user: String!`

Identify the session behind this live response. Clear any previous account’s private display state when this value changes.

**Returns**  Current account name or an empty string for a visitor.

```
query Session { user }
```

### myAppsStamp

`myAppsStamp(account: String!): Int`

A signed-in caller can check when a dock might have changed without reading its contents. This includes global changes to the default list.

- **account**  Exact account name whose most recent dock change to check.

**Returns**  Latest block number among this account’s add, remove, hide and restore events and network default changes. Zero if none are found.

```
query Stamp { myAppsStamp(account: "alice") }
```

### myCards

`myCards: [Card!]`

Read the authenticated caller’s dock directly from the query service. Default apps come first, with hidden ones omitted, followed by explicitly added apps.

**Returns**  Up to 200 cards. A missing listing leaves the account and default status. Visitors must sign in.

```
query Dock { myCards { account name preAdded } }
```

### myReview

`myReview(app: String!): ReviewNode`

Look up the signed-in reader’s own review. A previous review can still exist after the app leaves that user’s dock.

- **app**  App account being reviewed.

**Returns**  The author’s review or null when the reader has no review or no session.

```
query OwnReview { myReview(app: "tickets") { stars text time } }
```

### preAdded

`preAdded: [String!]!`

Read the public network defaults before individual hide or restore preferences are applied.

**Returns**  An ordered list of up to 24 account names, including any that have no listing.

```
query Defaults { preAdded }
```

### rating

`rating(app: String!): RatingSummary`

Get the total votes and distribution for an app without loading review text.

- **app**  App account being reviewed.

**Returns**  Review count, mean in tenths, display average and five bar counts in descending star order. An unrated app has zero votes and an empty average.

```
query Rating { rating(app: "tickets") { reviews average bars } }
```

## Tables

### AddedTable

`AddedTable: Added`

One explicit dock addition per (account, app). Removing that icon deletes the pair. Default icon visibility is tracked separately in HiddenTable.

### CountTable

`CountTable: Count`

Per-app count of accounts that explicitly added the app. Reads can treat a missing row as zero. The last removal deletes the row.

### FeaturedTable

`FeaturedTable: Featured`

Single row of featured app accounts in display order. The query service filters out unavailable listings before returning cards.

### HiddenTable

`HiddenTable: Hidden`

One (account, app) pair per hidden default icon. Removing a default app inserts the pair. Restoring it deletes the pair.

### ListingTable

`ListingTable: Listing`

Current catalog metadata keyed by app account, with indexes for normalized name and category searches. Readers compare the saved site CID to Files before displaying a row.

### PreAddedTable

`PreAddedTable: PreAdded`

Single ordered list of default app accounts. A missing row allows first-time initialization. An existing empty row records a deliberate choice of no defaults.

### RatingTable

`RatingTable: Rating`

One histogram per rated app. Creating, replacing or deleting a review updates these counters in the same transaction. The last deletion removes the histogram.

### ReviewTable

`ReviewTable: Review`

One public review per (app, author). The secondary index orders reviews by app, update time and reviewer account for deterministic newest-first paging.

## Types

### AccountNumber

`AccountNumber = { value: u64 }`

A Psibase account identifier encoded as an unsigned 64-bit value. Use its canonical account name in action JSON and the SDK codec when constructing binary messages.

```
"tickets"
```

### Added

`Added = { account: AccountNumber, app: AccountNumber }`

A direct relationship between an account and an app it placed on its dock. The pair is unique.

```
{"account":"alice","app":"tickets"}
```

### Audience

`Audience = { readers: [AccountNumber], everyone: bool }`

History readership. everyone opens the event to all readers. Otherwise readers names the accounts addressed by the event.

```
{"readers":["alice"],"everyone":false}
```

### Count

`Count = { app: AccountNumber, added: u64 }`

The number of explicit dock additions for an app. It says how many accounts currently have an explicit entry, regardless of repeat visits.

### Featured

`Featured = { apps: [AccountNumber] }`

An ordered collection of up to four app accounts chosen by the network for the front page.

```
{"apps":["tickets","tokens"]}
```

### Hidden

`Hidden = { account: AccountNumber, app: AccountNumber }`

An account’s decision to hide a default app. Its absence means the app appears while it is in the default list.

```
{"account":"alice","app":"tokens"}
```

### Listing

`Listing = { app: AccountNumber, name: string, line: string, category: u8, name_key: string, folder: string, folder_id: string, site_id: string, published: u32, updated: u32 }`

One catalog record. name_key is trimmed and lowercased for sorting. folder_id identifies the listing contents and site_id identifies the deployed site. published and updated are Unix seconds. category is the zero-based position in categories.

### PreAdded

`PreAdded = { apps: [AccountNumber] }`

The network’s ordered default dock, with up to 24 distinct account names. Each person can hide individual defaults.

```
{"apps":["tokens","ipfs"]}
```

### Rating

`Rating = { app: AccountNumber, one: u32, two: u32, three: u32, four: u32, five: u32 }`

Counts of one- through five-star reviews for one app. Sum the counters for the vote count and weight each by its stars for the star total. The service rounds the mean to the nearest tenth.

### Review

`Review = { app: AccountNumber, account: AccountNumber, stars: u8, time: u32, text: string }`

A single author’s public rating and optional plain text for an app. time is the creation or latest replacement time in Unix seconds. An author’s subsequent review overwrites this row.

```
{"app":"tickets","account":"alice","stars":5,"time":1770000000,"text":"Easy to use."}
```

### AccountNumber

`AccountNumber = { value: u64 }`

A Psibase account identifier encoded as an unsigned 64-bit value. Use its canonical account name in action JSON and the SDK codec when constructing binary messages.

```
"appstore+1"
```

### HttpHeader

`HttpHeader = { name: string, value: string }`

A single HTTP field. Header names are case-insensitive. The service treats an X-Psibase-Via header as a forwarded request and serves it as a visitor.

```
{"name":"Accept","value":"image/svg+xml"}
```

### HttpReply

`HttpReply = { status: u16 = 200, contentType: string, body: hex, headers: [HttpHeader] }`

HTTP response from the query handler. status defaults to 200. contentType describes the body, which is encoded as hexadecimal bytes in JSON. headers carries additional response fields.

```
{"status":200,"contentType":"text/plain","body":"4f4b","headers":[]}
```

### HttpRequest

`HttpRequest = { host: string, method: string, target: string, contentType: string, headers: [HttpHeader], body: hex }`

A routed HTTP request. host selects the service, method identifies the operation, target contains the path and query, and contentType describes the body bytes represented as hex in JSON.

```
{"host":"appstore.example.test","method":"GET","target":"/listing/tickets/icon","contentType":"","headers":[],"body":""}
```

## Client types

### AppPage

`{ card: Card, developer_name: String, control_says: String, about: String, shots: Vec<String>, works_with: Vec<WorksWith>, source: String, terms: String, mine: bool, rating: Rating, my_review: Option<Review> }`

One listing as seen by the current reader. Use developer_name from Profiles when present and control_says for the chain’s account policy. The publisher supplies about, shots, works_with, source and terms. Render Markdown safely. mine indicates dock membership and my_review can persist after removal.

### Card

`{ account: String, name: String, line: String, category: String, icon: String, banner: String, control: String, added: u64, pre_added: bool, published: u32, updated: u32, reviews: u64, average: String }`

A compact listing. Use account as the stable identifier and name and line as display text. icon and banner point to App Store assets or are empty. control describes the app’s account authority. added counts explicit additions and pre_added marks network defaults. published and updated are Unix seconds. An empty average means no reviews.

### Connection<Card>

`{ edges: Vec<Edge<Card>>, pageInfo: PageInfo, block: u32 }`

A forward page of catalog cards. Read each edge’s node for display and continue with pageInfo.endCursor when hasNextPage is true. The scan may skip outdated listings. This one-time read sets block to zero.

### Connection<Review>

`{ edges: Vec<Edge<Review>>, pageInfo: PageInfo, block: u32 }`

A page of public reviews ordered by most recent submission. Pass pageInfo.endCursor to the next request when hasNextPage is true. This one-time read sets block to zero.

### Edge<Card>

`{ node: Card, cursor: String }`

A catalog card and its app account cursor. For the next page prefer the connection’s endCursor, which can advance beyond the last displayed card when the scan skips outdated entries.

### Edge<Review>

`{ node: Review, cursor: String }`

A review and its author’s account as a cursor within that app. If the author removes the review during pagination, restart at the beginning.

```
{"node":{"account":"alice","name":"Alice","stars":4,"time":1770000000,"text":"Check-in was quick."},"cursor":"alice"}
```

### Installation

`{ publication: Publication, targets: Vec<String>, hashes: Vec<String>, schemas: Vec<String> }`

What the App Store shows before approving installation. targets names each account. hashes and schemas are the corresponding stored code and schema SHA-256 digests in lowercase hexadecimal. Empty lists indicate a website-only release.

```
{"publication":{"release":{"id":"0123456789abcdef0123456789abcdef","app":"pside","account":"events","folder":"/apps/pside/release-42","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu"},"listing":{"title":"Event passes","summary":"Keep your passes together.","category":"tools"}},"targets":[],"hashes":[],"schemas":[]}
```

### Listing

`{ title: String, summary: String, category: String }`

The public card the publisher approves with the release. Use a title of 1–40 UTF-8 bytes and an optional summary of up to 100 UTF-8 bytes. Trim both and omit control characters. Choose a lowercase category from games, productivity, money, social, tools, media, developer, network.

```
{"title":"Event passes","summary":"Keep your passes together.","category":"tools"}
```

### Live

`{ block: u32, pending: bool, followed: bool, answer: Vec<u8> }`

A prepared live query’s binary reply. Decode answer with the query that produced the request. block is the latest block known when this answer first appeared. Identical replies are suppressed. The store sends completed answers with pending false. If followed is false, reopen the query to refresh it.

### Modules

`{ hashes: Vec<Vec<u8>>, schemas: Vec<String> }`

Executable inputs for a proposed installation. Each nonzero SHA-256 digest is an array of exactly 32 bytes paired with the original JSON schema text, including whitespace. Hash each module with psibase::app_deploy::deployed_code_hash. Send the primary service first, then the selected subaccounts in ascending order. +1 serves queries, +2 through +254 are indexers and +255 validates. Combined schema size is limited to 256 KiB. Hashes shown in the approval view use hex instead.

```
JSON.stringify({ hashes: [Array.from(serviceSha256)], schemas: [serviceSchemaText] })
```

### Page

`{ first: Option<u32>, after: Option<String>, last: Option<u32>, before: Option<String> }`

Request a forward page with first and optionally the preceding endCursor in after. Omit last and before. Each response has at most 48 app cards or 20 reviews.

```
{"first":12,"after":"tickets"}
```

### PageInfo

`{ hasNextPage: bool, hasPreviousPage: bool, startCursor: String, endCursor: String }`

Forward paging state. startCursor identifies the first displayed row. Pass endCursor as after while hasNextPage is true, even if the current page is short. hasPreviousPage stays false.

```
{"hasNextPage":true,"hasPreviousPage":false,"startCursor":"events","endCursor":"tickets"}
```

### Publication

`{ release: ReleaseRequest, listing: Option<Listing> }`

The exact website release and optional public listing presented for a single decision. An absent listing means the request includes no new catalog text.

```
{"release":{"id":"0123456789abcdef0123456789abcdef","app":"pside","account":"events","folder":"/apps/pside/release-42","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu"},"listing":{"title":"Event passes","summary":"Keep your passes together.","category":"tools"}}
```

### Rating

`{ reviews: u64, average: String, bars: Vec<u32> }`

The vote count, average formatted to one decimal place and five vote counts from five stars down to one. With no votes the average is empty. The Reviewed event carries the bars in the opposite order.

```
{"reviews":2,"average":"4.5","bars":[1,1,0,0,0]}
```

### ReleaseRequest

`{ id: String, app: String, account: String, folder: String, expected: String }`

A pending request tied to this network and publisher for five minutes. id is a random 16-byte value rendered as 32 hexadecimal characters. app identifies the requesting plugin. account identifies the publisher. Compare the full Files folder and expected content ID with the intended release before approving.

```
{"id":"0123456789abcdef0123456789abcdef","app":"pside","account":"events","folder":"/apps/pside/release-42","expected":"bafybeih5pu37mgw5b2qghjtwywluawwxiun3ihpyp5kupk7sgzktapcncu"}
```

### Review

`{ account: String, name: String, stars: u8, time: u32, text: String }`

One public review. The author’s account identifies it even when the profile name is missing. stars ranges from 1 to 5, time is the latest submission in Unix seconds and text is optional plain text of up to 1,000 characters.

```
{"account":"alice","name":"Alice","stars":4,"time":1770000000,"text":"Check-in was quick."}
```

### WorksWith

`{ account: String, name: String, reason: String }`

One of up to 16 app dependencies declared by the publisher. Use account for links, name for display when available and reason to explain the integration. The store retains up to 160 non-control characters of the explanation.

```
{"account":"tokens","name":"Tokens","reason":"Pay for a ticket with PSI."}
```

## GraphQL types

### AppEdge

`type AppEdge { node: Card! cursor: String! }`

A card in a live catalog list and its app account cursor. Use node.account for stable row identity when the publisher changes the name or order.

### AppPage

`type AppPage { card: Card! developerName: String! controlSays: String! about: String! shots: [String!]! worksWith: [WorksWith!]! source: String! terms: String! mine: Boolean! rating: Rating! myReview: Review }`

A live listing for the current reader. controlSays reflects account authorization on the chain. Publisher content includes the Markdown description, screenshots, dependencies, source link and terms. Select user alongside mine and myReview to keep personalized information associated with the correct session.

### Apps

`type Apps { edges: [AppEdge!]! hasNextPage: Boolean! }`

The first part of the catalog for the requested search and category. Edges are in name order. If hasNextPage is true, increase first up to 480 to extend the list and reuse cached pages.

### Card

`type Card { account: String! name: String! line: String! category: String! icon: String! banner: String! control: String! added: UInt64! preAdded: Boolean! published: Int! updated: Int! reviews: UInt64! average: String! }`

The fields needed for a live catalog or dock entry. account is stable, name and line are display text, and icon and banner can be empty. preAdded marks a network default. added counts explicit additions. published and updated use Unix seconds. reviews counts votes and average is empty until the first review.

### Rating

`type Rating { reviews: UInt64! average: String! bars: [Int!]! }`

A live rating summary. bars always runs from five stars down to one. average shows one decimal place or an empty string when there are no votes.

```
{"reviews":2,"average":"4.5","bars":[1,1,0,0,0]}
```

### Review

`type Review { account: String! name: String! stars: Int! time: Int! text: String! }`

A public review identified by author account within the selected app. The profile name may be empty. Show stars from 1 to 5 and render text as plain text. time is the most recent submission in Unix seconds.

```
{"account":"alice","name":"Alice","stars":4,"time":1770000000,"text":"Check-in was quick."}
```

### Reviews

`type Reviews { reviews: [Review!]! hasNextPage: Boolean! }`

The requested number of most recent public reviews. When hasNextPage is true, increase first up to 480 to show older reviews. An edited review can move to the top.

### UInt64

`scalar UInt64`

An unsigned whole number from 0 through 18,446,744,073,709,551,615. Counts can exceed JavaScript’s safe integer range. Keep the generated decoder’s exact value or use BigInt for arithmetic.

### WorksWith

`type WorksWith { account: String! name: String! reason: String! }`

One declared integration. Link by the app account, display its listed name when available and show the publisher’s reason as plain text. A declaration grants no permissions.

```
{"account":"tokens","name":"Tokens","reason":"Pay for a ticket with PSI."}
```

### CardEdge

`type CardEdge { node: Card! cursor: String! }`

An app card and its account cursor in the server’s ordered catalog search. Continue from the enclosing page’s endCursor so you also advance past skipped listings.

### CardPage

`type CardPage { edges: [CardEdge!]! hasNextPage: Boolean! endCursor: String! }`

Up to 48 current cards from a scan of at most 400 candidate listings. A short or empty page may still have a successor. Keep the same category and prefix and pass endCursor as after while hasNextPage is true.

### Control

`type Control { kind: String! owner: String service: String! }`

The app account’s current authorization service and control category. An empty kind means one signing key, robot means auth-none, and lock means distinct owner and active signing credentials. For other policies, kind is other and owner identifies a controlling account when delegation supplies one.

```
{"kind":"other","owner":"publisher","service":"auth-delg"}
```

### Dependency

`type Dependency { account: String! name: String! reason: String! }`

A publisher-declared app dependency resolved against the catalog. account identifies the integration target, name can be missing and reason explains what the publisher intends to use. Do not infer an access grant from this record.

```
{"account":"tokens","name":"Tokens","reason":"Pay for a ticket with PSI."}
```

### RatingSummary

`type RatingSummary { reviews: UInt64! tenths: Int! average: String! bars: [Int!]! }`

An app’s review count, average rounded to the nearest tenth and vote counts ordered from five stars down to one. For an average of 4.5, tenths is 45. With no votes, tenths is zero and average is empty.

```
{"reviews":2,"average":"4.5","bars":[1,1,0,0,0],"tenths":45}
```

### ReviewNode

`type ReviewNode { account: String! name: String! stars: Int! time: Int! text: String! }`

The latest public review by one account for the requested app. name is the optional profile display name or an empty string. stars is an integer from 1 through 5. time is Unix seconds and text is optional plain text.

```
{"account":"alice","name":"Alice","stars":4,"time":1770000000,"text":"Check-in was quick."}
```

### ReviewPage

`type ReviewPage { reviews: [ReviewNode!]! hasNextPage: Boolean! endCursor: String! }`

Up to 20 reviews in newest-first order. While hasNextPage is true, pass the last author’s account from endCursor as after. Restart from the newest page if that review disappears.

```
{"reviews":[{"account":"alice","name":"Alice","stars":4,"time":1770000000,"text":"Check-in was quick."}],"hasNextPage":false,"endCursor":"alice"}
```

## Schema versions

The paired JSON reference is in `docs/api-reference.json`. Each entry is associated with a specific schema digest. Edit the descriptions alongside any API change, then rebuild and verify the release.
