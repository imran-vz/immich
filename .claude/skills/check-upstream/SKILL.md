---
name: check-upstream
description: Check whether a new Immich mobile app release still works with the Rust server in server-rs, and list upstream server changes that still need porting. Use when the user runs /check-upstream, says the Immich app updated, or asks what is new upstream or whether it is safe to update the app.
---

# Check upstream

The server in `server-rs/` is a Rust port of Immich. The mobile app comes from the official releases, so a new app version can expect API the port does not have yet. `server-rs/upstream/ledger.json` records how far upstream `main` has been ported.

The argument is the app version, for example `/check-upstream 4.1.0`. Without one, the newest stable release is checked. The app shows its version when the profile picture at the top right is tapped.

## 1. Check

```
node server-rs/upstream/upstream.mjs check [version]
```

Run it from the repository root on the `server-rs` branch. It only fetches into `refs/upstream/*`; it does not touch the working tree.

Then look closer before drawing a conclusion:

- **App section.** For each `!` line, read how the app uses it at that release (`git grep -n <name> refs/upstream/tags/v<version> -- mobile`). The app hides some features behind the server version or `featureLevel`, so a difference may never be reached. New `SyncRequestType` values matter most: an unknown one makes the whole sync request fail.
- **To port section.** Read each commit (`git show <sha>`). `{in release}` means the app release was built and tested against a server that has it. The comparison cannot see behaviour changes that leave the API alone, so judge those here.
- **Image build** commits usually change a base image or bundled tool. `server-rs/Dockerfile` pins the same base images.

## 2. Report

Keep it short and in plain language:

1. Is this app version safe to use with the server today: yes, yes with limits (say which screens), or no.
2. What is waiting to be ported, grouped by what the user would notice, with security and data-loss fixes first.
3. A recommendation: port now, or leave it.

Stop there and ask before changing anything. If the app was already updated and something is broken, say what still works. Photos that fail to upload stay on the phone, so warn against deleting them or using "Free up space".

## 3. Port, when the user agrees

1. Branch from `server-rs`. Leave the user's uncommitted files alone; use a worktree if they get in the way.
2. `git merge <upstream main commit>`. Merge from `main`, not a release tag: release branches hold re-numbered copies of `main` commits. This brings in the web app, specification, migrations and end-to-end tests. Expect conflicts only under `native/`, where the Node bindings sit behind the `napi` feature.
3. Read `server-rs/CONVENTIONS.md`. Regenerate with `cargo xtask codegen` and `cargo xtask codegen-api`; compile errors point at API that changed.
4. Port each listed commit, including its tests. Database migrations go in `crates/immich-db/src/upgrade/` and must match upstream's order.
5. Record every commit:
   ```
   node server-rs/upstream/upstream.mjs resolve <sha> ported "<where>"
   node server-rs/upstream/upstream.mjs resolve <sha> not-needed "<why>"
   ```
6. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, then `server-rs/scripts/parity-report.sh`. Compare failures with the Node baseline before blaming the port.
7. `node server-rs/upstream/upstream.mjs advance <upstream main commit>`. It refuses while anything is unresolved or unmerged.
8. Run the check again and show the result. Commit or push only when asked.

The server tells the app the version in `open-api/immich-openapi-specs.json`. Never raise it by hand: the app turns features on based on it.

## 4. Deploy, when the user agrees

The live server is the `immich-server` container on the `mac-mini` SSH host, in `~/homeserver`, running `immich-server-rs:latest`.

1. Check that no upload or job is running.
2. If the merge added migrations, dump the `immich-rs-postgres` database first and keep the file. Once migrated, the previous image cannot use the database without restoring that dump.
3. Build under a separate tag, copy it over with `docker save | ssh`, and tag the running image `immich-server-rs:previous`.
4. A watchdog restarts unhealthy containers. Pause it with the `paused` file in `~/Library/Application Support/homeserver-watchdog/`, and always remove that file afterwards.
5. Retag to `latest`, run `docker compose up -d --no-deps --wait immich-server`, and go back to `previous` if it is not healthy.
6. Verify the timeline, thumbnails, search and one upload from the phone.

Do not run test containers on that host: it has triggered the watchdog before.
