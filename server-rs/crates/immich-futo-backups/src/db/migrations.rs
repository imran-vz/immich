pub struct Migration {
    pub name: &'static str,
    pub up: &'static [&'static str],
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        name: "1793295581871-InitialMigration",
        up: &[
            r#"CREATE TYPE "futo_backups_job_name_enum" AS ENUM ('repository-backup','repository-prune','repository-restore','repository-restore-from-point','repository-snapshot-forget','repository-sync-metrics');"#,
            r#"CREATE TYPE "futo_backups_job_status_enum" AS ENUM ('queued','running','complete','warn','failed','cancelled','incomplete');"#,
            r#"CREATE TYPE "futo_backups_configuration_key_enum" AS ENUM ('encryption-key','onboarded-key','telemetry','skipped-onboarding-extra-config','ignored-immich-database-dump-warning','restic-o-rest-connections','session-secret','state-path','throttle','support-mode','restore-awaiting-continue');"#,
            r#"CREATE TYPE "futo_backups_last_backup_status_enum" AS ENUM ('incomplete','complete','warn','failed','cancelled');"#,
            r#"CREATE TABLE "futo_backups_backends" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "configuration" jsonb NOT NULL,
  CONSTRAINT "futo_backups_backends_pkey" PRIMARY KEY ("id")
);"#,
            r#"CREATE TABLE "futo_backups_config" (
  "key" futo_backups_configuration_key_enum NOT NULL,
  "value" jsonb NOT NULL,
  CONSTRAINT "futo_backups_config_pkey" PRIMARY KEY ("key")
);"#,
            r#"CREATE TABLE "futo_backups_jobs" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "sequence" bigint NOT NULL GENERATED ALWAYS AS IDENTITY,
  "name" futo_backups_job_name_enum NOT NULL,
  "data" jsonb NOT NULL,
  "repositoryId" text NOT NULL,
  "status" futo_backups_job_status_enum NOT NULL,
  "outcome" jsonb,
  "logFilePath" text NOT NULL,
  "queuedAt" timestamp with time zone NOT NULL DEFAULT now(),
  "start" timestamp with time zone,
  "end" timestamp with time zone,
  CONSTRAINT "futo_backups_jobs_sequence_uq" UNIQUE ("sequence"),
  CONSTRAINT "futo_backups_jobs_pkey" PRIMARY KEY ("id")
);"#,
            r#"CREATE INDEX "futo_backups_jobs_repository_name_history_idx" ON "futo_backups_jobs" ("repositoryId", "name", "queuedAt", "sequence");"#,
            r#"CREATE INDEX "futo_backups_jobs_repository_history_idx" ON "futo_backups_jobs" ("repositoryId", "queuedAt", "sequence");"#,
            r#"CREATE INDEX "futo_backups_jobs_status_sequence_idx" ON "futo_backups_jobs" ("status", "sequence");"#,
            r#"CREATE TABLE "futo_backups_repositories" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "remoteId" text NOT NULL,
  "backendId" uuid NOT NULL,
  "retentionPolicy" jsonb,
  "siteCode" text,
  "storageClusterCode" text,
  CONSTRAINT "futo_backups_repositories_backendId_fkey" FOREIGN KEY ("backendId") REFERENCES "futo_backups_backends" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
  CONSTRAINT "futo_backups_repositories_pkey" PRIMARY KEY ("id")
);"#,
            r#"CREATE INDEX "futo_backups_repositories_backendId_idx" ON "futo_backups_repositories" ("backendId");"#,
            r#"CREATE TABLE "futo_backups_schedule" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "name" text NOT NULL,
  "paused" boolean NOT NULL DEFAULT false,
  "cron" text NOT NULL,
  "ordering" uuid[] NOT NULL DEFAULT '{}'::uuid[],
  "lastRun" timestamp with time zone,
  "lastFinished" timestamp with time zone,
  CONSTRAINT "futo_backups_schedule_pkey" PRIMARY KEY ("id")
);"#,
            r#"CREATE TABLE "futo_backups_integrations_immich_config" (
  "repositoryId" uuid NOT NULL,
  "scheduleId" uuid NOT NULL,
  "configuration" jsonb NOT NULL,
  CONSTRAINT "futo_backups_integrations_immich_config_repositoryId_fkey" FOREIGN KEY ("repositoryId") REFERENCES "futo_backups_repositories" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "futo_backups_integrations_immich_config_scheduleId_fkey" FOREIGN KEY ("scheduleId") REFERENCES "futo_backups_schedule" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
  CONSTRAINT "futo_backups_integrations_immich_config_pkey" PRIMARY KEY ("repositoryId")
);"#,
            r#"CREATE INDEX "futo_backups_integrations_immich_config_scheduleId_idx" ON "futo_backups_integrations_immich_config" ("scheduleId");"#,
            r#"CREATE TABLE "futo_backups_local_metrics" (
  "repositoryId" uuid NOT NULL,
  "sizeBytes" bigint NOT NULL DEFAULT 0,
  "lastBackup" timestamp with time zone,
  "lastBackupStatus" futo_backups_last_backup_status_enum,
  "lastBackupDuration" integer,
  CONSTRAINT "futo_backups_local_metrics_repositoryId_fkey" FOREIGN KEY ("repositoryId") REFERENCES "futo_backups_repositories" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "futo_backups_local_metrics_pkey" PRIMARY KEY ("repositoryId")
);"#,
            r#"CREATE TABLE "futo_backups_repository_path" (
  "repositoryId" uuid NOT NULL,
  "path" text NOT NULL,
  CONSTRAINT "futo_backups_repository_path_repositoryId_fkey" FOREIGN KEY ("repositoryId") REFERENCES "futo_backups_repositories" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "futo_backups_repository_path_pkey" PRIMARY KEY ("repositoryId", "path")
);"#,
            r#"CREATE INDEX "futo_backups_repository_path_repositoryId_idx" ON "futo_backups_repository_path" ("repositoryId");"#,
            r#"CREATE TABLE "futo_backups_repository_schedule" (
  "scheduleId" uuid NOT NULL,
  "repositoryId" uuid NOT NULL,
  CONSTRAINT "futo_backups_repository_schedule_scheduleId_fkey" FOREIGN KEY ("scheduleId") REFERENCES "futo_backups_schedule" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "futo_backups_repository_schedule_repositoryId_fkey" FOREIGN KEY ("repositoryId") REFERENCES "futo_backups_repositories" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "futo_backups_repository_schedule_pkey" PRIMARY KEY ("scheduleId", "repositoryId")
);"#,
            r#"CREATE INDEX "futo_backups_repository_schedule_scheduleId_idx" ON "futo_backups_repository_schedule" ("scheduleId");"#,
            r#"CREATE INDEX "futo_backups_repository_schedule_repositoryId_idx" ON "futo_backups_repository_schedule" ("repositoryId");"#,
        ],
    },
    Migration {
        name: "1794492929949-InstallationId",
        up: &[r#"ALTER TYPE "futo_backups_configuration_key_enum" ADD VALUE 'installation-id';"#],
    },
    Migration {
        name: "1794502867591-MarkDefaultSchedules",
        up: &[
            r#"UPDATE "futo_backups_schedule" SET "cron" = '@daily' WHERE "cron" = '0 3 * * *';"#,
            r#"UPDATE "futo_backups_schedule" SET "cron" = '@weekly' WHERE "cron" = '0 3 * * 0';"#,
            r#"UPDATE "futo_backups_schedule" SET "cron" = '@monthly' WHERE "cron" = '0 3 1 * *';"#,
        ],
    },
    Migration {
        name: "1794844179560-RepositoryName",
        up: &[r#"ALTER TABLE "futo_backups_repositories" ADD COLUMN "name" text;"#],
    },
    Migration {
        name: "1796153668193-ResticEndpoints",
        up: &[r#"CREATE TABLE "futo_backups_restic_endpoints" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "name" text NOT NULL,
  "secretHash" text NOT NULL,
  "remoteId" text NOT NULL,
  "appendOnly" boolean NOT NULL DEFAULT false,
  "createdAt" timestamp with time zone NOT NULL DEFAULT now(),
  CONSTRAINT "futo_backups_restic_endpoints_name_uq" UNIQUE ("name"),
  CONSTRAINT "futo_backups_restic_endpoints_pkey" PRIMARY KEY ("id")
);"#],
    },
    Migration {
        name: "1796157911273-ApiKeys",
        up: &[r#"CREATE TABLE "futo_backups_api_keys" (
  "id" uuid NOT NULL DEFAULT gen_random_uuid(),
  "name" text NOT NULL,
  "userId" text NOT NULL,
  "keyHash" text NOT NULL,
  "prefix" text NOT NULL,
  "createdAt" timestamp with time zone NOT NULL DEFAULT now(),
  "lastUsedAt" timestamp with time zone,
  CONSTRAINT "futo_backups_api_keys_keyHash_uq" UNIQUE ("keyHash"),
  CONSTRAINT "futo_backups_api_keys_pkey" PRIMARY KEY ("id")
);"#],
    },
    Migration {
        name: "1796228579000-ResticEndpointRepositoryUnique",
        up: &[
            r#"ALTER TABLE "futo_backups_restic_endpoints" ADD CONSTRAINT "futo_backups_restic_endpoints_remoteId_uq" UNIQUE ("remoteId");"#,
        ],
    },
    Migration {
        name: "1796244588000-RepositoryPassword",
        up: &[r#"ALTER TABLE "futo_backups_repositories" ADD COLUMN "password" text;"#],
    },
    Migration {
        name: "1796330988000-RepositoryRestoreOnly",
        up: &[
            r#"ALTER TABLE "futo_backups_repositories" ADD COLUMN "restoreOnly" boolean NOT NULL DEFAULT false;"#,
        ],
    },
    Migration {
        name: "1796331000000-RepositoryExcludes",
        up: &[
            r#"ALTER TABLE "futo_backups_repositories" ADD COLUMN "excludePaths" text[] NOT NULL DEFAULT '{}'::text[];"#,
            r#"ALTER TABLE "futo_backups_repositories" ADD COLUMN "excludePatterns" text[] NOT NULL DEFAULT '{}'::text[];"#,
        ],
    },
];
