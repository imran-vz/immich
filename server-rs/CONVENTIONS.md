# Work package conventions

Read `server-rs/PLAN.md` (sections 4, 7) first. Personal fork; parity target is the Node server in `server/` and the spec `open-api/immich-openapi-specs.json`.

## Crates
- `immich-openapi`: generated types (`immich_openapi::*`), `OperationId`, `<Op>Params`/`<Op>Request`, `ValidationIssue`, `js::{JsDate, js number serializer}`. Regenerate with `cargo xtask codegen` / `cargo xtask codegen-api`; never hand-edit `src/generated/`.
- `immich-core`: `ApiError`/`ApiResult`, `Env`, enums, `crypto`, `events`, logging.
- `immich-db`: `Db { api, jobs }`; repositories live in `immich-db/src/repos/<name>.rs` as free async functions taking `impl sqlx::PgExecutor<'_>` (or `&PgPool`), named like the TS methods in snake_case, returning row structs (`#[derive(sqlx::FromRow)]`). Copy SQL from `server/src/queries/<name>.repository.sql` where a snapshot exists. Use `= any($1::uuid[])` for id lists.
- `immich-services`: domain logic, one module per TS service; functions take `&Ctx` and `&Auth`. Map rows to generated DTOs with `map_x` functions beside the service.
- `immich-api`: handlers in `src/handlers/<tag>.rs` (scaffolded stubs returning `ApiError::NotImplemented`). Handler signature: `ctx: &Ctx, auth: Auth (omitted for public ops), req: &mut Req, input: <Op>Request | <Op>Params (omitted if none), body: Body (raw ops only)` → `ApiResult<T | Vec<T> | () | Response>`. Handlers make one service call. `req.set_header`, `req.append_cookie`, `req.set_status` for response tweaks.

## Rules
- Only edit files your package owns (listed in your brief). If you need something in a file you don't own, add it in a new file in your own module, or report it. You may append `pub mod x;` lines to `lib.rs`/`mod.rs` files for modules you own. Several agents work in this tree at the same time: re-read a file right before editing it, and if `cargo build` fails in a crate you don't own, wait a minute and retry rather than "fixing" it.
- No code comments. No `unsafe`. No `unwrap()`/`expect()` outside tests. Add deps with `cargo add -p <crate>`.
- Errors: `ApiError::bad_request("<exact Node message>")` etc. Copy Node's messages verbatim.
- Access checks (once the access package lands): `immich_services::access::require_access(ctx, &auth, Permission::X, &ids).await?` before touching a resource.
- Resource events for the web cache: `immich_services::resource::send(ctx, ResourceEvent { user_ids, changed, deleted })` per `server/AGENTS.md`.
- Websocket: `ctx.ws.client_send([room], ClientEvent::...)`.
- JSON output must match Node byte-for-byte where practical: dates via `JsDate` (ms precision `Z`), numbers via the JS serializer, null vs absent as the TS mapper does.

## Testing
- Dev Postgres: `immich-rs-pg` on 127.0.0.1:5440 (postgres/postgres). Create your own database(s) named `immich_<package>_*`; the Rust server applies the baseline schema to an empty DB on boot.
- Run your own server on your assigned port: `DB_URL=postgres://postgres:postgres@127.0.0.1:5440/immich_<pkg> IMMICH_PORT=<port> IMMICH_MEDIA_LOCATION=$PWD/.data/<pkg> cargo run -p immich-cli -- serve`.
- Node reference: image `immich-server:latest` (a retag of `ghcr.io/immich-app/immich-server:commit-00a031ff91a4fd135e04304ef485f4271e8efaf7`, the HEAD build; if missing, retag it, never build). Node containers must not share Redis (config events leak across DB indexes): start your own `docker run -d --name immich-redis-<pkg> -p <nodeport+1000>:6379 redis:7-alpine` and point Node at it (`REDIS_PORT=<nodeport+1000>`); remove it when done. Start your own container on your assigned Node port against a separate DB: `docker run -d --name immich-node-<pkg> -p <nodeport>:2283 -e DB_URL=postgres://postgres:postgres@host.docker.internal:5440/immich_node_<pkg> -e REDIS_HOSTNAME=host.docker.internal -e REDIS_PORT=<nodeport+1000> -e IMMICH_IGNORE_MOUNT_CHECK_ERRORS=true -e IMMICH_CONFIG_MACHINE_LEARNING_ENABLED=false immich-server:latest`. Diff responses for identical request sequences. Remove your container when done.
- Do NOT run `server-rs/scripts/e2e.sh`, `parity-report.sh`, `dev-rust.sh` or build Docker images: the e2e stack uses fixed ports and is run by the coordinator. Read the relevant `e2e/src/specs/**` files and reproduce their request sequences with curl or Rust integration tests instead.
- Before reporting: `cargo build --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo test -p <your crates>`.

