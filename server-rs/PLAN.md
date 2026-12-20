# Immich backend rewrite in Rust: implementation plan

Everything below is based on reading the repo (HEAD `00a031ff9`). Nothing was built or run. `node_modules` is not installed, so I could not read `@immich/nestjs-standard-schema`, `exiftool-vendored` or `@futo-org/backups-orchestrator-api`; claims about their behaviour are marked "verify".

## Findings that shape the plan

- **Migrations are nearly all plain SQL.** 112 of the 118 files in `server/src/schema/migrations/` are straight-line `` sql`…`.execute(db) `` calls. Six have control flow or interpolation: `InitialMigration`, `DropExtraIndexes`, `StandardizeNames`, `ConvertToAbsolutePaths`, `RenameApiKeyPermissions`, `OCRBigramsForCJK`. The ledger is Kysely's `kysely_migrations` table (`database.repository.ts:494-509`).
- **Your local migration change is line endings only.** `1771639515206-AddIsTransparentColumn.ts` differs by CRLF/LF, so there is no schema difference to account for.
- **The spec loses information the contract depends on.** Its keys are alphabetically sorted, so Zod shape order (which determines the order of `errors[]`) is gone. Refinements, transforms, coercions and custom messages in `server/src/validation.ts` and `server/src/dtos/*.ts` are also absent. A one-time Node-side dump has to supplement the spec (section 4).
- **500 messages derive from the handler name.** `routeToErrorMessage` (`server/src/utils/misc.ts:199`) produces `"Failed to get asset info"` from `getAssetInfo`. Handler names appear to match `operationId`, so codegen can reproduce this (the dump in section 4 confirms).
- **Embeddings travel as strings.** The ML service returns a JSON-array string and the server interpolates it into `<=>` queries (`search.repository.ts:336-340`), so no vector codec is needed on the hot path.
- **`native_core` hard-depends on napi.** `image.rs` and `io.rs` use `#[napi(object)]` unconditionally under the `server` feature. Linking it into a plain binary needs a spike (work package F0).
- **`native/Cargo.toml` carries `[patch.crates-io]` for `rs-vips` and `jxl`.** Cargo applies patches only from the root workspace, so a separate workspace must copy them.
- **`native_core/build.rs` is a no-op.** It gates on `CARGO_FEATURE_IMAGE`, which is not a declared feature; linking relies on the patched `rs-vips` using pkg-config.
- **FUTO backups are outside the contract.** The `/api/futo-backups/*` routes come from the npm package and are `ApiExcludeController`'d (`app.module.ts:75-77`), so they are not in the spec. The web admin Backups pages and `web/src/routes/+layout.ts` (`configureYucca`) use them.
- **The e2e suite hard-codes the container.** `e2e/src/utils.ts:96-98, 573-651` runs `docker exec`/`docker cp` against `immich-e2e-server` (for `immich-admin`, file moves, backups). The Rust server must run as that container for full-suite runs.
- **Local state.** `e2e/test-assets` (a submodule) is empty and `web/build` is absent. ffmpeg, exiftool, psql, uv and pkg-config are on the host; vips and mise are not. Two unrelated containers (`remedi-postgres`, `remedi-valkey`) are running, so default ports are probably taken.

## 1. Data safety and cut-over

### Schema decision
The Rust server keeps the `public` schema byte-for-byte and never runs DDL in it.

- **Existing database.** At boot, read `kysely_migrations` and compare the name set to the 118 names in `server/src/schema/migrations/ORDER`, embedded at build time.
  - Equal: proceed.
  - Any difference: refuse to start with a clear message.
  - The Rust server never writes to `kysely_migrations`.
- **Fresh database (e2e, tests).** Apply a baseline at `server-rs/crates/db/schema/baseline.sql`.
  - Generate it once by running the Node migrations against an empty vectorchord Postgres, then `pg_dump --schema-only` plus the data of `kysely_migrations` and any seed rows.
  - A `cargo xtask baseline` task regenerates it; the output is a generated file and is not hand-edited.
  - Vectorchord only; no pgvector-only path (judgement call, it matches your image).
- **Rust-only state** lives in a separate `immich_rs` schema: job queue tables and its own migration ledger.
  - `getSchemaDrift` inspects Node's own tables, so Node will not see it.
  - Rule: fork schema changes must be additive and live in `immich_rs`, so that Node rollback stays possible.
- **Boot checks.** Port the extension and version checks from `server/src/services/database.service.ts` (Postgres range, vchord availability, `reindexVectorsIfNeeded`, prewarm). Create the vector extension when it is missing, because a Postgres major upgrade drops it. Skip `runMigrations` and the drift check.
- **Advisory locks.** Keep the `DatabaseLock` numbers from `enum.ts:1048`, so Node and Rust exclude each other if both are started by accident.

### On-disk paths
- Port `server/src/cores/storage.core.ts` verbatim (folder names from `StorageFolder`, the `thumbs/<user>/<aa>/<bb>/…` layout) and unit-test it against a table dumped from Node.
- The database stores absolute paths (`ConvertToAbsolutePaths`), so reads always use the stored path. Only new files compute paths.
- Shadow runs must happen in a container with the same `/data` mount point as production.
- `IMMICH_RS_READONLY_MEDIA=1` makes the storage layer reject every write, unlink and rename, independent of mount flags.

### Stages
1. **Dev.** e2e database only.
2. **Shadow, read path.**
   - `pg_dump -Fc` production into a second Postgres container (same image).
   - Mount the real library `:ro`.
   - Set `IMMICH_IGNORE_MOUNT_CHECK_ERRORS=true` and `IMMICH_RS_READONLY_MEDIA=1`.
3. **Shadow, write path.**
   - Same cloned database, with a copy of the media tree.
   - On APFS, `cp -cR` makes a free clone; on Linux use `cp --reflink=auto` or rsync a subset.
   - Run the three real-data oracles from section 5.
4. **Cut-over.**
   - Stop the Node stack and take a `pg_dump`.
   - Swap the image in your compose file; keep the env and `/data` mount.
   - Keep the Python ML container until milestone M5.
5. **Rollback.**
   - Stop Rust and start the Node image.
   - The schema is unchanged and there is no drift.
   - Jobs pending in `immich_rs.job` are lost: run "missing" on each queue in the admin UI (the `*QueueAll` jobs are idempotent with `force=false`).
   - Redis must still be in the compose file for Node.

The remaining rollback risk is Rust writing rows Node misreads. The DB-state diff in section 5 mitigates that.

## 2. Architecture

### Workspace
A new top-level workspace at `server-rs/`.

