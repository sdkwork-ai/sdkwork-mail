# SDKWork Mail SDK Workspace

`sdkwork-mail-sdk` is the provider-standard Mail transport workspace for SDKWork.

It is not an OpenAPI-generated HTTP SDK family. It owns provider-neutral mail transport contracts,
provider catalogs, provider package loader contracts, capability negotiation, and language
scaffold standards.
Business conversation delivery, invite lifecycle, session state, and user workflow orchestration
belong to the owning IM SDK and service layer.

## Scope

This workspace owns:

- provider-neutral contracts: `MailProviderDriver`, `MailDriverManager`, `MailDataSource`,
  `MailClient`, `MailProviderMetadata`, `MailSdkException`, and `unwrap()`
- provider discovery, provider selection, provider support classification, and provider package
  lookup contracts
- provider capability metadata and capability negotiation status
- stable mail transport runtime methods: `connectTransport`, `authenticateTransport`,
  `disconnectTransport`, `sendMail`, `probeMailbox`, `syncMailbox`, and `healthCheck`
- runtime immutability rules for assembly-driven metadata and runtime context snapshots
- TypeScript and Flutter provider-plugin mail transport baselines
- reserved scaffold boundaries for Rust, Java, C#, Swift, Kotlin, Go, and Python
- documentation and verification assets generated from `sdk-manifest.json`

This workspace does not own:

- app HTTP endpoints
- user invite workflows
- conversation delivery
- business lifecycle state
- token/session login for an application websocket
- provider transport engine reimplementation

## Architecture

The current standard follows a JDBC-style provider model:

- `MailProviderDriver`
- `MailDriverManager`
- `MailDataSource`
- `MailClient`
- `MailProviderMetadata`
- `MailSdkException`
- `unwrap()`

Applications supply SMTP/IMAP transport credentials from their own authenticated domain flow.
Mail SDK objects consume those inputs and drive mail transport behavior through the selected
provider adapter.

## Materialization

The root materializer keeps docs, catalog source files, workspace READMEs, and reserved-language
scaffolds aligned to `sdk-manifest.json`:

```powershell
node .\bin\patch-mail-transport-assembly.mjs
node .\bin\materialize-sdk.mjs
```

Generated and materialized files must be changed through the assembly or generator source, not by
editing generated output in place.

## Verification

Use these commands from the SDK family root:

```powershell
node .\bin\patch-mail-transport-assembly.mjs
node .\bin\materialize-sdk.mjs
node .\test\verify-sdk-automation.test.mjs
node .\bin\verify-sdk.mjs
node .\bin\smoke-sdk.mjs
```

Fast runtime smoke commands:

cd .\sdkwork-mail-sdk-typescript && npm run smoke
cd .\sdkwork-mail-sdk-flutter && flutter analyze

Required runtime smoke steps:

- `cd .\sdkwork-mail-sdk-typescript && npm run smoke`

Optional runtime smoke steps:

- `cd .\sdkwork-mail-sdk-flutter && flutter analyze`

## Current Runtime Baselines

- TypeScript: `@sdkwork/Mail-sdk` stays provider-neutral and loads concrete mail transport adapters
  through provider plugin packages such as `@sdkwork/Mail-sdk-provider-smtp`.
- Flutter: `mail_sdk` stays provider-neutral; provider-specific native bridges belong to plugin
  packages such as `mail_sdk_provider_smtp`.
- Reserved languages: catalog, provider package, provider selection, provider support, and loader
  scaffolds only until their runtime bridge is verified.

## Boundary Rule

Mail SDK package exports must stay mail-transport focused. If a consumer needs business workflow,
it must integrate the owning IM SDK facade and pass only transport credentials into this SDK.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=0492bcf3737f365a3a3d011df27bc032c804784daa102b61ad0598be7576ca54 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | Mail Provider Standard SDK |
| SDK family | `sdkwork-mail-sdk` |
| SDK owner | `sdkwork-mail` |
| API authority | `sdkwork-mail-api` |
| Surface | `open-api` |
| API prefix | `-` |
| Protocol | `http-openapi` |
| Auth | not declared in OpenAPI contract (see generated package README) |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

No HTTP operations are declared in this family's OpenAPI contract (RPC or manual-provider SDK). See the generated language READMEs and dependency SDKs for the callable surface.

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/mail-sdk` | `npm install @sdkwork/mail-sdk` | `sdkwork-mail-sdk-typescript` | materialized |
| Python | `sdkwork-mail-sdk` | `pip install sdkwork-mail-sdk` | `sdkwork-mail-sdk-python` | materialized |
| Go | `github.com/sdkwork/Mail-sdk` | `go get github.com/sdkwork/Mail-sdk` | `sdkwork-mail-sdk-go` | materialized |
| Java | `com.sdkwork:Mail-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:Mail-sdk:LATEST` | `sdkwork-mail-sdk-java` | materialized |
| Kotlin | `com.sdkwork:Mail-sdk` | `implementation("com.sdkwork:Mail-sdk:LATEST")` | `sdkwork-mail-sdk-kotlin` | materialized |
| Rust | `mail_sdk` | `cargo add mail_sdk` | `sdkwork-mail-sdk-rust` | materialized |
| C# | `Sdkwork.Mail.Sdk` | `dotnet add package Sdkwork.Mail.Sdk` | `sdkwork-mail-sdk-csharp` | materialized |
| Swift | `MailSdk` | `# Add package dependency: MailSdk` | `sdkwork-mail-sdk-swift` | materialized |
| Flutter | `mail_sdk` | `flutter pub add mail_sdk` | `sdkwork-mail-sdk-flutter` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [mail-sdk-integration/SKILL.md](skills/mail-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
