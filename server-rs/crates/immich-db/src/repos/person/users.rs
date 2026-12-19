use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShareUserJson {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub avatar_color: Option<String>,
    pub profile_image_path: String,
    pub profile_changed_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonUserShareRow {
    #[sqlx(rename = "personId")]
    pub person_id: Uuid,
    #[sqlx(rename = "sharedById")]
    pub shared_by_id: Uuid,
    #[sqlx(rename = "sharedWithId")]
    pub shared_with_id: Uuid,
    pub role: String,
    #[sqlx(rename = "sharedBy")]
    pub shared_by: Json<ShareUserJson>,
    #[sqlx(rename = "sharedWith")]
    pub shared_with: Json<ShareUserJson>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::FromRow)]
pub struct PersonUserRow {
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    #[sqlx(rename = "sharedById")]
    pub shared_by_id: Uuid,
    #[sqlx(rename = "sharedWithId")]
    pub shared_with_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharingDirection {
    SharedBy,
    SharedWith,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeopleUsersSearch {
    pub person_id: Option<Uuid>,
    pub direction: Option<SharingDirection>,
    pub shared_by_id: Option<Uuid>,
    pub shared_with_id: Option<Uuid>,
    pub role: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonUserInsert {
    pub person_group_id: Uuid,
    pub shared_by_id: Uuid,
    pub shared_with_id: Uuid,
    pub role: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonUserKey {
    pub person_id: Uuid,
    pub shared_with_id: Uuid,
}

const SHARE_USER: &str = r#"select
          "user"."id",
          "user"."name",
          "user"."email",
          "user"."avatarColor",
          "user"."profileImagePath",
          "user"."profileChangedAt"
        from
          "user"
        where
          "user"."id" = "person_user"."#;

pub async fn search_people_users(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    search: &PeopleUsersSearch,
) -> Result<Vec<PersonUserShareRow>, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(format!(
        r#"select
  "person_user"."personGroupId" as "personId",
  "person_user"."sharedById",
  "person_user"."sharedWithId",
  "person_user"."role"::text as "role",
  (select to_json(obj) from ({SHARE_USER}"sharedById") as obj) as "sharedBy",
  (select to_json(obj) from ({SHARE_USER}"sharedWithId") as obj) as "sharedWith"
from
  "person_user"
where
  true"#
    ));
    if let Some(person_id) = search.person_id {
        builder.push(r#" and "person_user"."personGroupId" = "#);
        builder.push_bind(person_id);
    }
    if let Some(shared_with_id) = search.shared_with_id {
        builder.push(r#" and "person_user"."sharedWithId" = "#);
        builder.push_bind(shared_with_id);
    }
    if let Some(shared_by_id) = search.shared_by_id {
        builder.push(r#" and "person_user"."sharedById" = "#);
        builder.push_bind(shared_by_id);
    }
    if let Some(role) = &search.role {
        builder.push(r#" and "person_user"."role" = "#);
        builder.push_bind(role.clone());
        builder.push("::person_user_role_enum");
    }
    match search.direction {
        None => {
            builder.push(r#" and ("person_user"."sharedById" = "#);
            builder.push_bind(owner_id);
            builder.push(r#" or "person_user"."sharedWithId" = "#);
            builder.push_bind(owner_id);
            builder.push(")");
        }
        Some(SharingDirection::SharedBy) => {
            builder.push(r#" and "person_user"."sharedById" = "#);
            builder.push_bind(owner_id);
        }
        Some(SharingDirection::SharedWith) => {
            builder.push(r#" and "person_user"."sharedWithId" = "#);
            builder.push_bind(owner_id);
        }
    }
    builder
        .build_query_as::<PersonUserShareRow>()
        .fetch_all(executor)
        .await
}

pub async fn create_all(
    executor: impl PgExecutor<'_>,
    items: &[PersonUserInsert],
) -> Result<Vec<PersonUserRow>, sqlx::Error> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"insert into "person_user" ("personGroupId", "sharedById", "sharedWithId", "role") "#,
    );
    builder.push_values(items, |mut row, item| {
        row.push_bind(item.person_group_id)
            .push_bind(item.shared_by_id)
            .push_bind(item.shared_with_id)
            .push_bind(item.role.clone())
            .push_unseparated("::person_user_role_enum");
    });
    builder.push(
        r#" on conflict ("personGroupId", "sharedById", "sharedWithId") do update set "role" = "excluded"."role" returning *"#,
    );
    builder
        .build_query_as::<PersonUserRow>()
        .fetch_all(executor)
        .await
}

pub async fn create_all_for_owner(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    shared_with_ids: &[Uuid],
    role: &str,
) -> Result<Vec<PersonUserRow>, sqlx::Error> {
    if shared_with_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        r#"insert into
  "person_user" (
    "personGroupId",
    "sharedById",
    "sharedWithId",
    "role"
  )
select
  "person"."personGroupId" as "personGroupId",
  "person"."ownerId" as "sharedById",
  "shared"."sharedWithId" as "sharedWithId",
  $1::person_user_role_enum as "role"
from
  "person"
  cross join (
    select
      unnest($2::uuid[]) as "sharedWithId"
  ) as "shared"
where
  "person"."ownerId" = $3
on conflict ("personGroupId", "sharedById", "sharedWithId") do update
set
  "role" = "excluded"."role"
returning
  *"#,
    )
    .bind(role)
    .bind(shared_with_ids)
    .bind(owner_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_all(
    executor: impl PgExecutor<'_>,
    shared_by_id: Uuid,
    items: &[PersonUserKey],
) -> Result<(), sqlx::Error> {
    if items.is_empty() {
        return Ok(());
    }
    let (person_group_ids, shared_with_ids): (Vec<Uuid>, Vec<Uuid>) = items
        .iter()
        .map(|item| (item.person_id, item.shared_with_id))
        .unzip();
    sqlx::query(
        r#"delete from "person_user"
where
  exists (
    select
      *
    from
      (
        select
          unnest($1::uuid[]) as "personGroupId",
          unnest($2::uuid[]) as "sharedWithId"
      ) as "people"
    where
      "people"."personGroupId" = "person_user"."personGroupId"
      and "people"."sharedWithId" = "person_user"."sharedWithId"
  )
  and "person_user"."sharedById" = $3"#,
    )
    .bind(person_group_ids)
    .bind(shared_with_ids)
    .bind(shared_by_id)
    .execute(executor)
    .await?;
    Ok(())
}