- It is not added to the `native/` workspace, which is compiled into the mobile app; that would bloat `native/Cargo.lock` and couple the builds.
- `server-rs/Cargo.toml` copies the `[patch.crates-io]` block from `native/Cargo.toml`.
- It path-depends on `../native/crates/native_core` with `features = ["server", "thumbhash"]`.
- Every new crate has `#![forbid(unsafe_code)]`. This also avoids a conflict between the repo's no-comments rule and `native/`'s `// SAFETY:` rule.

| Crate | Owns |
|---|---|
| `xtask` | codegen, baseline regeneration, parity ledger, golden fixture refresh |
| `immich-openapi` | generated types, operation metadata, handler traits, validators |
| `immich-zod` | Zod-4-compatible validation runtime and issue types |
| `immich-core` | `ApiError`, `Ctx`, `Auth`, enums, system config model, events, JS-compatible JSON serialisers |
| `immich-db` | sqlx pool, repositories (one module per `server/src/repositories/*.ts`), baseline, ledger check |
| `immich-jobs` | Postgres queue, workers, cron, job registry |
| `immich-media` | `native_core` wrapper, ffmpeg/ffprobe, thumbnail, transcode and HLS command builders (port of `utils/media.ts`) |
| `immich-metadata` | exiftool pool, tag normalisation, timezone logic, geo lookup |
| `immich-storage` | StorageCore paths, storage templates, sanitize-filename, walker, watcher, send-file |
| `immich-services` | domain logic, one module per `server/src/services/*.ts` |
| `immich-api` | axum router, extractors, middleware, websocket, static and SSR, maintenance router |
| `immich-ml` | ONNX models and the `/predict` HTTP server (M5) |
| `immich-cli` (bin `immich`) | `serve`, `immich-admin <cmd>`, `ml`, `healthcheck` |
| `tools/shadow` | shadow diff harness |
| `tools/zod-dump` | Node script, the only non-Rust code |

### Process model
One process with one supervisor loop.

- `loop { mode = detect_maintenance(); run(mode).await }` replaces `main.ts`'s fork-and-worker dance.
- `AppRestart` shuts axum down gracefully and loops; there is no process exit.
- Maintenance mode is an alternative router in the same binary (port of `server/src/maintenance/*`).
- `IMMICH_WORKERS_INCLUDE/EXCLUDE` are still honoured: `api` only, `microservices` only, or both.
- Redis disappears. With one process, `serverSideEmit` events (`websocket.repository.ts:19-32`) become an in-process `tokio::sync::broadcast`, and no socket.io adapter is needed.

### Keeping the API responsive
- **Two tokio runtimes.** `api` runs axum and websockets; `jobs` runs the workers. Accidental blocking in a job handler cannot stall requests.
- **Two sqlx pools.** API 10 connections, jobs 10; sizes are configurable.
- **CPU work never runs on runtime threads.**
  - libvips decode, encode and thumbhash run on a dedicated `media` pool (`rayon::ThreadPool`). Size it and vips's own concurrency from `job.thumbnailGeneration.concurrency`.
  - bcrypt and large-file SHA-1 use `spawn_blocking`.
- ffmpeg and exiftool are child processes; the exiftool pool is sized from `metadataExtraction.concurrency` (it replaces `setMaxConcurrency`).
- ML inference runs in a separate child process (below).

### Queue concurrency
- One worker task per `QueueName` (19 queues).
- Each has a `Semaphore` whose permits come from `config.job[queue].concurrency`. Queues not in the config get 1, per `QueueService.updateConcurrency`.
- Permits are resized on `ConfigUpdate`.
- Defaults are in `config.dto.ts:751-765`.

### ML placement
`immich ml` is the same binary, serving the Python-compatible HTTP API (`/ping`, `/predict`).

- The server talks to ML only over HTTP, exactly as `machine-learning.repository.ts` does.
- Python and Rust ML are therefore interchangeable at any moment, and M1–M4 use the existing Python container.
- With `IMMICH_ML_EMBEDDED=true` the server spawns `immich ml` on first use and kills it after the model TTL. This mirrors `idle_shutdown_task` in `machine-learning/immich_ml/main.py`.
- Idle cost is zero and model memory goes back to the OS on exit.
- An embedded request that gets no answer within `MACHINE_LEARNING_WORKER_TIMEOUT` (300 s, 0 turns it off) kills the ML process, so the next request starts a new one. Time spent downloading a model, reported by `/status`, does not count.

### Interrupted jobs
- A job that fails because ML crashed, timed out or was unreachable runs once more after 30 s (`retries`). Node never retries. Other failures stay in the failed list at once, as in Node.
- Jobs left `active` by a server crash run again at the next start. After the third crash (`crashes`) the job is failed instead, so it cannot keep the server in a restart loop. A normal shutdown does not count.
- Builds older than `0002_job_interruptions` refuse to start once it is applied. To go back, delete that row from `immich_rs.migrations` first. The two extra columns do not affect older builds, and upgrading again later works.

### Allocator
Keep the `LD_PRELOAD` of libmimalloc with `MIMALLOC_PURGE_DELAY=0` from `server/bin/start.sh`. It covers Rust's system allocator and libvips's C allocations together.

## 3. Library choices

Verify versions in M0; I name crates from memory. The "verify" notes below are behaviours I did not test and that F0 must settle.

### HTTP surface

| Concern | Choice | Why and what to watch |
|---|---|---|
| HTTP | `axum` + `tower-http` | 24 h request timeout as in `app.common.ts`; 10 MB JSON limit; trust-proxy from `IMMICH_TRUSTED_PROXIES` |
| Websocket | `socketioxide` | The web uses `socket.io-client ~4.8` (Engine.IO v4, Socket.IO protocol v5), path `/api/socket.io`, websocket transport only. Rooms are user id and session id |
| Cookies and headers | `axum-extra` cookies, `sfv` for RFC 9651 | Upload headers (`Upload-Complete: ?1`, `Upload-Limit`) |
| Multipart | axum `Multipart`, streamed to disk with incremental SHA-1 | Port `file-upload.interceptor.ts` exactly: per-file filter, empty file gives 400 "File is empty", cleanup on abort, `x-immich-checksum` duplicate short-circuit returning 200 |
| Range and file serving | own `send_file` (~200 lines) | Mirrors Express `send`: weak ETag, Last-Modified, 206/416, If-Range. I believe `ServeFile` has no ETag (verify) |
| Static web | `ServeDir` with precompressed br/gzip | `immutable` cache header for `/_app/immutable`, then the SSR fallback from `api.service.ts` (406 without `text/html`, `Cache-Control: no-store`) |
| Compression | `tower-http` `CompressionLayer` | API responses only, as today |
| Helmet | small layer reading `server/helmet.json` and `web/build/.csp.json` | Port `utils/helmet.ts` |
| Zip download | `async_zip` streaming | Match archiver's settings in `download.repository.ts`, including the duplicate filename suffix |
| Swagger UI | embed the spec with `include_str!` plus static swagger-ui | Low priority |

