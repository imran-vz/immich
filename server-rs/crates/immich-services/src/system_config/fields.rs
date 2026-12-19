use std::sync::LazyLock;

use immich_core::enums::ConfigVisibility;
use immich_openapi::zod::{self, Node};
use immich_openapi::{ADMIN_CONFIG_DTO, ValidationIssue};
use serde_json::{Map, Value};

use super::refine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    None,
    Cron,
    EmptyOrUrl(&'static str),
    HttpsDomain(&'static str),
    HttpsDomains(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct FieldSpec {
    pub key: &'static str,
    pub visibility: ConfigVisibility,
    pub strict_bool: bool,
    pub coerce_number: bool,
    pub extra: Extra,
}

const fn field(key: &'static str) -> FieldSpec {
    FieldSpec {
        key,
        visibility: ConfigVisibility::Admin,
        strict_bool: false,
        coerce_number: false,
        extra: Extra::None,
    }
}

const fn user(key: &'static str) -> FieldSpec {
    FieldSpec {
        visibility: ConfigVisibility::User,
        ..field(key)
    }
}

const fn public(key: &'static str) -> FieldSpec {
    FieldSpec {
        visibility: ConfigVisibility::Public,
        ..field(key)
    }
}

const fn strict(spec: FieldSpec) -> FieldSpec {
    FieldSpec {
        strict_bool: true,
        ..spec
    }
}

const fn coerce(key: &'static str) -> FieldSpec {
    FieldSpec {
        coerce_number: true,
        ..field(key)
    }
}

const fn extra(spec: FieldSpec, extra: Extra) -> FieldSpec {
    FieldSpec { extra, ..spec }
}

const fn cron(key: &'static str) -> FieldSpec {
    extra(field(key), Extra::Cron)
}

pub const CONFIG_FIELDS: &[FieldSpec] = &[
    field("backup.database.enabled"),
    cron("backup.database.cronExpression"),
    field("backup.database.keepLastAmount"),
    field("upload.maxSize"),
    field("upload.minSize"),
    field("upload.maxAppendSize"),
    field("upload.minAppendSize"),
    field("upload.maxAge"),
    coerce("ffmpeg.crf"),
    coerce("ffmpeg.threads"),
    field("ffmpeg.preset"),
    field("ffmpeg.targetVideoCodec"),
    field("ffmpeg.acceptedVideoCodecs"),
    field("ffmpeg.targetAudioCodec"),
    field("ffmpeg.acceptedAudioCodecs"),
    field("ffmpeg.acceptedContainers"),
    field("ffmpeg.targetResolution"),
    field("ffmpeg.maxBitrate"),
    coerce("ffmpeg.bframes"),
    coerce("ffmpeg.refs"),
    coerce("ffmpeg.gopSize"),
    field("ffmpeg.temporalAQ"),
    field("ffmpeg.cqMode"),
    field("ffmpeg.twoPass"),
    field("ffmpeg.preferredHwDevice"),
    field("ffmpeg.transcode"),
    field("ffmpeg.accel"),
    field("ffmpeg.accelDecode"),
    field("ffmpeg.tonemap"),
    public("ffmpeg.realtime.enabled"),
    user("ffmpeg.realtime.videoCodecs"),
    user("ffmpeg.realtime.resolutions"),
    strict(field("integrityChecks.missingFiles.enabled")),
    cron("integrityChecks.missingFiles.cronExpression"),
    strict(field("integrityChecks.untrackedFiles.enabled")),
    cron("integrityChecks.untrackedFiles.cronExpression"),
    strict(field("integrityChecks.checksumFiles.enabled")),
    cron("integrityChecks.checksumFiles.cronExpression"),
    field("integrityChecks.checksumFiles.timeLimit"),
    field("integrityChecks.checksumFiles.percentageLimit"),
    field("job.thumbnailGeneration.concurrency"),
    field("job.metadataExtraction.concurrency"),
    field("job.videoConversion.concurrency"),
    field("job.faceDetection.concurrency"),
    field("job.smartSearch.concurrency"),
    field("job.backgroundTask.concurrency"),
    field("job.migration.concurrency"),
    field("job.search.concurrency"),
    field("job.sidecar.concurrency"),
    field("job.library.concurrency"),
    field("job.notifications.concurrency"),
    field("job.ocr.concurrency"),
    field("job.workflow.concurrency"),
    field("job.editor.concurrency"),
    field("job.integrityCheck.concurrency"),
    field("logging.enabled"),
    field("logging.level"),
    user("machineLearning.enabled"),
    field("machineLearning.urls"),
    field("machineLearning.availabilityChecks.enabled"),
    field("machineLearning.availabilityChecks.timeout"),
    field("machineLearning.availabilityChecks.interval"),
    strict(user("machineLearning.clip.enabled")),
    field("machineLearning.clip.modelName"),
    strict(user("machineLearning.duplicateDetection.enabled")),
    field("machineLearning.duplicateDetection.maxDistance"),
    strict(user("machineLearning.facialRecognition.enabled")),
    field("machineLearning.facialRecognition.modelName"),
    field("machineLearning.facialRecognition.minScore"),
    field("machineLearning.facialRecognition.maxDistance"),
    user("machineLearning.facialRecognition.minFaces"),
    strict(user("machineLearning.ocr.enabled")),
    field("machineLearning.ocr.modelName"),
    field("machineLearning.ocr.maxResolution"),
    field("machineLearning.ocr.minDetectionScore"),
    field("machineLearning.ocr.minRecognitionScore"),
    public("map.enabled"),
    public("map.lightStyle"),
    public("map.darkStyle"),
    user("reverseGeocoding.enabled"),
    field("metadata.faces.import"),
    public("oauth.autoLaunch"),
    field("oauth.autoRegister"),
    public("oauth.buttonText"),
    field("oauth.clientId"),
    field("oauth.clientSecret"),
    field("oauth.tokenEndpointAuthMethod"),
    field("oauth.timeout"),
    field("oauth.allowInsecureRequests"),
    field("oauth.defaultStorageQuota"),
    public("oauth.enabled"),
    extra(
        field("oauth.issuerUrl"),
        Extra::EmptyOrUrl("Issuer URL must be an empty string or a valid URL"),
    ),
    extra(
        user("oauth.accountManagementUrl"),
        Extra::EmptyOrUrl("Account management URL must be an empty string or a valid URL"),
    ),
    field("oauth.scope"),
    field("oauth.prompt"),
    extra(
        field("oauth.endSessionEndpoint"),
        Extra::EmptyOrUrl("endSessionEndpoint must be an empty string or a valid URL"),
    ),
    field("oauth.signingAlgorithm"),
    field("oauth.profileSigningAlgorithm"),
    field("oauth.storageLabelClaim"),
    field("oauth.storageQuotaClaim"),
    field("oauth.roleClaim"),
    field("oauth.mobileOverrideEnabled"),
    field("oauth.mobileRedirectUri"),
    public("passkey.enabled"),
    extra(
        field("passkey.domain"),
        Extra::HttpsDomain("Passkey domain"),
    ),
    extra(
        field("passkey.additionalDomains"),
        Extra::HttpsDomains("Additional domain"),
    ),
    public("passwordLogin.enabled"),
    field("storageTemplate.enabled"),
    field("storageTemplate.hashVerificationEnabled"),
    field("storageTemplate.template"),
    field("image.thumbnail.format"),
    field("image.thumbnail.quality"),
    user("image.thumbnail.size"),
    field("image.thumbnail.progressive"),
    field("image.thumbnail.effort"),
    field("image.preview.format"),
    field("image.preview.quality"),
    user("image.preview.size"),
    field("image.preview.progressive"),
    field("image.preview.effort"),
    user("image.fullsize.enabled"),
    field("image.fullsize.format"),
    field("image.fullsize.quality"),
    field("image.fullsize.progressive"),
    field("image.fullsize.effort"),
    field("image.colorspace"),
    field("image.extractEmbedded"),
    field("newVersionCheck.enabled"),
    field("newVersionCheck.channel"),
    field("nightlyTasks.startTime"),
    field("nightlyTasks.databaseCleanup"),
    field("nightlyTasks.missingThumbnails"),
    field("nightlyTasks.clusterNewFaces"),
    field("nightlyTasks.generateMemories"),
    field("nightlyTasks.syncQuotaUsage"),
    field("nightlyTasks.removeStaleUploads"),
    user("trash.enabled"),
    user("trash.days"),
    field("theme.customCss"),
    field("library.scan.enabled"),
    cron("library.scan.cronExpression"),
    field("library.watch.enabled"),
    user("notifications.smtp.enabled"),
    field("notifications.smtp.from"),
    field("notifications.smtp.replyTo"),
    field("notifications.smtp.transport.ignoreCert"),
    field("notifications.smtp.transport.host"),
    field("notifications.smtp.transport.port"),
    field("notifications.smtp.transport.secure"),
    field("notifications.smtp.transport.username"),
    field("notifications.smtp.transport.password"),
    user("notifications.apprise.enabled"),
    extra(
        field("notifications.apprise.url"),
        Extra::EmptyOrUrl("Apprise URL must be an empty string or a valid URL"),
    ),
    field("notifications.apprise.configId"),
    field("notifications.apprise.username"),
    field("notifications.apprise.password"),
    field("notifications.apprise.timeout"),
    field("templates.email.welcomeTemplate"),
    field("templates.email.albumInviteTemplate"),
    field("templates.email.albumUpdateTemplate"),
    extra(
        user("server.externalDomain"),
        Extra::EmptyOrUrl("External domain must be an empty string or a valid URL"),
    ),
    public("server.loginPageMessage"),
    user("server.publicUsers"),
    user("user.deleteDelay"),
];

pub const CONFIG_SECRET_KEYS: &[&str] = &[
    "oauth.clientSecret",
    "notifications.smtp.transport.password",
    "notifications.apprise.password",
];

pub const CONFIG_ENV_PREFIX: &str = "IMMICH_CONFIG_";
pub const CONFIG_ERROR_VALUE_MAX_LENGTH: usize = 100;

fn deref(mut node: Node) -> Node {
    while let Node::Ref(inner) = node {
        node = *inner;
    }
    node
}

fn leaf_node(key: &str) -> Option<(Node, Option<&'static str>)> {
    let mut node = deref(ADMIN_CONFIG_DTO);
    let mut default = None;
    for segment in key.split('.') {
        let Node::Object(object) = node else {
            return None;
        };
        let field = object.fields.iter().find(|field| field.name == segment)?;
        node = deref(field.node);
        default = field.default;
    }
    Some((node, default))
}

pub struct ResolvedField {
    pub spec: FieldSpec,
    pub node: Option<Node>,
    pub schema_default: Option<Value>,
    pub env_name: String,
}

pub static FIELDS: LazyLock<Vec<ResolvedField>> = LazyLock::new(|| {
    CONFIG_FIELDS
        .iter()
        .map(|spec| {
            let leaf = leaf_node(spec.key);
            let node = leaf.map(|(node, _)| match node {
                Node::Boolean if !spec.strict_bool => Node::LooseBool,
                Node::Number(number) if spec.coerce_number => Node::CoerceNumber(number),
                other => other,
            });
            let schema_default = leaf
                .and_then(|(_, default)| default)
                .and_then(|text| serde_json::from_str(text).ok());
            ResolvedField {
                spec: *spec,
                node,
                schema_default,
                env_name: get_config_env_name(spec.key),
            }
        })
        .collect()
});

fn split_words(segment: &str) -> Vec<String> {
    let chars: Vec<char> = segment.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for (index, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        if let Some(&previous) = current.chars().last().as_ref() {
            let next = chars.get(index + 1).copied();
            let boundary = (previous.is_ascii_lowercase() && c.is_ascii_uppercase())
                || (previous.is_ascii_digit() != c.is_ascii_digit())
                || (previous.is_ascii_uppercase()
                    && c.is_ascii_uppercase()
                    && next.is_some_and(|next| next.is_ascii_lowercase()));
            if boundary {
                words.push(std::mem::take(&mut current));
            }
        }
        current.push(c);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

pub fn snake_case(key: &str) -> String {
    split_words(key)
        .iter()
        .map(|word| word.to_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

pub fn get_config_env_name(key: &str) -> String {
    format!("{CONFIG_ENV_PREFIX}{}", snake_case(key).to_uppercase())
}

pub fn get_path<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    key.split('.')
        .try_fold(value, |current, segment| current.as_object()?.get(segment))
}

pub fn set_path(target: &mut Value, key: &str, value: Value) {
    let mut current = target;
    let mut segments = key.split('.').peekable();
    while let Some(segment) = segments.next() {
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
        let Value::Object(map) = current else {
            return;
        };
        if segments.peek().is_none() {
            map.insert(segment.to_owned(), value);
            return;
        }
        current = map
            .entry(segment.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
    }
}

pub fn unset_deep(target: &mut Value, key: &str) {
    let segments: Vec<&str> = key.split('.').collect();
    for depth in (1..=segments.len()).rev() {
        let (parents, last) = segments[..depth].split_at(depth - 1);
        let parent = parents.iter().try_fold(&mut *target, |current, segment| {
            current.as_object_mut()?.get_mut(*segment)
        });
        if let (Some(Value::Object(map)), Some(last)) = (parent, last.first()) {
            map.remove(*last);
        }
        let remaining = segments[..depth - 1]
            .iter()
            .try_fold(&*target, |current, segment| {
                current.as_object()?.get(*segment)
            });
        if remaining.is_some_and(|value| !is_empty(value)) {
            break;
        }
    }
}

pub fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Object(map) => map.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::String(text) => text.is_empty(),
        Value::Bool(_) | Value::Number(_) => true,
    }
}

impl ResolvedField {
    pub fn key(&self) -> &'static str {
        self.spec.key
    }

    pub fn validate(&self, input: &Value) -> Result<Value, Vec<ValidationIssue>> {
        let path = Vec::new();
        self.validate_at(input, &path)
    }

    pub fn validate_at(
        &self,
        input: &Value,
        path: &[String],
    ) -> Result<Value, Vec<ValidationIssue>> {
        let output = match self.node {
            Some(node) => {
                let mut issues = zod::Issues::default();
                let mut path = path.to_vec();
                let output = zod::run(node, Some(input), &mut path, &mut issues);
                if !issues.is_empty() {
                    return Err(issues.into_vec());
                }
                output.unwrap_or(Value::Null)
            }
            None => input.clone(),
        };
        let issues = refine::field_issues(self.spec.extra, &output, path);
        if issues.is_empty() {
            Ok(output)
        } else {
            Err(issues)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_has_a_node_and_default() {
        let defaults = super::super::defaults();
        for field in FIELDS.iter() {
            assert!(field.node.is_some(), "{}", field.key());
            assert!(
                get_path(&defaults, field.key()).is_some(),
                "{}",
                field.key()
            );
        }
        assert_eq!(FIELDS.len(), CONFIG_FIELDS.len());
    }

    #[test]
    fn env_names() {
        assert_eq!(
            get_config_env_name("ffmpeg.crf"),
            "IMMICH_CONFIG_FFMPEG_CRF"
        );
        assert_eq!(
            get_config_env_name("ffmpeg.temporalAQ"),
            "IMMICH_CONFIG_FFMPEG_TEMPORAL_AQ"
        );
        assert_eq!(
            get_config_env_name("machineLearning.clip.modelName"),
            "IMMICH_CONFIG_MACHINE_LEARNING_CLIP_MODEL_NAME"
        );
        assert_eq!(snake_case("HTMLParser2x"), "html_parser_2_x");
    }

    #[test]
    fn unset_deep_prunes_empty_parents() {
        let mut value = serde_json::json!({ "a": { "b": { "c": 1 } }, "d": { "e": 1, "f": 2 } });
        unset_deep(&mut value, "a.b.c");
        unset_deep(&mut value, "d.e");
        assert_eq!(value, serde_json::json!({ "d": { "f": 2 } }));
    }

    #[test]
    fn bool_fields() {
        let field = FIELDS.iter().find(|field| field.key() == "trash.enabled");
        assert_eq!(
            field.map(|field| field.validate(&Value::String("false".into()))),
            Some(Ok(Value::Bool(false)))
        );
        let strict = FIELDS
            .iter()
            .find(|field| field.key() == "machineLearning.clip.enabled");
        assert!(strict.is_some_and(|field| field.validate(&Value::String("true".into())).is_err()));
    }
}
