#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortedMigration {
    pub name: &'static str,
    pub statements: &'static [&'static str],
}

pub const PORTED_MIGRATIONS: &[PortedMigration] = &[
    PortedMigration {
        name: "1795125596774-AddAssetVideoIsFragmented",
        statements: &[
            r#"ALTER TABLE "asset_video" ADD "isFragmented" boolean NOT NULL DEFAULT false;"#,
            r#"UPDATE "asset_video" SET "isFragmented" = true WHERE "formatLongName" = 'QuickTime / MOV' AND "frameCount" = 0;"#,
        ],
    },
    PortedMigration {
        name: "1795460399401-AddSessionSyncCheckpointIsPendingReset",
        statements: &[
            r#"CREATE OR REPLACE FUNCTION asset_ocr_set_is_pending_reset()
  RETURNS TRIGGER
  LANGUAGE PLPGSQL
  AS $$
    BEGIN
      UPDATE session_sync_checkpoint
      SET "isPendingReset" = true
      WHERE type = 'AssetOcrV1';
      RETURN NULL;
    END
  $$;"#,
            r#"CREATE OR REPLACE TRIGGER "asset_ocr_set_is_pending_reset"
  AFTER TRUNCATE ON "asset_ocr"
  FOR EACH STATEMENT
  EXECUTE FUNCTION asset_ocr_set_is_pending_reset();"#,
            r#"ALTER TABLE "session_sync_checkpoint" ADD "isPendingReset" boolean NOT NULL DEFAULT false;"#,
            r#"INSERT INTO "migration_overrides" ("name", "value") VALUES ('function_asset_ocr_set_is_pending_reset', '{"type":"function","name":"asset_ocr_set_is_pending_reset","sql":"CREATE OR REPLACE FUNCTION asset_ocr_set_is_pending_reset()\n  RETURNS TRIGGER\n  LANGUAGE PLPGSQL\n  AS $$\n    BEGIN\n      UPDATE session_sync_checkpoint\n      SET \"isPendingReset\" = true\n      WHERE type = ''AssetOcrV1'';\n      RETURN NULL;\n    END\n  $$;"}'::jsonb);"#,
            r#"INSERT INTO "migration_overrides" ("name", "value") VALUES ('trigger_asset_ocr_set_is_pending_reset', '{"type":"trigger","name":"asset_ocr_set_is_pending_reset","sql":"CREATE OR REPLACE TRIGGER \"asset_ocr_set_is_pending_reset\"\n  AFTER TRUNCATE ON \"asset_ocr\"\n  FOR EACH STATEMENT\n  EXECUTE FUNCTION asset_ocr_set_is_pending_reset();"}'::jsonb);"#,
        ],
    },
    PortedMigration {
        name: "1795463242422-AddAuthChallengeCodeChallenge",
        statements: &[r#"ALTER TABLE "auth_challenge" ADD "codeChallenge" character varying;"#],
    },
    PortedMigration {
        name: "1795654396198-AssetOriginalPathByteOrder",
        statements: &[
            r#"DROP INDEX "asset_originalPath_libraryId_idx";"#,
            r#"ALTER TABLE "asset" ALTER COLUMN "originalPath" TYPE character varying COLLATE "C";"#,
            r#"CREATE INDEX "asset_libraryId_originalPath_idx" ON "asset" ("libraryId", "originalPath") INCLUDE ("id", "isOffline", "isExternal", "status", "fileModifiedAt");"#,
        ],
    },
    PortedMigration {
        name: "1796032388298-ChangeKeyframeTimesAndVideoBitrateToBigint",
        statements: &[
            r#"ALTER TABLE "asset_video" ALTER COLUMN "bitrate" TYPE bigint;"#,
            r#"
    ALTER TABLE "asset_keyframe"
    ALTER COLUMN "pts" TYPE bigint[],
    ALTER COLUMN "accDuration" TYPE bigint[],
    ALTER COLUMN "ownDuration" TYPE bigint[],
    ALTER COLUMN "totalDuration" TYPE bigint;
  "#,
        ],
    },
    PortedMigration {
        name: "1796321788275-AddAlbumIsPinnedColumn",
        statements: &[
            r#"ALTER TABLE "album" ADD COLUMN "isPinned" boolean NOT NULL DEFAULT false;"#,
        ],
    },
    PortedMigration {
        name: "1796376249454-KeepClipModelForExistingInstances",
        statements: &[r#"
    INSERT INTO "system_metadata" ("key", "value")
    SELECT 'system-config', '{"machineLearning":{"clip":{"modelName":"ViT-B-32__openai"}}}'::jsonb
    WHERE EXISTS (SELECT FROM "user")
    ON CONFLICT ("key") DO UPDATE
    SET "value"['machineLearning']['clip']['modelName'] = '"ViT-B-32__openai"'
    WHERE "system_metadata"."value"['machineLearning']['clip']['modelName'] IS NULL
  "#],
    },
    PortedMigration {
        name: "1796382226277-InlineVectors",
        statements: &[
            r#"ALTER TABLE "smart_search" SET (toast_tuple_target = 8160)"#,
            r#"ALTER TABLE "face_search" SET (toast_tuple_target = 8160)"#,
        ],
    },
    PortedMigration {
        name: "1796389612254-RemoveBackupsBetaConfig",
        statements: &[r#"
    UPDATE "system_metadata"
    SET "value" = "value" #- '{backup,beta}'
    WHERE "key" = 'system-config'
  "#],
    },
    PortedMigration {
        name: "1796659651844-MarkSetupCompleteForExistingInstances",
        statements: &[r#"
    INSERT INTO "system_metadata" ("key", "value")
    SELECT 'setup', '{"isComplete":true}'::jsonb
    WHERE EXISTS (SELECT FROM "user")
    ON CONFLICT ("key") DO NOTHING
  "#],
    },
    PortedMigration {
        name: "1797011494026-AddAssetVideoTimeBaseNum",
        statements: &[
            r#"ALTER TABLE "asset_video" ADD "timeBaseNum" integer NOT NULL DEFAULT 1;"#,
            r#"ALTER TABLE "asset_video" ALTER COLUMN "timeBaseNum" DROP DEFAULT;"#,
        ],
    },
    PortedMigration {
        name: "1797014469784-CreateAssetUploadTable",
        statements: &[
            r#"CREATE TABLE "asset_upload" (
  "id" uuid NOT NULL,
  "ownerId" uuid NOT NULL,
  "sharedLinkId" uuid,
  "livePhotoVideoId" uuid,
  "size" bigint NOT NULL,
  "fileCreatedAt" timestamp with time zone NOT NULL,
  "fileModifiedAt" timestamp with time zone NOT NULL,
  "createdAt" timestamp with time zone NOT NULL DEFAULT now(),
  "visibility" asset_visibility_enum NOT NULL DEFAULT 'timeline',
  "isFavorite" boolean NOT NULL DEFAULT false,
  "checksum" bytea NOT NULL,
  "path" character varying NOT NULL,
  "originalFileName" character varying NOT NULL,
  "sidecarPath" character varying,
  "iCloudId" character varying,
  CONSTRAINT "asset_upload_ownerId_fkey" FOREIGN KEY ("ownerId") REFERENCES "user" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
  CONSTRAINT "asset_upload_sharedLinkId_fkey" FOREIGN KEY ("sharedLinkId") REFERENCES "shared_link" ("id") ON UPDATE CASCADE ON DELETE SET NULL,
  CONSTRAINT "asset_upload_pkey" PRIMARY KEY ("id")
);"#,
            r#"CREATE INDEX "asset_upload_sharedLinkId_idx" ON "asset_upload" ("sharedLinkId");"#,
            r#"CREATE UNIQUE INDEX "asset_upload_ownerId_checksum_idx" ON "asset_upload" ("ownerId", "checksum");"#,
        ],
    },
    PortedMigration {
        name: "1797515777101-RemoveAssetReplacePermission",
        statements: &[
            r#"UPDATE "api_key" SET "permissions" = array_remove("permissions", 'asset.replace')"#,
        ],
    },
    PortedMigration {
        name: "1797803890000-NullNonPositiveDimensions",
        statements: &[
            r#"UPDATE "asset" SET "width" = NULL WHERE "width" <= 0"#,
            r#"UPDATE "asset" SET "height" = NULL WHERE "height" <= 0"#,
            r#"UPDATE "asset_exif" SET "exifImageWidth" = NULL WHERE "exifImageWidth" <= 0"#,
            r#"UPDATE "asset_exif" SET "exifImageHeight" = NULL WHERE "exifImageHeight" <= 0"#,
        ],
    },
    PortedMigration {
        name: "1797954110099-UpdateOcrPendingResetTrigger",
        statements: &[
            r#"CREATE OR REPLACE FUNCTION asset_ocr_set_is_pending_reset()
  RETURNS TRIGGER
  LANGUAGE PLPGSQL
  AS $$
    BEGIN
      INSERT INTO session_sync_checkpoint ("sessionId", "type", "ack", "isPendingReset")
      SELECT "id", 'AssetOcrV1', 'AssetOcrV1|00000000-0000-0000-0000-000000000000', true
      FROM session
      FOR KEY SHARE SKIP LOCKED
      ON CONFLICT ("sessionId", "type") DO UPDATE SET "isPendingReset" = true;
      RETURN NULL;
    END
  $$;"#,
            r#"UPDATE "migration_overrides" SET "value" = '{"type":"function","name":"asset_ocr_set_is_pending_reset","sql":"CREATE OR REPLACE FUNCTION asset_ocr_set_is_pending_reset()\n  RETURNS TRIGGER\n  LANGUAGE PLPGSQL\n  AS $$\n    BEGIN\n      INSERT INTO session_sync_checkpoint (\"sessionId\", \"type\", \"ack\", \"isPendingReset\")\n      SELECT \"id\", ''AssetOcrV1'', ''AssetOcrV1|00000000-0000-0000-0000-000000000000'', true\n      FROM session\n      FOR KEY SHARE SKIP LOCKED\n      ON CONFLICT (\"sessionId\", \"type\") DO UPDATE SET \"isPendingReset\" = true;\n      RETURN NULL;\n    END\n  $$;"}'::jsonb WHERE "name" = 'function_asset_ocr_set_is_pending_reset';"#,
        ],
    },
];

pub fn find(name: &str) -> Option<&'static PortedMigration> {
    PORTED_MIGRATIONS
        .iter()
        .find(|migration| migration.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::expected_migrations;

    macro_rules! node_sources {
        ($($name:literal),* $(,)?) => {
            &[$(($name, include_str!(concat!("../../../../../server/src/schema/migrations/", $name, ".ts")))),*]
        };
    }

    const NODE_SOURCES: &[(&str, &str)] = node_sources![
        "1795125596774-AddAssetVideoIsFragmented",
        "1795460399401-AddSessionSyncCheckpointIsPendingReset",
        "1795463242422-AddAuthChallengeCodeChallenge",
        "1795654396198-AssetOriginalPathByteOrder",
        "1796032388298-ChangeKeyframeTimesAndVideoBitrateToBigint",
        "1796321788275-AddAlbumIsPinnedColumn",
        "1796376249454-KeepClipModelForExistingInstances",
        "1796382226277-InlineVectors",
        "1796389612254-RemoveBackupsBetaConfig",
        "1796659651844-MarkSetupCompleteForExistingInstances",
        "1797011494026-AddAssetVideoTimeBaseNum",
        "1797014469784-CreateAssetUploadTable",
        "1797515777101-RemoveAssetReplacePermission",
        "1797803890000-NullNonPositiveDimensions",
        "1797954110099-UpdateOcrPendingResetTrigger",
    ];

    fn cooked_templates(source: &str) -> Vec<String> {
        let start = source.find("export async function up").unwrap_or(0);
        let end = source[start..]
            .find("export async function down")
            .map_or(source.len(), |offset| start + offset);
        let body = &source[start..end];
        let mut templates = Vec::new();
        let mut rest = body;
        while let Some(open) = rest.find("sql`") {
            let mut chars = rest[open + 4..].char_indices();
            let mut cooked = String::new();
            let mut close = None;
            while let Some((index, ch)) = chars.next() {
                match ch {
                    '`' => {
                        close = Some(open + 4 + index + 1);
                        break;
                    }
                    '\\' => match chars.next().map(|(_, escaped)| escaped) {
                        Some('n') => cooked.push('\n'),
                        Some(escaped @ ('\\' | '`' | '$' | '"' | '\'')) => cooked.push(escaped),
                        other => panic!("unsupported escape {other:?}"),
                    },
                    '$' if rest[open + 4 + index..].starts_with("${") => {
                        panic!("interpolated template in {body}")
                    }
                    other => cooked.push(other),
                }
            }
            let Some(close) = close else {
                panic!("unterminated template")
            };
            templates.push(cooked);
            rest = &rest[close..];
        }
        templates
    }

    #[test]
    fn statements_match_node_sources() {
        assert_eq!(NODE_SOURCES.len(), PORTED_MIGRATIONS.len());
        for ((name, source), ported) in NODE_SOURCES.iter().zip(PORTED_MIGRATIONS) {
            assert_eq!(*name, ported.name);
            let expected = cooked_templates(source);
            assert!(!expected.is_empty(), "{name}");
            let actual: Vec<String> = ported
                .statements
                .iter()
                .map(|statement| (*statement).to_owned())
                .collect();
            assert_eq!(actual, expected, "{name}");
        }
    }

    #[test]
    fn ported_migrations_are_the_newest_in_order() {
        let order = expected_migrations();
        let tail = &order[order.len() - PORTED_MIGRATIONS.len()..];
        let names: Vec<&str> = PORTED_MIGRATIONS.iter().map(|m| m.name).collect();
        assert_eq!(names, tail);
        assert_eq!(
            order[order.len() - PORTED_MIGRATIONS.len() - 1],
            "1792568637987-AddAssetOwnerIdUpdateIdIndex"
        );
        assert!(find("1797515777101-RemoveAssetReplacePermission").is_some());
        assert!(find("1797803890000-NullNonPositiveDimensions").is_some());
        assert!(find("1797954110099-UpdateOcrPendingResetTrigger").is_some());
        assert!(find("1792568637987-AddAssetOwnerIdUpdateIdIndex").is_none());
    }
}