### Data, jobs and auth

| Concern | Choice | Why and what to watch |
|---|---|---|
| Postgres | `sqlx` runtime-checked `query_as` with `FromRow`; `QueryBuilder` for dynamic queries | `server/src/queries/*.sql` is already `$n` Postgres SQL and ports almost mechanically. No `query!` macros: quoted camelCase columns and `json_agg` defeat nullability inference, and they force a live database at build. Compensate with a smoke test that executes every repository function |
| Vectors | bind embeddings as text with an explicit cast; `pgvector` crate only where vectors are read back | Keep `set local vchordrq.probes` inside the same transaction |
| Job queue | Postgres `FOR UPDATE SKIP LOCKED` in `immich_rs.job` | No maintained BullMQ-wire-compatible Rust client that I know of (verify in F0), and Redis-free is a memory and operations win. Parity mapping is below |
| Cron | `croner` plus a named-task registry | Supports the create/update-by-name that `cron.repository.ts` needs; evaluates in local TZ. Covers nightly, library scan, version check, backup and three integrity crons |
| Passwords and tokens | `bcrypt`, `sha2`, `rand`, `base64` | Session and API keys are SHA-256 of the token; `randomBytesAsText` strips non-word characters from base64 |
| Licence check | `rsa` + `sha2` | Public keys in `config.repository.ts` |
| OAuth/OIDC | `openidconnect` + `jsonwebtoken` | Port `oauth.repository.ts` (252 lines) and the OAuth half of `auth.service.ts` |
| Passkeys | `webauthn-rs-core` | The option JSON must match `@simplewebauthn/server` shapes; challenges are in the `auth_challenge` table; vendor the `aaguids` JSON |

Job queue parity with `job.repository.ts`:

- **Columns:** `(id, queue, name, data jsonb, state, priority, run_at, dedup_key, created_at, error)`.
- **Counts:** `active/completed/failed/delayed/waiting/paused`.
- **Lifecycle:** `removeOnComplete` deletes the row; failed rows are kept; attempts is 1.
- **Commands:** pause and resume per queue; `drain`; `clean(failed)` in batches; `searchJobs` up to 1000.
- **Dedup and ordering:** a unique partial index covers the `jobId` and `deduplication` cases in `getJobOptions`; priority 1 for `PersonGenerateThumbnail`; `delay` for `NotifyAlbumUpdate`; `removeJob`.
- **Wake-up:** `LISTEN/NOTIFY` instead of polling.

### Domain and platform

| Concern | Choice | Why and what to watch |
|---|---|---|
| File watching and walking | `notify` + debouncer, `ignore`/`walkdir` + `globset` | Replace chokidar and `@immich/walkrs` in `storage.repository.ts` |
| Storage templates | `handlebars` crate in strict mode with a custom escape function | Details in the risk register |
| Email | `lettre` + `minijinja` | Five react-email templates in `server/src/emails/`; render each once with Node to get the HTML skeleton, then templatise by hand. The preview endpoint needs visual parity, not byte parity |
| Apprise | spawn the `apprise` CLI as `apprise.repository.ts` does | Verify how Node invokes it |
| Plugins | `extism` Rust SDK (wasmtime) | Host functions from `workflow-execution.service.ts`. Instantiate lazily on first workflow run to keep idle RSS low; Node loads at bootstrap, and the difference is not visible through the API |
| exiftool | Perl exiftool via `-stay_open True -@ -` pool | Replicate `exiftoolOptions` in `metadata.repository.ts:160-186` (`readArgs`, `numericTags`, `-ee` for video, MWG, `^=` write trick). Timezone logic in the risk register |
| Geo timezone | `tzf-rs` | Replaces `geo-tz`; border results can differ |
| ffmpeg | `tokio::process` + JSON ffprobe | Port `media.repository.ts` and `utils/media.ts` (1159 lines) arg-for-arg; golden-test the argv |
| ONNX | `ort` (load-dynamic) + `ndarray` | Port `sessions/ort.py` provider and shape policy, CPU first |
| Tokenizers | `tokenizers` crate | Same Rust core Python binds, so tokenisation is identical |
| ML image prep | decode with libvips; resize with `fast_image_resize`; `imageproc` for affine warp and contours | Avoids the `opencv` crate. libvips decode should be close to PIL (verify), and the resize should approximate PIL bicubic (verify) |
| Model download | `hf-hub` | Keep Python's cache layout so the existing `model-cache` volume is reused |
| Logging | `tracing` + `tracing-subscriber` with a reload layer | Levels `verbose…fatal`, `IMMICH_LOG_FORMAT=json`, runtime level change from config |
| Metrics | `metrics` + `metrics-exporter-prometheus` | Ports 8081 and 8082, `IMMICH_TELEMETRY_INCLUDE`; match metric names only if you scrape them |
| Env and config | hand-written `Env` struct, `serde_yaml_ng` | 51 variables in `env.dto.ts`. Port `utils/config.ts` layering (default, database, file, env `IMMICH_CONFIG_*`) including per-field `sources` |
| User agent | hand-ported subset of `ua-parser-js` | Only `deviceType` and `deviceOS` on sessions |
| CLI | `clap` + `dialoguer` | 14 `immich-admin` commands in `server/src/commands/`; e2e drives the prompts over stdin |

## 4. OpenAPI as the source of truth

### Inputs
1. `open-api/immich-openapi-specs.json`, read-only and embedded.
2. `server-rs/spec/zod-meta.json`, produced once by `tools/zod-dump` and checked in as a generated file.

The dump script imports the built `server/dist` and walks the Nest route metadata. Per operation it emits:

- controller and method name, path, verb and success status;
- `@Authenticated` options, including `setup`, `permission: false` and `sharedLink`;
- for each request DTO, a walk of Zod 4's `_zod.def`: shape key order, node kind, coercion and preprocess flags, checks, custom error strings, and the source location of each `refine`/`transform`/`codec`.

Opaque JS functions cannot be dumped. They land in a generated checklist, `spec/manual-refinements.json`, for hand-porting. Introspection through `_zod.def` and the Nest metadata keys are the things to verify first.

### Codegen
`cargo xtask codegen` is a custom generator (`serde_json` + `quote` + `prettyplease`, about 2k lines), with output committed.

