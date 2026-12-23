use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub mod users;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonRow {
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    pub name: String,
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: String,
    #[sqlx(rename = "isHidden")]
    pub is_hidden: bool,
    #[sqlx(rename = "birthDate")]
    pub birth_date: Option<NaiveDate>,
    #[sqlx(rename = "faceAssetId")]
    pub face_asset_id: Option<Uuid>,
    #[sqlx(rename = "isFavorite")]
    pub is_favorite: bool,
    pub color: Option<String>,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OtherPersonJson {
    pub shared_by_id: Uuid,
    pub role: String,
    pub name: Option<String>,
    pub birth_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersonUserJson {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub avatar_color: Option<String>,
    pub profile_image_path: String,
    pub profile_changed_at: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, sqlx::FromRow)]
pub struct PersonSharing {
    #[sqlx(rename = "otherPeople")]
    pub other_people: Json<Vec<OtherPersonJson>>,
    #[sqlx(rename = "sharedBy")]
    pub shared_by: Json<Vec<PersonUserJson>>,
    #[sqlx(rename = "sharedWith")]
    pub shared_with: Json<Vec<PersonUserJson>>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonWithSharingRow {
    #[sqlx(flatten)]
    pub person: PersonRow,
    #[sqlx(flatten)]
    pub sharing: PersonSharing,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersonObject {
    pub created_at: String,
    pub updated_at: String,
    pub owner_id: Uuid,
    pub name: String,
    pub thumbnail_path: String,
    pub is_hidden: bool,
    pub birth_date: Option<String>,
    pub face_asset_id: Option<Uuid>,
    pub is_favorite: bool,
    pub color: Option<String>,
    pub update_id: Uuid,
    pub person_group_id: Uuid,
    pub face_count: Option<i64>,
    pub other_people: Vec<OtherPersonJson>,
    pub shared_by: Vec<PersonUserJson>,
    pub shared_with: Vec<PersonUserJson>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonGroupRow {
    pub id: Uuid,
    #[sqlx(rename = "clusterGroupId")]
    pub cluster_group_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct DeletedPersonRow {
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PersonCreate {
    pub owner_id: Uuid,
    pub person_group_id: Uuid,
    pub name: Option<String>,
    pub birth_date: Option<Option<String>>,
    pub is_hidden: Option<bool>,
    pub is_favorite: Option<bool>,
    pub color: Option<Option<String>>,
    pub face_asset_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PersonUpdate {
    pub owner_id: Uuid,
    pub person_group_id: Uuid,
    pub face_asset_id: Option<Uuid>,
    pub name: Option<String>,
    pub birth_date: Option<Option<String>>,
    pub is_hidden: Option<bool>,
    pub is_favorite: Option<bool>,
    pub color: Option<Option<String>>,
    pub thumbnail_path: Option<String>,
}

impl PersonUpdate {
    pub fn new(owner_id: Uuid, person_group_id: Uuid) -> Self {
        Self {
            owner_id,
            person_group_id,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PersonSearchOptions {
    pub user_id: Uuid,
    pub partner_ids: Vec<Uuid>,
    pub with_hidden: bool,
    pub closest_face_asset_id: Option<Uuid>,
    pub closest_person_id: Option<Uuid>,
    pub shared_by_id: Option<Uuid>,
    pub shared_with_id: Option<Uuid>,
    pub is_favorite: Option<bool>,
    pub is_hidden: Option<bool>,
    pub name: Option<String>,
    pub take: i64,
    pub skip: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PeoplePageRow {
    pub total: i64,
    pub hidden: i64,
    pub people: Json<Vec<PersonObject>>,
}

pub fn with_sharing(user: &str) -> String {
    format!(
        r#"(
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "person_user"."sharedById",
          "person_user"."role",
          "other"."name",
          "other"."birthDate"
        from
          "person" as "other"
          inner join "person_user" on "person_user"."personGroupId" = "other"."personGroupId"
          and "person_user"."sharedById" = "other"."ownerId"
          and "person_user"."sharedWithId" = {user}
        where
          "other"."personGroupId" = "person"."personGroupId"
      ) as agg
  ) as "otherPeople",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "id",
          "name",
          "email",
          "avatarColor",
          "profileImagePath",
          "profileChangedAt",
          "person_user"."role"
        from
          "person_user"
          inner join "user" on "user"."id" = "person_user"."sharedById"
          and "user"."deletedAt" is null
        where
          "person_user"."personGroupId" = "person"."personGroupId"
          and "person_user"."sharedWithId" = {user}
        order by
          "user"."name"
      ) as agg
  ) as "sharedBy",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "id",
          "name",
          "email",
          "avatarColor",
          "profileImagePath",
          "profileChangedAt",
          "person_user"."role"
        from
          "person_user"
          inner join "user" on "user"."id" = "person_user"."sharedWithId"
          and "user"."deletedAt" is null
        where
          "person_user"."personGroupId" = "person"."personGroupId"
          and "person_user"."sharedById" = {user}
        order by
          "user"."name"
      ) as agg
  ) as "sharedWith""#
    )
}

pub async fn get_by_group_id(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> Result<Option<PersonWithSharingRow>, sqlx::Error> {
    let sql = format!(
        "select\n  \"person\".*,\n  {}\nfrom\n  \"person\"\nwhere\n  \"person\".\"personGroupId\" = $2\n  and \"person\".\"ownerId\" = $1",
        with_sharing("$1")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(person_group_id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_merge_person(
    executor: impl PgExecutor<'_>,
    person_group_ids: &[Uuid],
) -> Result<Vec<PersonRow>, sqlx::Error> {
    if person_group_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        r#"select
  "person".*
from
  "person"
where
  "person"."personGroupId" = any($1::uuid[])"#,
    )
    .bind(person_group_ids)
    .fetch_all(executor)
    .await
}

fn push_visible_faces(builder: &mut QueryBuilder<Postgres>, column: &str) {
    builder.push(format!(
        r#"select
          "asset_face"."{column}"
        from
          "asset_face"
        where
          "asset_face"."deletedAt" is null
          and "asset_face"."isVisible" is true
          and "asset_face"."assetVisibility" = 'timeline'
          and "asset_face"."assetDeletedAt" is null
          and "asset_face"."personGroupId" "#
    ));
}

fn push_in_shared_album(builder: &mut QueryBuilder<Postgres>, user_id: Uuid) {
    builder.push(
        r#" and exists (
            select
              1 as "exists"
            from
              "album_asset"
              inner join "album" on "album"."id" = "album_asset"."albumId"
              and "album"."deletedAt" is null
              inner join "album_user" on "album_user"."albumId" = "album"."id"
              and "album_user"."userId" = "#,
    );
    builder.push_bind(user_id);
    builder.push(
        r#"
            where
              "album_asset"."assetId" = "asset_face"."assetId"
          )"#,
    );
}

pub async fn get_all_for_user(
    executor: impl PgExecutor<'_>,
    options: &PersonSearchOptions,
) -> Result<PeoplePageRow, sqlx::Error> {
    let user_id = options.user_id;
    let mut owner_ids = vec![user_id];
    owner_ids.extend(options.partner_ids.iter().copied());

    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"with
  "faces" as (
    select
      "visible"."personGroupId",
      count(*) as "faceCount"
    from
      (
        "#,
    );
    for (index, owned) in [true, false].into_iter().enumerate() {
        if index > 0 {
            builder.push("\n        union all\n        ");
        }
        push_visible_faces(&mut builder, "personGroupId");
        builder.push(
            r#"in (
            select
              "person"."personGroupId"
            from
              "person"
            where
              "person"."ownerId" = "#,
        );
        builder.push_bind(user_id);
        builder.push("\n          )\n          and ");
        if !owned {
            builder.push("not ");
        }
        builder.push(r#""asset_face"."ownerId" = any ("#);
        builder.push_bind(owner_ids.clone());
        builder.push("::uuid[])");
        if !owned {
            push_in_shared_album(&mut builder, user_id);
        }
    }
    builder.push(
        r#"
      ) as "visible"
    group by
      "visible"."personGroupId"
  ),
  "people" as (
    select
      "person".*,
      "faces"."faceCount"
    from
      "person"
      inner join "faces" on "faces"."personGroupId" = "person"."personGroupId"
    where
      "person"."ownerId" = "#,
    );
    builder.push_bind(user_id);
    builder.push(
        r#"
      and (
        "person"."name" != ''
        or "faces"."faceCount" >= coalesce(
          (
            select
              cast(value -> 'people' ->> 'minimumFaces' as integer) as "value"
            from
              "user_metadata"
            where
              "userId" = "#,
    );
    builder.push_bind(user_id);
    builder.push(
        r#"
              and "key" = 'preferences'
          ),
          3
        )
      )"#,
    );
    if options.shared_by_id.is_some() || options.shared_with_id.is_some() {
        builder.push(
            r#"
      and exists (
        select
        from
          "person_user"
        where
          "person_user"."personGroupId" = "person"."personGroupId"
          and (
            "person_user"."sharedById" = "#,
        );
        builder.push_bind(user_id);
        builder.push(r#" or "person_user"."sharedWithId" = "#);
        builder.push_bind(user_id);
        builder.push(")");
        if let Some(shared_by_id) = options.shared_by_id {
            builder.push(r#" and "person_user"."sharedById" = "#);
            builder.push_bind(shared_by_id);
        }
        if let Some(shared_with_id) = options.shared_with_id {
            builder.push(r#" and "person_user"."sharedWithId" = "#);
            builder.push_bind(shared_with_id);
        }
        builder.push("\n      )");
    }
    if let Some(is_favorite) = options.is_favorite {
        builder.push(r#" and "person"."isFavorite" = "#);
        builder.push_bind(is_favorite);
    }
    if let Some(is_hidden) = options.is_hidden {
        builder.push(r#" and "person"."isHidden" = "#);
        builder.push_bind(is_hidden);
    }
    if let Some(name) = &options.name {
        builder.push(r#" and f_unaccent("person"."name") %> (select f_unaccent("#);
        builder.push_bind(name.clone());
        builder.push(
            r#") where set_config('pg_trgm.word_similarity_threshold', '0.5', true) is not null)"#,
        );
    }
    builder.push(
        r#"
  ),
  "page" as (
    select
      "people".*
    from
      "people""#,
    );
    if !options.with_hidden && options.is_hidden.is_none() {
        builder.push(
            r#"
    where
      "people"."isHidden" = false"#,
        );
    }
    builder.push(
        r#"
    order by
      "people"."isHidden" asc,
      "people"."isFavorite" desc,"#,
    );
    if let Some(closest_person_id) = options.closest_person_id {
        builder.push(
            r#"
      (
        select "face_search"."embedding" from "face_search" where "face_search"."faceId" = "people"."faceAssetId"
      ) <=> (
        select "face_search"."embedding" from "face_search"
          inner join "person" as "closest" on "closest"."faceAssetId" = "face_search"."faceId"
        where "closest"."ownerId" = "#,
        );
        builder.push_bind(user_id);
        builder.push(r#" and "closest"."personGroupId" = "#);
        builder.push_bind(closest_person_id);
        builder.push("\n      ),");
    } else if let Some(closest_face_asset_id) = options.closest_face_asset_id {
        builder.push(
            r#"
      (
        select "face_search"."embedding" from "face_search" where "face_search"."faceId" = "people"."faceAssetId"
      ) <=> (
        select "face_search"."embedding" from "face_search" where "face_search"."faceId" = "#,
        );
        builder.push_bind(closest_face_asset_id);
        builder.push("\n      ),");
    }
    builder.push(
        r#"
      "people"."name" = '',
      "people"."faceCount" desc,
      "people"."name",
      "people"."createdAt",
      "people"."personGroupId"
    limit
      "#,
    );
    builder.push_bind(options.take + 1);
    builder.push("\n    offset\n      ");
    builder.push_bind(options.skip);
    builder.push(
        r#"
  )
select
  "counts"."total",
  "counts"."hidden",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "person".*,
          "#,
    );
    builder.push(with_sharing("$1"));
    builder.push(
        r#"
        from
          "page" as "person"
      ) as agg
  ) as "people"
from
  (
    select
      count(*) as "total",
      count(*) filter (
        where
          "people"."isHidden" = true
      ) as "hidden"
    from
      "people"
  ) as "counts""#,
    );
    builder
        .build_query_as::<PeoplePageRow>()
        .fetch_one(executor)
        .await
}

pub async fn get_statistics(
    executor: impl PgExecutor<'_>,
    person_group_id: Uuid,
    owner_id: Uuid,
    partner_ids: &[Uuid],
) -> Result<i64, sqlx::Error> {
    let mut owner_ids = vec![owner_id];
    owner_ids.extend(partner_ids.iter().copied());
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"select
  count(distinct "visible"."assetId") as "assets"
from
  (
    "#,
    );
    for (index, owned) in [true, false].into_iter().enumerate() {
        if index > 0 {
            builder.push("\n    union all\n    ");
        }
        push_visible_faces(&mut builder, "assetId");
        builder.push("= ");
        builder.push_bind(person_group_id);
        builder.push(" and ");
        if !owned {
            builder.push("not ");
        }
        builder.push(r#""asset_face"."ownerId" = any ("#);
        builder.push_bind(owner_ids.clone());
        builder.push("::uuid[])");
        if !owned {
            push_in_shared_album(&mut builder, owner_id);
        }
    }
    builder.push("\n  ) as \"visible\"");
    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
}

pub async fn create_group(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
) -> Result<PersonGroupRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into
  "person_group" ("clusterGroupId")
select
  "user"."clusterGroupId"
from
  "user"
where
  "user"."id" = $1
returning
  *"#,
    )
    .bind(owner_id)
    .fetch_one(executor)
    .await
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    person: &PersonCreate,
) -> Result<PersonWithSharingRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"insert into "person" ("ownerId", "personGroupId""#);
    let mut values: Vec<&str> = Vec::new();
    if person.name.is_some() {
        values.push("name");
    }
    if person.birth_date.is_some() {
        values.push("birthDate");
    }
    if person.is_hidden.is_some() {
        values.push("isHidden");
    }
    if person.is_favorite.is_some() {
        values.push("isFavorite");
    }
    if person.color.is_some() {
        values.push("color");
    }
    if person.face_asset_id.is_some() {
        values.push("faceAssetId");
    }
    for column in &values {
        builder.push(format!(", \"{column}\""));
    }
    builder.push(") values (");
    builder.push_bind(person.owner_id);
    builder.push(", ");
    builder.push_bind(person.person_group_id);
    if let Some(name) = &person.name {
        builder.push(", ").push_bind(name.clone());
    }
    if let Some(birth_date) = &person.birth_date {
        builder
            .push(", ")
            .push_bind(birth_date.clone())
            .push("::date");
    }
    if let Some(is_hidden) = person.is_hidden {
        builder.push(", ").push_bind(is_hidden);
    }
    if let Some(is_favorite) = person.is_favorite {
        builder.push(", ").push_bind(is_favorite);
    }
    if let Some(color) = &person.color {
        builder.push(", ").push_bind(color.clone());
    }
    if let Some(face_asset_id) = person.face_asset_id {
        builder.push(", ").push_bind(face_asset_id);
    }
    builder.push(") returning *, ");
    builder.push(with_sharing("$1"));
    builder
        .build_query_as::<PersonWithSharingRow>()
        .fetch_one(executor)
        .await
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    person: &PersonUpdate,
) -> Result<PersonWithSharingRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"update "person" set "ownerId" = "#);
    builder.push_bind(person.owner_id);
    builder.push(r#", "personGroupId" = "#);
    builder.push_bind(person.person_group_id);
    if let Some(face_asset_id) = person.face_asset_id {
        builder
            .push(r#", "faceAssetId" = "#)
            .push_bind(face_asset_id);
    }
    if let Some(name) = &person.name {
        builder.push(r#", "name" = "#).push_bind(name.clone());
    }
    if let Some(birth_date) = &person.birth_date {
        builder
            .push(r#", "birthDate" = "#)
            .push_bind(birth_date.clone())
            .push("::date");
    }
    if let Some(is_hidden) = person.is_hidden {
        builder.push(r#", "isHidden" = "#).push_bind(is_hidden);
    }
    if let Some(is_favorite) = person.is_favorite {
        builder.push(r#", "isFavorite" = "#).push_bind(is_favorite);
    }
    if let Some(color) = &person.color {
        builder.push(r#", "color" = "#).push_bind(color.clone());
    }
    if let Some(thumbnail_path) = &person.thumbnail_path {
        builder
            .push(r#", "thumbnailPath" = "#)
            .push_bind(thumbnail_path.clone());
    }
    builder
        .push(r#" where "person"."ownerId" = $1 and "person"."personGroupId" = $2 returning *, "#);
    builder.push(with_sharing("$1"));
    builder
        .build_query_as::<PersonWithSharingRow>()
        .fetch_one(executor)
        .await
}

pub async fn update_for_writable_owners(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    person_group_id: Uuid,
    name: Option<&str>,
    birth_date: Option<Option<&str>>,
) -> Result<(), sqlx::Error> {
    if name.is_none() && birth_date.is_none() {
        return Ok(());
    }
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "person" set "#);
    let mut separated = builder.separated(", ");
    if let Some(name) = name {
        separated.push(r#""name" = "#);
        separated.push_bind_unseparated(name.to_owned());
    }
    if let Some(birth_date) = birth_date {
        separated.push(r#""birthDate" = "#);
        separated.push_bind_unseparated(birth_date.map(str::to_owned));
        separated.push_unseparated("::date");
    }
    builder.push(r#" where "person"."personGroupId" = "#);
    builder.push_bind(person_group_id);
    builder.push(
        r#" and "person"."ownerId" in (
    select
      "person_user"."sharedById"
    from
      "person_user"
    where
      "person_user"."personGroupId" = "#,
    );
    builder.push_bind(person_group_id);
    builder.push(r#" and "person_user"."sharedWithId" = "#);
    builder.push_bind(user_id);
    builder.push(
        r#" and "person_user"."role" in ('write', 'admin')
  )"#,
    );
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn update_group_id(
    pool: &PgPool,
    owner_id: Uuid,
    old_person_group_id: Uuid,
    new_person_group_id: Uuid,
) -> Result<PersonRow, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"update "asset_face"
set
  "personGroupId" = $1
from
  "asset"
where
  "asset_face"."assetId" = "asset"."id"
  and "asset_face"."personGroupId" = $2
  and "asset"."ownerId" = $3"#,
    )
    .bind(new_person_group_id)
    .bind(old_person_group_id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(r#"insert into "person_audit" ("personGroupId", "ownerId") values ($1, $2)"#)
        .bind(old_person_group_id)
        .bind(owner_id)
        .execute(&mut *tx)
        .await?;
    let person = sqlx::query_as(
        r#"update "person"
set
  "personGroupId" = $1
where
  "person"."personGroupId" = $2
  and "person"."ownerId" = $3
returning
  *"#,
    )
    .bind(new_person_group_id)
    .bind(old_person_group_id)
    .bind(owner_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(person)
}

pub async fn delete(
    executor: impl PgExecutor<'_>,
    person_group_ids: &[Uuid],
    owner_id: Option<Uuid>,
) -> Result<Vec<DeletedPersonRow>, sqlx::Error> {
    if person_group_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        r#"delete from "person"
where
  ($2::uuid is null or "ownerId" = $2)
  and "person"."personGroupId" = any($1::uuid[])
returning
  "personGroupId",
  "ownerId",
  "thumbnailPath""#,
    )
    .bind(person_group_ids)
    .bind(owner_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_groups(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "person_group" where "person_group"."id" = any($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_empty_groups(executor: impl PgExecutor<'_>) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"delete from "person_group"
where
  not exists (
    select
      "person"."personGroupId"
    from
      "person"
    where
      "person"."personGroupId" = "person_group"."id"
  )"#,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn delete_orphaned_cluster_groups(
    executor: impl PgExecutor<'_>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"delete from "cluster_group"
where
  not exists (
    select
      "user"."id"
    from
      "user"
    where
      "user"."clusterGroupId" = "cluster_group"."id"
  )"#,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn get_all_without_faces(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<PersonRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "person".*
from
  "person"
  left join "asset_face" on "asset_face"."personGroupId" = "person"."personGroupId"
where
  "asset_face"."deletedAt" is null
  and (
    "asset_face"."isVisible" is null
    or "asset_face"."isVisible" = true
  )
group by
  "person"."ownerId",
  "person"."personGroupId"
having
  count("asset_face"."assetId") = 0"#,
    )
    .fetch_all(executor)
    .await
}

pub async fn reassign_cluster(
    pool: &PgPool,
    user_id: Uuid,
    new_cluster_id: Uuid,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"update "person_group"
set
  "clusterGroupId" = $1
where
  "person_group"."id" in (
    select
      "person"."personGroupId"
    from
      "person"
    where
      "person"."ownerId" = $2
  )
  and not exists (
    select
      "person"."personGroupId"
    from
      "person"
    where
      "person"."personGroupId" = "person_group"."id"
      and "person"."ownerId" != $2
  )"#,
    )
    .bind(new_cluster_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    let mapping: Vec<(Uuid, Uuid)> = sqlx::query_as(
        r#"with
  "shared" as (
    select distinct
      "person"."personGroupId" as "oldId"
    from
      "person"
    where
      "person"."ownerId" = $1
      and exists (
        select
          "other"."personGroupId"
        from
          "person" as "other"
        where
          "other"."personGroupId" = "person"."personGroupId"
          and "other"."ownerId" != $1
      )
  ),
  "mapping" as materialized (
    select
      "shared"."oldId",
      uuid_generate_v4 () as "newId"
    from
      "shared"
  ),
  "created" as (
    insert into
      "person_group" ("id", "clusterGroupId")
    select
      "mapping"."newId",
      $2 as "clusterGroupId"
    from
      "mapping"
  )
select
  "mapping"."oldId",
  "mapping"."newId"
from
  "mapping""#,
    )
    .bind(user_id)
    .bind(new_cluster_id)
    .fetch_all(&mut *tx)
    .await?;

    if mapping.is_empty() {
        tx.commit().await?;
        return Ok(());
    }

    let (old_ids, new_ids): (Vec<Uuid>, Vec<Uuid>) = mapping.into_iter().unzip();
    sqlx::query(
        r#"insert into
  "person_audit" ("personGroupId", "ownerId")
select
  "mapping"."oldId",
  $3 as "ownerId"
from
  (select unnest($1::uuid[]) as "oldId", unnest($2::uuid[]) as "newId") as "mapping""#,
    )
    .bind(&old_ids)
    .bind(&new_ids)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"update "person"
set
  "personGroupId" = "mapping"."newId"
from
  (select unnest($1::uuid[]) as "oldId", unnest($2::uuid[]) as "newId") as "mapping"
where
  "person"."personGroupId" = "mapping"."oldId"
  and "person"."ownerId" = $3"#,
    )
    .bind(&old_ids)
    .bind(&new_ids)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"update "asset_face"
set
  "personGroupId" = "mapping"."newId"
from
  (select unnest($1::uuid[]) as "oldId", unnest($2::uuid[]) as "newId") as "mapping"
where
  "asset_face"."personGroupId" = "mapping"."oldId"
  and exists (
    select
      "asset"."id"
    from
      "asset"
    where
      "asset"."id" = "asset_face"."assetId"
      and "asset"."ownerId" = $3
  )"#,
    )
    .bind(&old_ids)
    .bind(&new_ids)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
