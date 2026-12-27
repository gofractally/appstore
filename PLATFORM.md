# Psibase integration

This checkout owns the App Store service, query service, client plugin and their tests. The Psibase workspace links directly to the same Rust sources used by the PsiDE build. The hosted UI and native-only fixtures live under `platform/`. Hosted TypeScript files with an extra `.in` suffix get their ordinary names through the workspace links.

## Testing

In PsiDE, run the checked-in browser suites in **Tests**. On a configured Psibase checkout with this app linked, run the plugin dispatcher and signed chain regressions from `packages/user`.

```sh
cargo test --locked --target "$(rustc -vV | awk '/^host:/{print $2}')" -p appstore-client-plugin
cargo psibase test -p appstore a_failed_listing_rolls_back --psitest psitest-rs
```

The second command needs the Rust chain tester, a matching package directory in `PSIBASE_DATADIR` and the built App Store UI and plugin assets. Omit the test name for the full service suite. Tests use disposable accounts. No live network or user wallet is involved.

The deployment uses separate reviews for code, site and card. This revision needs a matching PsiDE development kit with the new App Store recipe. The public SDK pin still identifies the older recipe. Use the public kit for UI tests until the updated kit ships.

The first rollback test sends the primary service and site actions used by the client plugins. The second signs a protocol-level transaction with a delegated query, HTTP mapping and both service schemas. The second test exercises what the chain can process independently of the plugin permissions available in the current host.