Off-the-shelf generators do not fit: progenitor is client-side, and openapi-generator's axum output cannot encode Zod semantics. The spec's keyword set is small enough to own: `type`, `format`, `pattern`, `enum`, `min/max`, `minItems/maxItems`, `minLength`, `anyOf` (15 uses), `additionalProperties`, `propertyNames`, `default`, 3.1-style `type: [T, "null"]`.

It generates:

- **`types.rs`**: 475 schemas as serde structs and enums.
  - Required and nullable becomes `Option<T>` serialised as `null`.
  - Optional becomes `Option<T>` with `skip_serializing_if`.
  - Optional and nullable becomes `Option<Option<T>>`.
- **`ops.rs`**: `enum OperationId` (302 variants) and `OperationMeta`.
  - Fields: method, path, success status, permission, admin-only, shared-link, public, setup, and the derived 500 message.
  - Source: `x-immich-permission` (267 operations), `x-immich-admin-only` (62), absence of `security`, the `key`/`slug` query parameters, and zod-meta.
- **`validate.rs`**: per operation, a validator from raw input (path map, query multimap, headers, JSON `Value`) to a typed params struct or `Vec<ValidationIssue>`.
- **`api/<tag>.rs`**: one trait per tag with a typed method per operation and no default bodies, plus `fn router<T: AllApis>() -> Router`.
  - Signature conformance is a compile error.
  - Binary and stream operations take and return raw `Request`/`Response`: 14 binary responses, 3 multipart, RUFH `/uploads`, `/sync/stream`.
- **Scaffold, once only:** `immich-api/src/handlers/<tag>.rs`, with every method returning `ApiError::NotImplemented(op)`. Work packages replace bodies in files they own. These files are not regenerated.

### Validation semantics
Implemented in `immich-zod`, driven by zod-meta. Error body, from `global-validation.pipe.ts`:

```json
{ "message": "Validation failed",
  "errors": [{ "code": "...", "path": ["a","0","b"], "message": "...",
               "minimum": 0, "maximum": 0, "inclusive": true, "exact": false, "format": "uuid" }] }
```

- Status 400.
- `path` segments are always strings.
- `minimum`/`maximum` appear only for `too_small`/`too_big`; `inclusive`/`exact` for those two; `format` only for `invalid_format`. Absent fields are omitted.
- Issue order follows Zod shape order.

Messages follow Zod 4's English locale, as seen in `server/src/controllers/asset.controller.spec.ts`:

- `Invalid input: expected string, received undefined`
- `Invalid UUID`
- `Too big: expected number to be <=90`
- `Invalid input: expected int, received number`

Custom behaviours from `validation.ts`:

- `stringToBool` accepts only `"true"` and `"false"`, case-sensitive.
- `queryParamArray` splits on commas.
- `isoDatetimeToDate` requires an offset.
- `toEmail` lowercases after a Unicode regex.
- `hexColor` prepends `#`.
- `uniqueIds` reports "Items must be unique".
- `nonEmptyPartial` and `JsonParsed` are ported as written.
- Path UUIDs are v4-only, per the spec pattern.

Whether unknown object keys are stripped is a "verify".

### Non-validation errors
From `global-exception.filter.ts` and `error.interceptor.ts`:

- The body is `{ "message": … }` only; Nest's `error` and `statusCode` are removed.
- `X-Correlation-ID` is always echoed or generated.
- Unknown errors give 500 `{ "message": "Failed to <op words>" }`.
- Still to capture from Node via the shadow harness and pin as tests: unknown routes, malformed JSON, 413.

### Automated checks
1. **Compile time:** every operation has a typed handler.
2. **`cargo xtask parity`:** counts `NotImplemented` markers per tag; milestone gates assert a list of tags is at zero.
3. **Response conformance:** with `IMMICH_RS_VALIDATE_RESPONSES=1`, a tower layer validates each JSON response against the operation's schema using the `jsonschema` crate, with `additionalProperties: false` injected. All e2e and shadow runs use it.
4. **Validation corpus:**
   - Port every expectation in `server/src/controllers/*.controller.spec.ts` into a data file run against the Rust router.
   - A mutation fuzzer in `tools/shadow` drops, retypes and out-of-ranges fields for every operation and diffs the 400 bodies against Node.
5. **SQL smoke test:** runs every repository function against the baseline database.

## 5. Parity verification

### e2e as oracle
`server-rs/docker/e2e.override.yml` replaces only the `immich-server` build in `e2e/docker-compose.yml` and keeps `container_name: immich-e2e-server`. Nothing in `e2e/` is edited.

```sh
docker compose -f e2e/docker-compose.yml -f server-rs/docker/e2e.override.yml up -d --build
cd e2e && VITEST_DISABLE_DOCKER_SETUP=true pnpm exec vitest --run src/specs/server/api/album.e2e-spec.ts
PLAYWRIGHT_DISABLE_WEBSERVER=1 pnpm exec playwright test --project=web
```

- For a fast inner loop, run the binary on the host on port 2285 against compose Postgres (port 5435). This works for specs that do not `docker exec`.
- The full-suite baseline is unknown until M0 runs it against Node; record that as `server-rs/parity/e2e-baseline.json`.
- Spec files: 21 under `server/api`, 4 under `server/cli`, 1 under `immich-admin`, 3 under `maintenance/server`, 2 under `web`, 3 under `maintenance/web`.

### Shadow diff harness (`tools/shadow`)
- Restore one snapshot into two databases.
- Run the Node image and the Rust image, each on its own database and its own media clone.
- Replay:
  - an auto-generated GET sweep over every parameterless or id-enumerable operation;
  - YAML mutation scenarios;
  - the mutation fuzzer.
- Diff status, selected headers and parsed JSON, with a small normalisation list (generated ids, `createdAt`/`updatedAt`, tokens).
- After each scenario, diff database state per table with ordered `SELECT`s and the same normalisation. This is the check that protects rollback.

### Real-data oracles
Run on the cloned production database, where Node has already processed everything:

1. **Metadata:** re-extract into a temp table and diff against the existing `asset_exif` rows and `asset.localDateTime`/`fileCreatedAt`.
2. **Storage template:** compute the template path for every asset and compare with `originalPath`; the expected difference is zero.
3. **Checksums and dimensions:** recompute for a sample.

### ML parity (M5)
Send identical requests to the Python `/predict` and to `immich ml`. The thresholds below are proposed targets, to be calibrated in M5:

- CLIP image and text: cosine ≥ 0.999.
- Face boxes: ±1 px, score ±1e-3; face embedding cosine ≥ 0.995.
- OCR: text exact on ≥ 98% of boxes, boxes ±2 px.
- Cross-check: smart-search top-20 overlap ≥ 18/20 using Rust text embeddings against the existing image embeddings.

