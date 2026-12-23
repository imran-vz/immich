# Notice: modified port of the FUTO Backups orchestrator

This crate is a **modified version** of FUTO's backups orchestrator. It is a
Rust port of the npm packages `@futo-org/backups-orchestrator-api` 1.47.0 and
`@futo-org/backups-api-client` 1.47.0, both © FUTO Holdings, Inc. and licensed
under the Source First License 1.1. The full license text is in
[`LICENSE`](./LICENSE) and applies to this crate.

What was changed relative to the original:

- The TypeScript/NestJS implementation was rewritten in Rust (axum, sqlx,
  socketioxide, tokio) so it can run inside the Rust port of the Immich server
  in `server-rs/`. Behaviour, HTTP routes, database tables, migrations and
  websocket events are kept compatible with the original package.
- The Immich glue that lives in the Immich server (`futo-backups.service.ts`,
  the module options in `app.module.ts`, the maintenance-mode integration) was
  ported alongside it.
- Billing, payment and subscription functionality is ported unchanged in
  behaviour; nothing related to payment to the Licensor has been removed.

The restic command builder is a port of `@futo-org/restic-wrapper` 1.9.0,
© 2025 Immich, MIT licensed; its license text is in
[`licenses/restic-wrapper-MIT.txt`](./licenses/restic-wrapper-MIT.txt).

This port is provided free of charge for non-commercial use, as required by
the Source First License 1.1. Anyone receiving a copy of this crate must also
receive the `LICENSE` file.