## Test data with real assets (M2+)
Uploads and thumbnail generation aren't ported yet, so use Node to create assets and point Rust at the same DB and files:
1. `H=$PWD/.data/<pkg>; mkdir -p $H` (absolute host path under `server-rs/.data/`).
2. Start Node with the media folder mounted at the *same absolute path*: `docker run -d --name immich-node-<pkg> -p <nodeport>:2283 -v $H:$H -e IMMICH_MEDIA_LOCATION=$H -e DB_URL=postgres://postgres:postgres@host.docker.internal:5440/immich_<pkg>_src -e REDIS_HOSTNAME=host.docker.internal -e REDIS_PORT=<nodeport+1000> -e IMMICH_IGNORE_MOUNT_CHECK_ERRORS=true -e IMMICH_CONFIG_MACHINE_LEARNING_ENABLED=false immich-server:latest`. Stored paths are then valid on the host too.
3. Sign up/log in on Node, upload files from `e2e/test-assets/` (`curl -F assetData=@... -F deviceAssetId=x -F deviceId=y -F fileCreatedAt=... -F fileModifiedAt=...` to `POST /api/assets`), wait for jobs (`GET /api/jobs` until active+waiting = 0).
4. Stop Node (`docker stop`), clone the DB (`CREATE DATABASE immich_<pkg>_rs TEMPLATE immich_<pkg>_src`), run Rust on it with `IMMICH_MEDIA_LOCATION=$H`, and restart Node on the source DB. Same tokens work on both (sessions are in the DB). Diff responses.
Shared mappers: `immich_services::asset::mapper` (asset response DTOs) is owned by the assets package; other packages call it rather than writing their own.

## Process hygiene
- Never `pkill -f "target/debug/immich"` or similar broad patterns: other agents run servers too. Kill only the PID you started (`$!`), or `lsof -ti tcp:<your port> | xargs kill`.
- Never run `cargo fmt` on a whole crate; format only your files (`rustfmt --edition 2024 <files>`).
- Raw Postgres dates: where Node passes a Postgres-rendered timestamp string through unchanged (values inside `json_agg`/`to_json` objects), keep the raw string (see `immich_services::asset::mapper::DateValue`). Diff against Node to decide per field.

## Jobs (M3+)
- Enqueue: `immich_services::jobs::queue(ctx, JobItem::X(payload)).await?` (payload structs in `jobs/payload.rs`).
- Handlers: implement `async fn handle_x(ctx: Ctx, item: JobItem) -> JobResult` in your service module and add ONE line per job name to `crates/immich-services/src/jobs/handlers.rs::register_all` (re-read before editing; several packages append there). Chaining belongs in `jobs/on_done.rs` (already ported from `JobService.onDone`); don't duplicate it in handlers.
- Postgres on 5440 has a 400-connection limit shared by every agent: run servers with `IMMICH_RS_API_DB_POOL=4 IMMICH_RS_JOBS_DB_POOL=4`, run DB tests with `--test-threads=2`, and drop your scratch DBs.

- Scratch files (tokens, captures, scripts) go in `<session scratchpad>/<pkg>/`, never the scratchpad root, which other agents share.
- Disk is shared and has filled up before: never copy the workspace or use a private `CARGO_TARGET_DIR`; build only in `server-rs/target`. Delete media, model copies and images you created when done. Check `df -h /` before large downloads or image pulls.