`machine-learning/test_main.py` and `responses.json` are porting references.

## 6. Milestones

Sizes are rough hand-written Rust lines. Each exit also requires its tags at zero in `xtask parity` and response validation switched on.

| Milestone | Scope | Exit criteria | Size |
|---|---|---|---|
| M0 Foundation | workspace, `native_core` link spike, zod-dump, codegen, `immich-zod`, error/auth/ctx skeleton, baseline, compose override, shadow skeleton, Node e2e baseline | `cargo build`; router serves all 302 routes as 501; `/api/server/ping` works; validation corpus for ported DTOs passes | ~6k + ~25k generated |
| M1 Boot, auth, shell | env, system config, system metadata, DB checks, auth (password, sessions, API keys, shared-link auth, pin code), users and user-admin, preferences, server info, onboarding, licence, websocket connect, static and SSR, helmet, `immich-admin` basics | e2e `server`, `system-config`, `system-metadata`, `api-key`, `session`, `user-admin`, `immich-admin`, CLI `login`/`server-info`/`version`; Playwright `web/auth` | ~9k |
| M2 Read path and simple writes | assets read and update, asset files, thumbnail/original/playback serving, timeline, albums, shared links, tags, stacks, partners, activity, memories, map, views, trash, download, people read, metadata search, text search via Python ML, resource and websocket events | e2e `album`, `shared-link`, `tag`, `stack`, `trash`, `download`, `map`, read-only parts of `asset`/`search`/`person`; shadow GET sweep clean on the production clone; browse your real library read-only | ~14k |
| M3 Upload and job pipeline | job queue, queue and job endpoints, cron, multipart upload, bulk upload check, sidecars, metadata extraction (exiftool, timezone, reverse geocode and geodata import), thumbnails, thumbhash, storage template, video transcode, asset delete, file delete, user delete and usage sync, editor jobs | e2e `asset-upload`, `asset`, `jobs`, `search` (metadata), CLI `upload`; Playwright `web/websocket`; real-data oracles 1–3 clean | ~14k |
| M3b ML-driven jobs (Python ML over HTTP) | smart search, duplicate detection, face detection, facial recognition clustering, person thumbnails, person management, OCR, cluster groups, memory generation | e2e `person`, full `search`; shadow scenario clean on a 500-asset subset. **First cut-over candidate: Rust server plus the Python ML container** | ~7k |
| M4 Remaining domains | external libraries and watcher, notifications and email, OAuth, passkeys, integrity, database backups, maintenance mode, workflows and plugins, HLS, resumable uploads, sync stream, version check, telemetry, remaining admin commands | e2e `library`, `oauth`, `integrity`, `maintenance/server/{maintenance,database-backups}`; Playwright `maintenance`; parity at 0 for all 302 operations | ~15k |
| M5 ML in Rust | `immich-ml` (CLIP, faces, OCR), embedded child mode, model cache compatibility | ML parity thresholds; `test_main.py` cases ported; Python container removed | ~5k |
| M6 Hardening | idle RSS measurement, soak under a full library re-thumbnail, final image, production cut-over; stop building `server/` and `machine-learning/` | idle RSS target met; full e2e and Playwright equal to the Node baseline | ~2k |

Real use starts at M3b: every job the web UI triggers works, with Python ML still serving inference.

After M2 the server can already be used for browsing on the cloned database. That is the right time to check Dart JSON tolerance if you care about mobile.

Deferrable packages within M4 are the sync stream (needed only by mobile), resumable uploads, HLS, and passkeys. Skip any you do not use.

## 7. Work packages

### Foundation
Must land first, serially, by one agent or pair: F0 → F1 → F2 → F3 → F4.

- **F0 Spikes.**
  - Link `native_core` (`server` feature) into a plain binary on macOS and in `base-server-dev`.
    - If napi symbols do not resolve, apply the fallback: gate the derives in `native/crates/native_core/src/{image,io}.rs` behind a new `napi` feature using `cfg_attr`, as `codecs/src/color.rs:41` already does. `native_core_node` enables it.
    - The change is additive and does not affect mobile.
  - Confirm the `handlebars` crate accepts hyphenated identifiers such as `album-startDate-y`.
  - Confirm `socketioxide` handshakes with `socket.io-client` 4.8.
  - Confirm the BullMQ-compatibility assumption from section 3.
- **F1 zod-dump and codegen** (`xtask`, `immich-openapi`, `immich-zod`).
- **F2 Core** (`immich-core`): `ApiError`, `Ctx`, `Auth`, the `JsDate` and JS-number serialisers, the `Permission` enum, the event bus.
- **F3 DB** (`immich-db`): pools, baseline, ledger check, transaction helper, shared query fragments from `utils/database.ts` (`withExif`, `withFiles`, `withFacesAndPeople`, …), `AccessRepository`.
- **F4 API shell** (`immich-api`): router, middleware stack, auth extractor, scaffolded handlers, websocket gateway, e2e override image, CI script.

### Conventions
Enforced by review and clippy config.

- **Layering stays the same:** handler → service function → repository. Handlers contain one call.
- **Errors:** return `ApiResult<T> = Result<T, ApiError>`.
  - Constructors: `ApiError::bad_request(msg)`, `::unauthorized`, `::forbidden`, `::not_found`, `::validation(issues)`.
  - `From<sqlx::Error>` and `From<io::Error>` map to `Internal`, which renders `Failed to <op>`.
  - Repositories never construct HTTP errors.
- **Auth:** handlers receive `Auth` (port of `AuthDto`: user, session, api_key, shared_link) from an extractor configured by `OperationMeta`. No handler parses credentials.
- **Access:** `ctx.access.require(&auth, Permission::AssetRead, &ids).await?` and `ctx.access.check(..) -> HashSet<Uuid>`.
  - The message text is ``Not found or no {permission} access``, per `utils/access.ts`.
  - Call it before touching the resource.
- **DB:** one struct per repository in `immich-db::repos::<name>`, with methods named as in TS and taking `impl PgExecutor`.
  - SQL is copied from `server/src/queries/<name>.sql` where a snapshot exists.
  - Each method has a smoke-test entry.
  - Lists of ids use `= any($1::uuid[])`; there is no chunking.
- **DTOs:** only generated types cross the HTTP boundary.
  - Mappers are `impl From<Row> for XResponseDto` or `fn map_x(..)`, placed beside the service like the TS `mapX`.
  - Dates use `JsDate`; floats use the JS-number serialiser.
