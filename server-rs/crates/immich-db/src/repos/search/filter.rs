use chrono::{DateTime, Utc};
use sqlx::{Encode, Postgres, Type};
use uuid::Uuid;

use super::params::{Params, and, literal, or};
use super::tokenize_for_search;

#[derive(Debug, Clone, PartialEq)]
pub struct Comparison<T> {
    pub eq: Option<Option<T>>,
    pub ne: Option<Option<T>>,
    pub lt: Option<T>,
    pub lte: Option<T>,
    pub gt: Option<T>,
    pub gte: Option<T>,
    pub any_of: Option<Vec<T>>,
    pub none_of: Option<Vec<T>>,
}

impl<T> Default for Comparison<T> {
    fn default() -> Self {
        Self {
            eq: None,
            ne: None,
            lt: None,
            lte: None,
            gt: None,
            gte: None,
            any_of: None,
            none_of: None,
        }
    }
}

impl<T> Comparison<T> {
    pub fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Comparison<U> {
        Comparison {
            eq: self.eq.as_ref().map(|value| value.as_ref().map(&mut f)),
            ne: self.ne.as_ref().map(|value| value.as_ref().map(&mut f)),
            lt: self.lt.as_ref().map(&mut f),
            lte: self.lte.as_ref().map(&mut f),
            gt: self.gt.as_ref().map(&mut f),
            gte: self.gte.as_ref().map(&mut f),
            any_of: self
                .any_of
                .as_ref()
                .map(|values| values.iter().map(&mut f).collect()),
            none_of: self
                .none_of
                .as_ref()
                .map(|values| values.iter().map(&mut f).collect()),
        }
    }

    pub fn is_set(&self) -> bool {
        self.eq.is_some()
            || self.ne.is_some()
            || self.lt.is_some()
            || self.lte.is_some()
            || self.gt.is_some()
            || self.gte.is_some()
            || self.any_of.is_some()
            || self.none_of.is_some()
    }
}

