# SDKWork Mail Backend SDK

`sdkwork-mail-backend-sdk` is generated from `sdkwork-mail-backend-api` and owns backend/admin Mail HTTP operations under `/backend/v3/api/Mail`.

The generator wrapper is `bin/generate-sdk.mjs`. It materializes owner-only SDK input, validates route manifests, and calls the canonical SDKWork generator:

```text
..\sdkwork-sdk-generator\bin\sdkgen.js
```

Use `node bin/generate-sdk.mjs --check` to validate inputs without writing generated transport output.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=f1c9663db4155e15dc80f220b2db71d147011eb5398a4faf63164850ab8fbfd3 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Mail Backend SDK |
| SDK family | `sdkwork-mail-backend-sdk` |
| SDK owner | `sdkwork-mail` |
| API authority | `sdkwork-mail-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous, dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `mailProviderAccounts.mail.providerAccounts` | `list` | `GET /backend/v3/api/mail/provider_accounts` | dual-token | `mailProviderAccounts.mail.providerAccounts.list` | - |
| `mailProviderAccounts.mail.providerAccounts` | `create` | `POST /backend/v3/api/mail/provider_accounts` | dual-token | `mailProviderAccounts.mail.providerAccounts.create` | - |
| `mailProviderAccounts.mail.providerAccounts` | `ping` | `POST /backend/v3/api/mail/provider_accounts/{accountId}/ping` | dual-token | `mailProviderAccounts.mail.providerAccounts.ping` | - |
| `mailProviderAccounts.mail.providerAccounts` | `sync` | `POST /backend/v3/api/mail/provider_accounts/{accountId}/sync` | dual-token | `mailProviderAccounts.mail.providerAccounts.sync` | - |
| `mailProviderWebhooks.mail.providerWebhooks.events` | `create` | `POST /backend/v3/api/mail/provider_webhooks/{provider}/events` | anonymous | `mailProviderWebhooks.mail.providerWebhooks.events.create` | - |
| `mailTemplates.mail.templates` | `list` | `GET /backend/v3/api/mail/templates` | dual-token | `mailTemplates.mail.templates.list` | - |
| `mailTemplates.mail.templates` | `create` | `POST /backend/v3/api/mail/templates` | dual-token | `mailTemplates.mail.templates.create` | - |
| `mailTemplates.mail.templates` | `retrieve` | `GET /backend/v3/api/mail/templates/{templateId}` | dual-token | `mailTemplates.mail.templates.retrieve` | - |
| `mailTemplates.mail.templates` | `update` | `PATCH /backend/v3/api/mail/templates/{templateId}` | dual-token | `mailTemplates.mail.templates.update` | - |
| `mailTemplates.mail.templates` | `delete` | `DELETE /backend/v3/api/mail/templates/{templateId}` | dual-token | `mailTemplates.mail.templates.delete` | - |
| `mailTransactionalDeliveries.mail.transactionalDeliveries` | `list` | `GET /backend/v3/api/mail/transactional_deliveries` | dual-token | `mailTransactionalDeliveries.mail.transactionalDeliveries.list` | - |
| `mailMarketingConsents.mail.marketingConsents` | `list` | `GET /backend/v3/api/mail/marketing_consents` | dual-token | `mailMarketingConsents.mail.marketingConsents.list` | - |
| `mailMarketingConsents.mail.marketingConsents` | `create` | `POST /backend/v3/api/mail/marketing_consents` | dual-token | `mailMarketingConsents.mail.marketingConsents.create` | - |
| `mailMarketingConsents.mail.marketingConsents` | `revoke` | `POST /backend/v3/api/mail/marketing_consents/{consentId}/revoke` | dual-token | `mailMarketingConsents.mail.marketingConsents.revoke` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/mail-backend-sdk` | `npm install @sdkwork/mail-backend-sdk` | `sdkwork-mail-backend-sdk-typescript` | materialized |
| Python | `sdkwork-mail-backend-sdk` | `pip install sdkwork-mail-backend-sdk` | `sdkwork-mail-backend-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-mail-backend-sdk` | `go get github.com/sdkwork/sdkwork-mail-backend-sdk` | `sdkwork-mail-backend-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-mail-backend-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-mail-backend-sdk:LATEST` | `sdkwork-mail-backend-sdk-java` | declared |
| Rust | `sdkwork-mail-backend-sdk` | `cargo add sdkwork-mail-backend-sdk` | `sdkwork-mail-backend-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-mail-sdk` | provider-runtime-sdk | `-` | `null` | go: github.com/sdkwork/sdkwork-mail-sdk; java: com.sdkwork:sdkwork-mail-sdk; python: sdkwork-mail-sdk; rust: sdkwork-mail-sdk; typescript: @sdkwork/mail-sdk |
| `sdkwork-drive-backend-sdk` | drive-media-resource-backend-capability | `sdkwork-drive.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-drive-backend-sdk; java: com.sdkwork:sdkwork-drive-backend-sdk; python: sdkwork-drive-backend-sdk; rust: sdkwork-drive-backend... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [mail-backend-sdk-integration/SKILL.md](skills/mail-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-mail-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-mail-backend-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