- **Events:** `ctx.events.emit(Event::AssetTrash { .. }).await`, with handlers registered in one table per service module (port of `@OnEvent`, including priority).
- **Websocket:** `ctx.ws.client_send(room, ClientEvent::OnAssetUpdate(dto))`, with an enum for `ClientEventMap`.
- **Resource events:** after a successful write, call `ctx.resources.send(ResourceEvent { user_ids, changed, deleted })` following the rules in `server/AGENTS.md`.
- **Jobs:** `ctx.jobs.queue(JobItem::AssetGenerateThumbnails { id, source }).await`.
  - `JobItem` is one enum mirroring `server/src/types.ts`.
  - Handlers are registered as `(JobName, QueueName, fn)`, with a startup assertion of exactly one handler per name.
  - Chaining lives only in `jobs::on_done`, a port of `JobService.onDone`.
- **Style:** no code comments; no `unsafe`; no `unwrap` outside tests.
- **File ownership:** each package owns only its listed files plus its handler file.
  - Additions to `immich-core` enums go through a single "core additions" PR per milestone to avoid conflicts.

### Parallel packages
After foundation. Each is verified by `cargo test -p <crate> <module>` plus the listed e2e command; "e2e X" means `cd e2e && VITEST_DISABLE_DOCKER_SETUP=true pnpm exec vitest --run src/specs/server/api/X.e2e-spec.ts`.

#### M1

| # | Package | TS to port | Rust owns | Verify |
|---|---|---|---|---|
| A1 | Config and server info | `utils/config.ts`, `dtos/config.dto.ts`, `system-config`, `system-metadata`, `server`, `version` services; `config`, `server-info`, `system-metadata`, `version-history` repos | `services::{config,server}`; handlers `system_config`, `server`, `config_*` | e2e `server`, `system-config`, `system-metadata` |
| A2 | Auth and sessions | `auth.service.ts` (non-OAuth), `session`, `api-key`, `auth-admin` services; `crypto`, `session`, `api-key` repos; `utils/request.ts` | `services::{auth,session,api_key}`, auth extractor | e2e `session`, `api-key` |
| A3 | Users | `user`, `user-admin` services; `shared/user-methods.ts`; `utils/preferences.ts`, `profile-image.ts`; `user` repo | `services::user*` | e2e `user-admin` |
| A4 | Web shell and websocket | `app.common.ts`, `api.service.ts`, `utils/helmet.ts`, `websocket.repository.ts`, `resource.repository.ts` | `api::{static_files,ssr,ws}` | Playwright `web/auth` |
| A5 | Admin CLI | `commands/*`, `cli.service.ts` | `immich-cli::admin` | vitest on `immich-admin.e2e-spec.ts` |

#### M2

| # | Package | TS to port | Rust owns | Verify |
|---|---|---|---|---|
| B1 | Assets, read and update | `asset.service.ts`, `asset-file.service.ts`, `asset.repository.ts` (1269 lines), `asset-edit`, `asset-file` repos; `asset-response.dto.ts` mappers; `utils/asset.util.ts` | `services::asset`, `repos::asset*` | e2e `asset` (read cases) |
| B2 | Media serving | read half of `asset-media.service.ts`; `utils/file.ts` | `storage::send_file`, handler `asset_media` | shadow header diff; range tests |
| B3 | Timeline and views | `timeline`, `view` services; time-bucket queries | `services::{timeline,view}` | shadow GET sweep |
| B4 | Albums and activity | `album`, `activity` services; `album`, `album-user`, `activity` repos | `services::{album,activity}` | e2e `album` |
| B5 | Shared links and SSR OG tags | `shared-link` service and repos | `services::shared_link` | e2e `shared-link` |
| B6 | Tags, stacks, partners, trash | the corresponding services and repos; `utils/tag.ts` | `services::{tag,stack,partner,trash}` | e2e `tag`, `stack`, `trash` |
| B7 | Search | `search.service.ts`, `search.repository.ts`, the search builders in `utils/database.ts:455-1150`, `search.dto.ts`, `utils/search-*.ts` | `services::search`, `repos::search` | e2e `search`; shadow sweep with generated filters |
| B8 | Map, memories read, download | `map`, `memory`, `download` services and repos | `services::{map,memory,download}` | e2e `map`, `download` |

#### M3

| # | Package | TS to port | Rust owns | Verify |
|---|---|---|---|---|
| C1 | Job system | `job.repository.ts`, `job.service.ts`, `queue.service.ts`, `cron.repository.ts`, `queue*.dto.ts` | `immich-jobs`, handlers `queues`, `jobs` | e2e `jobs`; queue state unit tests |
| C2 | Upload | `asset-media.service.ts` (write), both upload interceptors, `asset-media.dto.ts` | `api::upload`, `services::asset_media` | e2e `asset-upload`; CLI `upload` |
| C3 | Metadata | `metadata.service.ts` (1174 lines), `metadata.repository.ts`, the reverse-geocode half of `map.repository.ts`, sidecar jobs | `immich-metadata`, `services::metadata` | Node golden fixtures; oracle 1 |
| C4 | Images | `media.service.ts` thumbnail paths, image half of `media.repository.ts`, `utils/editor.ts`, `utils/transform.ts` | `immich-media::image`, `services::media` | thumbnail dimension, format and thumbhash equality against Node |
| C5 | Video | `transcoding.service.ts`, `utils/media.ts`, ffmpeg half of `media.repository.ts` | `immich-media::ffmpeg` | golden argv corpus from Node per config and probe |
| C6 | Storage | `storage.core.ts`, `storage-template.service.ts`, `storage.service.ts`, `storage`, `move` repos, `utils/storage.ts` | `immich-storage` | golden template corpus; oracle 2 |
| C7 | Deletion and background tasks | delete paths in `asset.service.ts`; user delete and usage sync; session, audit and tag cleanup | `services::cleanup` | e2e `trash`, `asset` (delete) |

#### M3b

| # | Package | TS to port | Rust owns | Verify |
|---|---|---|---|---|
| D1 | ML client and smart search | `machine-learning.repository.ts`, `smart-info.service.ts`, the CLIP dim-size logic in `database.repository.ts` | `services::smart_info`, `core::ml_client` | e2e `search` (smart); shadow |
| D2 | People | `person.service.ts` (1032 lines), `person.repository.ts` (1020 lines), `person-user`, `cluster-group`, `face` controller | `services::person` | e2e `person`; clustering diff on a fixed embedding set |
| D3 | Duplicates and OCR | `duplicate.service.ts`, `ocr.service.ts` and their repos; `utils/duplicate.ts` | `services::{duplicate,ocr}` | shadow DB-state diff |

#### M4

