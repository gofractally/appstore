# Psibase integration

The hosted workspace and the self-hosted PsiDE SDK use different release APIs and UI entry points. Hosted variants and tests live in platform/. Native-only TypeScript sources have an extra .in suffix so PsiDE does not compile them against its own SDK. The Psibase links give them their ordinary TypeScript names.

Edit and commit all app changes in this repository. Use PsiDE for the standalone build and tests. Run workspace-specific tests through the linked package in Psibase. Files in platform/ rely on those workspace paths and dependencies. When changing shared behavior, run both test suites before updating the Psibase pin.