impl<T: PartialEq> Comparison<T> {
    pub fn can_match(&self, value: &T) -> bool {
        let eq = match &self.eq {
            Some(Some(expected)) => expected == value,
            Some(None) => false,
            None => true,
        };
        let ne = match &self.ne {
            Some(Some(excluded)) => excluded != value,
            Some(None) => true,
            None => true,
        };
        eq && ne
            && self
                .any_of
                .as_ref()
                .is_none_or(|values| values.contains(value))
            && self
                .none_of
                .as_ref()
                .is_none_or(|values| !values.contains(value))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatternFilter {
    pub comparison: Comparison<String>,
    pub like: Option<String>,
    pub not_like: Option<String>,
    pub starts_with: Option<String>,
    pub ends_with: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdsFilter {
    pub any: Option<Vec<Uuid>>,
    pub all: Option<Vec<Uuid>>,
    pub none: Option<Vec<Uuid>>,
}

impl IdsFilter {
    pub fn is_album_confining(&self) -> bool {
        self.any.is_some() || self.all.is_some()
    }

    pub fn ids(&self) -> impl Iterator<Item = &Uuid> {
        [&self.any, &self.all, &self.none]
            .into_iter()
            .flatten()
            .flatten()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FilterBranch {
    pub id: Comparison<Uuid>,
    pub library_id: Comparison<Uuid>,
    pub asset_type: Comparison<&'static str>,
    pub visibility: Comparison<&'static str>,
    pub is_favorite: Option<bool>,
    pub is_motion: Option<bool>,
    pub is_offline: Option<bool>,
    pub is_encoded: Option<bool>,
    pub has_albums: Option<bool>,
    pub has_people: Option<bool>,
    pub has_tags: Option<bool>,
    pub city: Comparison<String>,
    pub state: Comparison<String>,
    pub country: Comparison<String>,
    pub make: Comparison<String>,
    pub model: Comparison<String>,
    pub lens_model: Comparison<String>,
    pub description: PatternFilter,
    pub original_file_name: PatternFilter,
    pub original_path: PatternFilter,
    pub ocr: Option<String>,
    pub rating: Comparison<f64>,
    pub file_size_in_bytes: Comparison<f64>,
    pub taken_at: Comparison<DateTime<Utc>>,
    pub created_at: Comparison<DateTime<Utc>>,
    pub updated_at: Comparison<DateTime<Utc>>,
    pub trashed_at: Comparison<DateTime<Utc>>,
    pub person_ids: IdsFilter,
    pub tag_ids: IdsFilter,
    pub album_ids: IdsFilter,
    pub checksum: Comparison<Vec<u8>>,
    pub encoded_video_path: Option<Comparison<String>>,
}

impl FilterBranch {
    pub fn is_album_confined(&self) -> bool {
        self.album_ids.is_album_confining()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchFilter {
    pub branch: FilterBranch,
    pub or: Vec<FilterBranch>,
}

impl SearchFilter {
    pub fn branches(&self) -> impl Iterator<Item = &FilterBranch> {
        std::iter::once(&self.branch).chain(self.or.iter())
    }

    pub fn is_fully_album_confined(&self) -> bool {
        self.branch.is_album_confined()
            || (!self.or.is_empty() && self.or.iter().all(FilterBranch::is_album_confined))
    }
}

trait Operand {
    fn render(&self, params: &mut Params) -> String;
}

fn bound<'q, T: Encode<'q, Postgres> + Type<Postgres> + Clone>(
    params: &mut Params,
    value: &T,
) -> String {
    params.bind(value.clone())
}

impl Operand for Uuid {
    fn render(&self, params: &mut Params) -> String {
        bound(params, self)
    }
}

impl Operand for String {
    fn render(&self, params: &mut Params) -> String {
        bound(params, self)
    }
}

struct UntypedNumber {
    value: f64,
    column_type: &'static str,
}

fn js_number_text(value: f64) -> String {
    if value.fract() != 0.0 {
        format!("{value}")
    } else if value.abs() < 1e21 {
        format!("{}", value as i128)
    } else {
        format!("{value:e}")
    }
}

impl Operand for UntypedNumber {
    fn render(&self, params: &mut Params) -> String {
        format!(
            "{}::{}",
            params.bind(js_number_text(self.value)),
            self.column_type
        )
    }
}

fn untyped(filter: &Comparison<f64>, column_type: &'static str) -> Comparison<UntypedNumber> {
    filter.map(|value| UntypedNumber {
        value: *value,
        column_type,
    })
}

impl Operand for DateTime<Utc> {
    fn render(&self, params: &mut Params) -> String {
        bound(params, self)
    }
}

impl Operand for Vec<u8> {
    fn render(&self, params: &mut Params) -> String {
        bound(params, self)
    }
}

impl Operand for &'static str {
    fn render(&self, _params: &mut Params) -> String {
        literal(self)
    }
}

fn list<T: Operand>(params: &mut Params, values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(|value| value.render(params)).collect();
    format!("({})", items.join(", "))
}

fn comparison<T: Operand>(
    params: &mut Params,
    column: &str,
    filter: &Comparison<T>,
    out: &mut Vec<String>,
) {
    match &filter.eq {
        Some(None) => out.push(format!("{column} is null")),
        Some(Some(value)) => out.push(format!("{column} = {}", value.render(params))),
        None => {}
    }
    match &filter.ne {
        Some(None) => out.push(format!("{column} is not null")),
        Some(Some(value)) => out.push(format!("{column} != {}", value.render(params))),
        None => {}
    }
    for (operator, value) in [
        ("<", &filter.lt),
        ("<=", &filter.lte),
        (">", &filter.gt),
        (">=", &filter.gte),
    ] {
        if let Some(value) = value {
            out.push(format!("{column} {operator} {}", value.render(params)));
        }
    }
    if let Some(values) = &filter.any_of {
        out.push(format!("{column} in {}", list(params, values)));
    }
    if let Some(values) = &filter.none_of {
        out.push(format!("{column} not in {}", list(params, values)));
    }
}

fn pattern(params: &mut Params, column: &str, filter: &PatternFilter, out: &mut Vec<String>) {
    comparison(params, column, &filter.comparison, out);
    if let Some(value) = &filter.like {
        let value = params.bind(value.clone());
        out.push(format!(
            "f_unaccent({column}) ilike ('%' || f_unaccent({value}) || '%')"
        ));
    }
    if let Some(value) = &filter.not_like {
        let value = params.bind(value.clone());
        out.push(format!(
            "f_unaccent({column}) not ilike ('%' || f_unaccent({value}) || '%')"
        ));
    }
    if let Some(value) = &filter.starts_with {
        let value = params.bind(value.clone());
        out.push(format!(
            "f_unaccent({column}) ilike (f_unaccent({value}) || '%')"
        ));
    }
    if let Some(value) = &filter.ends_with {
        let value = params.bind(value.clone());
        out.push(format!(
            "f_unaccent({column}) ilike ('%' || f_unaccent({value}))"
        ));
    }
}

const ALBUM_ASSETS: &str =
    r#"select from "album_asset" where "album_asset"."assetId" = "asset"."id""#;

const VISIBLE_FACES: &str = r#"select from "asset_face" where "asset_face"."assetId" = "asset"."id" and "asset_face"."deletedAt" is null and "asset_face"."isVisible" = true"#;

const TAG_ASSETS: &str = r#"select from "tag_asset" where "tag_asset"."assetId" = "asset"."id""#;

const ENCODED_VIDEO_FILES: &str = r#"select from "asset_file" where "asset_file"."assetId" = "asset"."id" and "asset_file"."type" = 'encoded_video'"#;

struct IdsQuery {
    matching: fn(&str) -> String,
    grouped: fn(&str, &str) -> String,
}

const ALBUM_IDS: IdsQuery = IdsQuery {
    matching: |ids| {
        format!(
            r#"exists (select from "album_asset" where "album_asset"."assetId" = "asset"."id" and "album_asset"."albumId" = any({ids}::uuid[]))"#
        )
    },
    grouped: |ids, count| {
        format!(
            r#"exists (select "album_asset"."assetId" from "album_asset" where "album_asset"."assetId" = "asset"."id" and "album_asset"."albumId" = any({ids}::uuid[]) group by "album_asset"."assetId" having count(distinct "album_asset"."albumId") = {count})"#
        )
    },
};

const PERSON_IDS: IdsQuery = IdsQuery {
    matching: |ids| {
        format!(
            r#"exists (select from "asset_face" where "asset_face"."assetId" = "asset"."id" and "asset_face"."deletedAt" is null and "asset_face"."isVisible" = true and "asset_face"."personGroupId" = any({ids}::uuid[]))"#
        )
    },
    grouped: |ids, count| {
        format!(
            r#"exists (select "asset_face"."assetId" from "asset_face" where "asset_face"."assetId" = "asset"."id" and "asset_face"."deletedAt" is null and "asset_face"."isVisible" = true and "asset_face"."personGroupId" = any({ids}::uuid[]) group by "asset_face"."assetId" having count(distinct "asset_face"."personGroupId") = {count})"#
        )
    },
};

const TAG_IDS: IdsQuery = IdsQuery {
    matching: |ids| {
        format!(
            r#"exists (select from "tag_asset" inner join "tag_closure" on "tag_asset"."tagId" = "tag_closure"."id_descendant" where "tag_asset"."assetId" = "asset"."id" and "tag_closure"."id_ancestor" = any({ids}::uuid[]))"#
        )
    },
    grouped: |ids, count| {
        format!(
            r#"exists (select "tag_asset"."assetId" from "tag_asset" inner join "tag_closure" on "tag_asset"."tagId" = "tag_closure"."id_descendant" where "tag_asset"."assetId" = "asset"."id" and "tag_closure"."id_ancestor" = any({ids}::uuid[]) group by "tag_asset"."assetId" having count(distinct "tag_closure"."id_ancestor") = {count})"#
        )
    },
};

fn unique(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = std::collections::HashSet::new();
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

fn ids_predicates(
    params: &mut Params,
    filter: &IdsFilter,
    query: &IdsQuery,
    out: &mut Vec<String>,
) {
    if let Some(any) = &filter.any {
        let ids = params.bind(any.clone());
        out.push((query.matching)(&ids));
    }
    if let Some(all) = &filter.all {
        let ids = unique(all);
        if ids.len() == 1 {
            let bound = params.bind(ids);
            out.push((query.matching)(&bound));
        } else {
            let count = i64::try_from(ids.len()).unwrap_or(i64::MAX);
            let bound = params.bind(ids);
            let count = params.bind(count);
            out.push((query.grouped)(&bound, &count));
        }
    }
    if let Some(none) = &filter.none {
        let ids = params.bind(none.clone());
        out.push(format!("not {}", (query.matching)(&ids)));
    }
}

fn exists(filter: Option<bool>, subquery: &str, out: &mut Vec<String>) {
    match filter {
        Some(true) => out.push(format!("exists ({subquery})")),
        Some(false) => out.push(format!("not exists ({subquery})")),
        None => {}
    }
}

fn branch_predicates(params: &mut Params, branch: &FilterBranch) -> Vec<String> {
    let mut out = Vec::new();
    comparison(params, r#""asset"."id""#, &branch.id, &mut out);
    comparison(
        params,
        r#""asset"."libraryId""#,
        &branch.library_id,
        &mut out,
    );
    comparison(params, r#""asset"."type""#, &branch.asset_type, &mut out);
    comparison(
        params,
        r#""asset"."visibility""#,
        &branch.visibility,
        &mut out,
    );
    if let Some(value) = branch.is_favorite {
        let value = params.bind(value);
        out.push(format!(r#""asset"."isFavorite" = {value}"#));
    }
    if let Some(value) = branch.is_offline {
        let value = params.bind(value);
        out.push(format!(r#""asset"."isOffline" = {value}"#));
    }
    match branch.is_motion {
        Some(true) => out.push(r#""asset"."livePhotoVideoId" is not null"#.to_owned()),
        Some(false) => out.push(r#""asset"."livePhotoVideoId" is null"#.to_owned()),
        None => {}
    }
    exists(branch.is_encoded, ENCODED_VIDEO_FILES, &mut out);
    exists(branch.has_albums, ALBUM_ASSETS, &mut out);
    exists(branch.has_people, VISIBLE_FACES, &mut out);
    exists(branch.has_tags, TAG_ASSETS, &mut out);
    pattern(
        params,
        r#""asset"."originalFileName""#,
        &branch.original_file_name,
        &mut out,
    );
    pattern(
        params,
        r#""asset"."originalPath""#,
        &branch.original_path,
        &mut out,
    );
    if let Some(text) = &branch.ocr {
        let text = params.bind(tokenize_for_search(text).join(" "));
        out.push(format!(
            r#"exists (select from "ocr_search" where "ocr_search"."assetId" = "asset"."id" and f_unaccent(ocr_search.text) %>> f_unaccent({text}))"#
        ));
    }
    comparison(
        params,
        r#""asset"."fileCreatedAt""#,
        &branch.taken_at,
        &mut out,
    );
    comparison(
        params,
        r#""asset"."createdAt""#,
        &branch.created_at,
        &mut out,
    );
    comparison(
        params,
        r#""asset"."updatedAt""#,
        &branch.updated_at,
        &mut out,
    );
    comparison(
        params,
        r#""asset"."deletedAt""#,
        &branch.trashed_at,
        &mut out,
    );
    ids_predicates(params, &branch.album_ids, &ALBUM_IDS, &mut out);
    ids_predicates(params, &branch.person_ids, &PERSON_IDS, &mut out);
    ids_predicates(params, &branch.tag_ids, &TAG_IDS, &mut out);
    comparison(params, r#""asset"."checksum""#, &branch.checksum, &mut out);
    if let Some(path) = &branch.encoded_video_path {
        let mut conditions = Vec::new();
        comparison(params, r#""asset_file"."path""#, path, &mut conditions);
        out.push(format!(
            r#"exists ({ENCODED_VIDEO_FILES} and "asset_file"."isEdited" = false and {})"#,
            and(&conditions)
        ));
    }
    out
}

fn exif_predicates(params: &mut Params, branch: &FilterBranch) -> Vec<String> {
    let mut out = Vec::new();
    comparison(params, r#""asset_exif"."city""#, &branch.city, &mut out);
    comparison(params, r#""asset_exif"."state""#, &branch.state, &mut out);
    comparison(
        params,
        r#""asset_exif"."country""#,
        &branch.country,
        &mut out,
    );
    comparison(params, r#""asset_exif"."make""#, &branch.make, &mut out);
    comparison(params, r#""asset_exif"."model""#, &branch.model, &mut out);
    comparison(
        params,
        r#""asset_exif"."lensModel""#,
        &branch.lens_model,
        &mut out,
    );
    pattern(
        params,
        r#""asset_exif"."description""#,
        &branch.description,
        &mut out,
    );
    comparison(
        params,
        r#""asset_exif"."rating""#,
        &untyped(&branch.rating, "int4"),
        &mut out,
    );
    comparison(
        params,
        r#""asset_exif"."fileSizeInByte""#,
        &untyped(&branch.file_size_in_bytes, "int8"),
        &mut out,
    );
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchScope {
    pub user_ids: Vec<Uuid>,
    pub locked_owner_id: Uuid,
    pub viewing_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FilterClauses {
    pub needs_exif_join: bool,
    pub wheres: Vec<String>,
}

fn ownership(params: &mut Params, scope: &SearchScope) -> String {
    let ids = params.bind(scope.user_ids.clone());
    format!(r#""asset"."ownerId" = any({ids}::uuid[])"#)
}

pub fn filter_clauses(
    params: &mut Params,
    filter: &SearchFilter,
    scope: &SearchScope,
) -> FilterClauses {
    let top_confined = filter.branch.is_album_confined();
    let any_branch_confined = filter.or.iter().any(FilterBranch::is_album_confined);
    let scope_per_branch = !top_confined && any_branch_confined;
    let scope_globally = !top_confined && !any_branch_confined;
    let mut wheres = Vec::new();
    if scope_globally {
        wheres.push(ownership(params, scope));
    }

    let top_exif = exif_predicates(params, &filter.branch);
    let branch_exif: Vec<Vec<String>> = filter
        .or
        .iter()
        .map(|branch| exif_predicates(params, branch))
        .collect();
    let needs_exif_join =
        !top_exif.is_empty() || branch_exif.iter().any(|predicates| !predicates.is_empty());

    let locked_owner = params.bind(scope.locked_owner_id);
    wheres.push(format!(
        r#"("asset"."visibility" != 'locked' or "asset"."ownerId" = {locked_owner})"#
    ));

    let mut predicates = branch_predicates(params, &filter.branch);
    predicates.extend(top_exif);
    if !filter.or.is_empty() {
        let mut alternatives = Vec::new();
        for (branch, exif) in filter.or.iter().zip(branch_exif) {
            let mut conditions = branch_predicates(params, branch);
            conditions.extend(exif);
            if scope_per_branch && !branch.is_album_confined() {
                conditions.push(ownership(params, scope));
            }
            alternatives.push(and(&conditions));
        }
        predicates.push(or(&alternatives));
    }
    if !predicates.is_empty() {
        wheres.push(and(&predicates));
    }

    FilterClauses {
        needs_exif_join,
        wheres,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> SearchScope {
        SearchScope {
            user_ids: vec![Uuid::nil()],
            locked_owner_id: Uuid::nil(),
            viewing_user_id: None,
        }
    }

    #[test]
    fn baseline_scopes_globally() {
        let mut params = Params::new();
        let clauses = filter_clauses(&mut params, &SearchFilter::default(), &scope());
        assert!(!clauses.needs_exif_join);
        assert_eq!(clauses.wheres.len(), 2);
        assert!(clauses.wheres[0].contains("any($1::uuid[])"));
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn mixed_scope_or() {
        let mut params = Params::new();
        let filter = SearchFilter {
            branch: FilterBranch::default(),
            or: vec![
                FilterBranch {
                    album_ids: IdsFilter {
                        any: Some(vec![Uuid::nil()]),
                        ..IdsFilter::default()
                    },
                    ..FilterBranch::default()
                },
                FilterBranch {
                    city: Comparison {
                        eq: Some(Some("Paris".to_owned())),
                        ..Comparison::default()
                    },
                    ..FilterBranch::default()
                },
            ],
        };
        let clauses = filter_clauses(&mut params, &filter, &scope());
        assert!(clauses.needs_exif_join);
        assert_eq!(clauses.wheres.len(), 2);
        let last = &clauses.wheres[1];
        assert!(last.starts_with("(exists (select from \"album_asset\""));
        assert!(
            last.contains(r#"("asset_exif"."city" = $1 and "asset"."ownerId" = any($4::uuid[]))"#)
        );
    }

    #[test]
    fn null_comparisons() {
        let mut params = Params::new();
        let mut out = Vec::new();
        comparison::<String>(
            &mut params,
            "c",
            &Comparison {
                eq: Some(None),
                ne: Some(None),
                any_of: Some(vec!["a".to_owned(), "b".to_owned()]),
                ..Comparison::default()
            },
            &mut out,
        );
        assert_eq!(out, vec!["c is null", "c is not null", "c in ($1, $2)"]);
    }

    #[test]
    fn numbers_are_bound_untyped_like_postgres_js() {
        assert_eq!(js_number_text(5.0), "5");
        assert_eq!(js_number_text(-0.0), "0");
        assert_eq!(js_number_text(4.5), "4.5");
        assert!(js_number_text(1e21).contains('e'));
        let mut params = Params::new();
        let mut out = Vec::new();
        let filter = Comparison {
            lt: Some(4.5),
            any_of: Some(vec![1.0, 2.0]),
            ..Comparison::default()
        };
        comparison(&mut params, "r", &untyped(&filter, "int4"), &mut out);
        assert_eq!(out, vec!["r < $1::int4", "r in ($2::int4, $3::int4)"]);
    }

    #[test]
    fn ids_all_single_uses_any() {
        let mut params = Params::new();
        let mut out = Vec::new();
        let id = Uuid::from_u128(1);
        ids_predicates(
            &mut params,
            &IdsFilter {
                all: Some(vec![id, id]),
                ..IdsFilter::default()
            },
            &TAG_IDS,
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert!(!out[0].contains("group by"));
    }

    #[test]
    fn enum_values_are_literals() {
        let mut params = Params::new();
        let mut out = Vec::new();
        comparison(
            &mut params,
            "v",
            &Comparison {
                ne: Some(Some("locked")),
                ..Comparison::default()
            },
            &mut out,
        );
        assert_eq!(out, vec!["v != 'locked'"]);
        assert!(params.is_empty());
    }
}