| # | Package | TS to port | Rust owns | Verify |
|---|---|---|---|---|
| E1 | Libraries | `library.service.ts` (680 lines), `library.repository.ts`, the watcher and walker in `storage.repository.ts` | `services::library`, `storage::{walk,watch}` | e2e `library` |
| E2 | Notifications and email | `notification*.service.ts`, `email`, `apprise`, `notification` repos, `emails/*` | `services::notification`, templates | SMTP capture test; shadow preview |
| E3 | OAuth | OAuth half of `auth.service.ts`, `oauth.repository.ts` | `services::oauth` | e2e `oauth` |
| E4 | Passkeys | `passkey.service.ts`, `webauthn`, `passkey`, `auth-challenge` repos | `services::passkey` | ported unit vectors; manual browser test |
| E5 | Integrity | `integrity.service.ts` (742 lines) and repo | `services::integrity` | e2e `integrity` |
| E6 | Backups and maintenance | `database-backup.service.ts`, `maintenance.service.ts`, `maintenance/*`, `utils/database-backups.ts`, `utils/maintenance.ts` | `services::{backup,maintenance}`, `api::maintenance` | maintenance vitest config; Playwright `maintenance` |
| E7 | Workflows and plugins | `plugin`, `workflow`, `workflow-execution` services and repos | `services::{plugin,workflow}` | `server/test/medium/specs/workflow` cases ported |
| E8 | HLS | `hls.service.ts`, `video-stream.controller.ts` and repo, realtime paths in `transcoding.service.ts` | `services::hls` | manual playback; playlist diff against Node |
| E9 | Resumable upload | `asset-upload.service.ts` and repo, `asset-upload.dto.ts` | `services::asset_upload` | protocol tests including 104, 409 and offsets |
| E10 | Sync | `sync.service.ts` (1051 lines), `sync.repository.ts` (871 lines), `sync.dto.ts`, `utils/sync.ts`, the checkpoint repo | `services::sync` | port `server/test/medium/specs/sync`; shadow JSON-lines diff |
| E11 | Telemetry | `telemetry.repository.ts`, `telemetry.service.ts` | `core::telemetry` | scrape diff |

#### M5

| # | Package | TS/Python to port | Rust owns | Verify |
|---|---|---|---|---|
| G1 | ML runtime | `sessions/*`, `models/base.py`, `cache.py`, `main.py`, `schemas.py`, `config.py` | `immich-ml::{server,session,cache}` | `/ping`; error codes |
| G2 | CLIP | `models/clip/*`, `transforms.py` | `immich-ml::clip` | cosine threshold |
| G3 | Faces | `models/facial_recognition/*` | `immich-ml::face` | box and embedding thresholds |
| G4 | OCR | `models/ocr/*` | `immich-ml::ocr` | text and box thresholds |

## 8. Risk register

| Risk | Why it is hard | Mitigation |
|---|---|---|
| Zod messages, coercion and issue order | The spec lacks order, transforms, refinements and custom messages | zod-dump; ported controller-spec corpus; mutation fuzzer against Node; hand-port checklist |
| JSON serialisation details | JS `toISOString` (ms, `Z`) versus dates nested inside `json_agg` (µs, `+00:00`); `1` versus `1.0`; null versus absent set by each `mapX` | `JsDate` and JS-number serialisers; per-field decisions come from the shadow diff, not from reading code; response-schema validation |
| exiftool-vendored date and timezone logic | Offsets from tags, UTC-delta inference, GPS lookup, `defaultVideosToUTC`, backfill; Immich's own `UTC+0` special case at `metadata.service.ts:1020-1024`; `tzf-rs` borders differ from `geo-tz` | Port the vendored TS file by file; golden fixtures generated by Node over `e2e/test-assets` and a sample of your library; oracle 1; accept and list border-only differences |
| Storage template output moves files | handlebars.js HTML-escapes values (`&` becomes `&amp;` in paths today); luxon tokens are in the server's local TZ and locale; `sanitize-filename` edge cases; the `+N` duplicate rule | Custom escape function matching handlebars.js; hand-written formatter for the 19 tokens in `storageTokens`; golden corpus from Node; oracle 2 must be zero before cut-over; keep `storageTemplate.enabled` as is and do not run the migration job in the first week |
| `native_core` reuse | napi coupling; `[patch]` blocks; needs libvips ≥ 8.19 | F0 spike with the `cfg_attr` fallback; build in `base-server-dev`, which already compiles the addon |
| socket.io protocol | Handshake, auth failure (`error: 'unauthorized'` then disconnect), room semantics; web's resource manager depends on `ResourceEventV1` | F0 handshake test; Playwright `websocket`; e2e `waitForWebsocketEvent` paths |
| Vector queries | `set local vchordrq.probes`, halfvec casts, `reindexVectorsIfNeeded` list counts, CLIP dim-size change | Copy SQL from the snapshots; smoke tests on the real image; test dim-size change on a scratch database only |
| Facial recognition clustering | Order-dependent, stateful algorithm | Fixed-seed fixture of embeddings; compare cluster assignments with Node |
| Job semantics drift | BullMQ dedup, delay and priority; the `waitForQueueCompletion` contract used by e2e | Queue unit tests per rule in `getJobOptions`; e2e `jobs` |
| Sync stream | Checkpoint and ack protocol, backfill, per-type cursors, back-pressure, in-stream error handling | Isolated package E10; port the medium sync tests; deferrable |
| OAuth edge cases | PKCE and state cookies, mobile redirect override, claim mapping, signing-algorithm config, auto-register | e2e `oauth` against `packages/e2e-auth-server`; shadow scenarios |
| Upload edge cases | Field order versus file part, abort cleanup, quota, live-photo pairing, RUFH interim 104 | Port multer semantics deliberately; e2e `asset-upload`; a hyper-level test for 104 |
| ffmpeg argument drift | 1159 lines of codec, hardware-accel and tone-map branching | Golden argv corpus generated from Node's `utils/media.spec.ts` cases |
| ML numeric drift | Decode, resize and warp differences | libvips decode; thresholds in section 5; no re-embedding of the library |
| FUTO backups absent | Web Backups pages and possibly `+layout.ts` call missing routes | `/api/futo-backups/*` returns 404 JSON; Playwright check in M1 that the layout tolerates it; `futo-backups` specs excluded from gates |
| wasmtime memory | The core plugin is JS in wasm | Lazy instantiation; measure in M6 |
| Scope | About 50k lines of TS with a long tail | Milestone gates; the deferrable list; the parity ledger keeps status honest |

## 9. Dev environment

### Host (macOS)
```sh
brew install mise vips
pkg-config --modversion vips     # need >= 8.19; otherwise build only in Docker
git submodule update --init e2e/test-assets
mise trust && mise install node pnpm rust
```

