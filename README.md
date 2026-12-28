# App Store

This is the catalog that Home uses to discover apps on a Psibase network. Each listing identifies a published folder. The Developer tab lets you inspect a release, read its API documentation and open its exact source in PsiDE.

## Run this checkout’s tests

In a version of PsiDE with the **Tests** view, choose **Open from GitHub** and enter **gofractally/appstore**. On Mac, choose **Clone with Git**. From the editor, open **Tests**, select this checkout under **Workspace** and choose **Run all**. Choose **Discover** to run an individual suite or case. PsiDE reads [the test manifest](tests/suite.json) and the tests from this checkout. No example bundle or deployment is required.

The cases exercise the App Store UI and live-query readers using local data. See [the test setup](tests/README.md).

## Follow a request

1. [The React view](ui/src/main.tsx) opens the client plugin. [Typed queries](ui/src/queries) describe the data the page needs. The plugin publishes updated results when the catalog, reviews or signed-in account change.
2. [The client plugin](client-plugin/src/lib.rs) turns requests such as adding an app into actions for the active account. Its [live data model](client-plugin/src/live.rs) defines what the view can read.
3. [The service](service/src/lib.rs) checks the sender and records listings, reviews and account choices. [The query service](query-service/src/lib.rs) reads the catalog and serves listing assets.
4. A publisher stages a release in Files. The [approval page](approval/approve.ts) asks the store plugin to identify the requesting app and the proposed release. A changed folder must be reviewed again.
5. [The Developer tab](ui/src/components/developer.tsx) opens the selected content ID in [PsiDE](https://github.com/gofractally/pside). That keeps a historical source review on the selected version when a newer version appears.

See [the store specification](STORE.md) for listing fields, publication and account permissions.

## Build and inspect

Open **gofractally/appstore** in PsiDE with **Open from GitHub**, choose **Open as new project**, then **Build**. Try searching the local catalog or reviewing a sample app. Preview data resets when you restart the sandbox. Choose **Verify** to check the published folder using a clean build.

Run these commands from the checkout with the matching [PsiSDK](https://github.com/gofractally/psisdk) on your PATH. [app.toml](app.toml) names the build targets. Use the kit pinned by [pside.lock](pside.lock) and a fresh output directory outside your checkout.

```sh
psidk deps check .
psidk test .
psidk build . --release --out ../appstore-release
psidk verify ../appstore-release --report json
```

## Deployment requirements

The release pair requires this App Store's `release` action and the matching `releaseSite` action from [Files](https://github.com/gofractally/ipfs). The owner must approve the exact staged folder CID. Files independently checks the sender and the owner’s signed request. An App Store listing remains optional.

Browser installation of on-chain code also needs Supervisor to validate and append the approved `installBundle` sequence atomically. The base psibase pin `becb3265e6` lacks that broker operation. On a host without it, deployment through that browser workflow must fail. The build and local UI tests do not establish live installation support.

The build compiles the Rust service, query service and client plugin, derives their schemas, prepares the live queries, and bundles the React interface. The SDK pins external libraries. The source snapshot contains no application Wasm. Publishing to the network's designated `appstore` account requires that account's authorization.
