# SDKWork Mail App SDK

`sdkwork-mail-app-sdk` is generated from `sdkwork-mail-app-api` and owns user-facing Mail HTTP operations under `/app/v3/api/mail/*`.

The app SDK exposes mailbox operations: accounts, folders, threads, messages (list/create/retrieve/update/delete), verification, transactional send, and Drive-backed attachment references on create message. It does not expose IM signaling or RTC surfaces.

The generator wrapper is `bin/generate-sdk.mjs`. It materializes owner-only SDK input, validates route manifests, and calls the canonical SDKWork generator:

```text
..\sdkwork-sdk-generator\bin\sdkgen.js
```

Use `node bin/generate-sdk.mjs --check` to validate inputs without writing generated transport output.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=6a8690f499b9e53f799c986377bb8d6abfd92f0cfc02a6f90c4252615bb154da template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Mail App SDK |
| SDK family | `sdkwork-mail-app-sdk` |
| SDK owner | `sdkwork-mail` |
| API authority | `sdkwork-mail-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `mailAccounts.mail.accounts` | `list` | `GET /app/v3/api/mail/accounts` | dual-token | `mailAccounts.mail.accounts.list` | - |
| `mailFolders.mail.folders` | `list` | `GET /app/v3/api/mail/folders` | dual-token | `mailFolders.mail.folders.list` | - |
| `mailThreads.mail.threads` | `list` | `GET /app/v3/api/mail/threads` | dual-token | `mailThreads.mail.threads.list` | - |
| `mailMessages.mail.messages` | `list` | `GET /app/v3/api/mail/messages` | dual-token | `mailMessages.mail.messages.list` | - |
| `mailMessages.mail.messages` | `create` | `POST /app/v3/api/mail/messages` | dual-token | `mailMessages.mail.messages.create` | - |
| `mailMessages.mail.messages` | `retrieve` | `GET /app/v3/api/mail/messages/{messageId}` | dual-token | `mailMessages.mail.messages.retrieve` | - |
| `mailMessages.mail.messages` | `update` | `PATCH /app/v3/api/mail/messages/{messageId}` | dual-token | `mailMessages.mail.messages.update` | - |
| `mailMessages.mail.messages` | `delete` | `DELETE /app/v3/api/mail/messages/{messageId}` | dual-token | `mailMessages.mail.messages.delete` | - |
| `mailVerification.mail.verification` | `send` | `POST /app/v3/api/mail/verification/send` | dual-token | `mailVerification.mail.verification.send` | - |
| `mailVerification.mail.verification` | `verify` | `POST /app/v3/api/mail/verification/verify` | dual-token | `mailVerification.mail.verification.verify` | - |
| `mailTransactional.mail.transactional` | `send` | `POST /app/v3/api/mail/transactional/send` | dual-token | `mailTransactional.mail.transactional.send` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/mail-app-sdk` | `npm install @sdkwork/mail-app-sdk` | `sdkwork-mail-app-sdk-typescript` | materialized |
| Python | `sdkwork-mail-app-sdk` | `pip install sdkwork-mail-app-sdk` | `sdkwork-mail-app-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-mail-app-sdk` | `go get github.com/sdkwork/sdkwork-mail-app-sdk` | `sdkwork-mail-app-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-mail-app-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-mail-app-sdk:LATEST` | `sdkwork-mail-app-sdk-java` | declared |
| Rust | `sdkwork-mail-app-sdk` | `cargo add sdkwork-mail-app-sdk` | `sdkwork-mail-app-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-mail-sdk` | provider-runtime-sdk | `-` | `null` | go: github.com/sdkwork/sdkwork-mail-sdk; java: com.sdkwork:sdkwork-mail-sdk; python: sdkwork-mail-sdk; rust: sdkwork-mail-sdk; typescript: @sdkwork/mail-sdk |
| `sdkwork-drive-app-sdk` | drive-media-resource-app-capability | `sdkwork-drive.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-drive-app-sdk; java: com.sdkwork:sdkwork-drive-app-sdk; python: sdkwork-drive-app-sdk; rust: sdkwork-drive-app-sdk; typescript... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [mail-app-sdk-integration/SKILL.md](skills/mail-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-mail-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-mail-app-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