Without mise, the equivalents of `mise //e2e:ci-setup` and the web build are:

```sh
pnpm --filter @immich/sdk install --frozen-lockfile && pnpm --filter @immich/sdk build
pnpm --filter @immich/cli install --frozen-lockfile && pnpm --filter @immich/cli build
pnpm install --filter immich-e2e... --frozen-lockfile
pnpm --filter immich-web install --frozen-lockfile && pnpm --filter immich-web build
pnpm install --filter immich --frozen-lockfile && pnpm --filter immich build   # only for zod-dump and Node goldens
```

### Postgres
Two existing containers probably hold the default ports, so these use others.

```sh
docker run -d --name immich-rs-pg -p 5440:5432 --shm-size 128m \
  -e POSTGRES_PASSWORD=postgres -e POSTGRES_USER=postgres -e POSTGRES_DB=immich \
  ghcr.io/immich-app/postgres:19-vectorchord1.5.0 \
  -c fsync=off -c shared_preload_libraries=vchord.so
```

No Redis is needed for Rust. The e2e compose file still starts valkey, which is harmless.

### Run on the host
```sh
cd server-rs && DB_URL=postgres://postgres:postgres@127.0.0.1:5440/immich \
  IMMICH_MEDIA_LOCATION=$PWD/.data IMMICH_PORT=2285 IMMICH_ENV=testing \
  IMMICH_BUILD_DATA=$PWD/.build cargo run -p immich-cli -- serve
```

Other everyday commands:

- **Node reference** for the shadow harness: `docker compose -f e2e/docker-compose.yml build immich-server`, run on port 2283 against the second database.
- **Checks:** `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.

### Final image
`server-rs/Dockerfile` reuses the existing `web`, `cli` and `plugins` stages from `server/Dockerfile` unchanged.

```dockerfile
FROM ghcr.io/immich-app/base-server-dev:202612172100 AS rust
COPY --from=ghcr.io/jdx/mise:2026.12.10 /usr/local/bin/mise /usr/local/bin/mise
COPY mise.toml mise.lock /usr/src/app/
COPY native/mise.toml /usr/src/app/native/
ENV MISE_TRUSTED_CONFIG_PATHS=/usr/src/app/mise.toml:/usr/src/app/native/mise.toml \
    RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN mise --cd /usr/src/app/native install --locked rust conda:nasm
WORKDIR /usr/src/app
COPY native ./native
COPY server-rs ./server-rs
COPY open-api/immich-openapi-specs.json ./open-api/
COPY server/src/schema/migrations/ORDER ./server/src/schema/migrations/ORDER
COPY server/helmet.json ./server/helmet.json
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/src/app/server-rs/target \
    cd server-rs && cargo build --release --locked -p immich-cli && cp target/release/immich /immich

FROM ghcr.io/immich-app/base-server-prod:202612172100
WORKDIR /usr/src/app
COPY --from=rust /immich /usr/local/bin/immich
COPY --from=web /usr/src/app/web/build /build/www
COPY --from=cli /output/cli-pruned ./cli
COPY --from=plugins /usr/src/app/packages/plugin-core/dist /build/plugins/immich-plugin-core/dist
COPY --from=plugins /usr/src/app/packages/plugin-core/manifest.json /build/plugins/immich-plugin-core/manifest.json
COPY server/helmet.json /usr/src/app/server/helmet.json
COPY server-rs/docker/bin/ /usr/src/app/server/bin/
ENV PATH="${PATH}:/usr/src/app/server/bin" IMMICH_ML_EMBEDDED=false
VOLUME /data
EXPOSE 2283
ENTRYPOINT ["tini", "--", "/bin/bash", "-c"]
CMD ["start.sh"]
HEALTHCHECK CMD immich-healthcheck
```

- **Scripts.** `server-rs/docker/bin/` holds copies of `start.sh` and `immich-healthcheck` and adds an `immich-admin` wrapper.
  - `start.sh` keeps the `*_FILE` handling and the mimalloc preload and ends with `exec immich serve`.
  - The `immich-admin` wrapper runs `immich immich-admin "$@"`.
- **Build metadata.** Carry over the `IMMICH_BUILD*` args and envs from the existing Dockerfile; e2e `server` specs assert on them.
- **M5 addition.** Copy `libonnxruntime.so` from the official release and set `ORT_DYLIB_PATH`.
- **Base image contents.** I assume `base-server-prod` ships ffmpeg, exiftool, libvips, mimalloc, tini and the Postgres client tools, because the current server needs them; verify with `docker run --rm … which`.

## Decisions for you

1. **Postgres job queue and no Redis.** I chose this over BullMQ compatibility; the cost is that queued jobs do not survive a rollback to Node. If seamless queue hand-off matters more than dropping Redis, say so before C1.
2. **FUTO backups not ported.** They are outside the spec. If the admin Backups feature is how your off-site backup actually runs, this decision needs revisiting.
3. **Mobile.** The sync stream (E10) is about 2.4k lines of TS that only mobile needs. It is scheduled in M4 and can be skipped.
4. **ML hardware.** The plan assumes CPU inference. If you use CUDA, OpenVINO or CoreML today, M5 grows.

### Critical Files for Implementation
- open-api/immich-openapi-specs.json
- server/src/validation.ts
- server/src/services/auth.service.ts
- server/src/repositories/job.repository.ts
- native/crates/native_core/src/image.rs

## Decisions made (2026-12-19)

- **Production target:** the server ran Immich v3.4.2 (`b6b4b80df`, 104 migrations) on `ghcr.io/immich-app/postgres:14-vectorchord0.4.3-pgvectors0.2.0` (PG 14.19, vchord 0.4.3, vector 0.8.1), linux/arm64. The Rust server targets this repo's HEAD schema (117 migrations), so it must upgrade a v3.4.x database by applying the 13 newer migrations itself (package U1).
- **FUTO backups:** disabled. Backups are handled outside Immich, so `/api/futo-backups/*` answers as an installation where FUTO was never set up: reads return empty results, changes return 400, and file listings return 404 (`crates/immich-api/src/futo_disabled.rs`). The finished port stays in `crates/immich-futo-backups` but is not linked into the server. The nightly Immich database dump is unaffected.
- **ML hardware:** CPU only (`MACHINE_LEARNING_EXECUTION_PROVIDERS=cpu`, `MACHINE_LEARNING_MODEL_ARENA=false`), linux/arm64, models ViT-B-32__openai, buffalo_l, PP-OCRv5_mobile.
- **Baseline memory to beat (docker stats):** immich-server 623 MiB, immich-machine-learning 39 MiB idle.
