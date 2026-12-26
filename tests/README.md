# App Store browser tests

Open **Tests** in PsiDE to run all 58 cases or choose individual cases. The suite runs offline without an account or local chain. All test inputs and dependencies are under this directory. The App Store runtime files stay unchanged.

These cases come from `packages/user/AppStore/ui/src` in psibase. They exercise the project's actual routes, views, search results, live subscriptions, reviews, markdown and labels. The two full-page text expectations include the newer Overview and Developer tabs in this standalone release.

## Test setup

- `pside.json` supplies aliases for the test build. The app renders in the isolated browser frame. A simulated navigation history and a manual clock let the tests change routes and advance time without affecting the surrounding editor.
- `fake-plugin.ts` and `fake-queries.ts` adapt the original App Store test fixtures. The mounted cards use an inline icon so the frame needs no network access. The host adapters replace account UI, notifications and external reads.
- The separate live-query tests use real request and answer bytes. PsiDE generates readers directly from `ui/src/queries` using the client plugin schema in `schema.pql-schema`. The binary fixtures are encoded as base64 in `fixtures.json`.
- The suite uses React from the SDK, with `flushSync` and browser task turns for mounted tests. Static markup tests use the React DOM static renderer. External dependencies and license notices are in `vendor`. The account codec in `psio` comes from the SDK.

The suite checks behavior at the plugin boundary. Network access, installation, signing and on-chain changes require separate integration tests.
