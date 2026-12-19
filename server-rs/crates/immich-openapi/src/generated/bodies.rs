#![allow(clippy::unreadable_literal, clippy::excessive_precision)]
static PATTERN_0: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
        )
    }),
};
static PATTERN_1: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:[01]\\d|2[0-3]):[0-5]\\d$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex("^(?:[01]\\d|2[0-3]):[0-5]\\d$")
    }),
};
static PATTERN_2: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([\\dA-Za-z][\\w-]*)?$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex("^([\\dA-Za-z][\\w-]*)?$")),
};
static PATTERN_3: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))T(?:(?:[01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(?:\\.\\d+)?(?:Z|([+-](?:[01]\\d|2[0-3]):[0-5]\\d)))$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))T(?:(?:[01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(?:\\.\\d+)?(?:Z|([+-](?:[01]\\d|2[0-3]):[0-5]\\d)))$",
        )
    }),
};
static PATTERN_4: crate::zod::Pattern = crate::zod::Pattern {
    source: "^[A-Za-z0-9_-]{43}$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex("^[A-Za-z0-9_-]{43}$")),
};
static PATTERN_5: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:[A-Za-z0-9_-]{4})*(?:[A-Za-z0-9_-]{2,3})?$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex("^(?:[A-Za-z0-9_-]{4})*(?:[A-Za-z0-9_-]{2,3})?$")
    }),
};
static PATTERN_6: crate::zod::Pattern = crate::zod::Pattern {
    source: "^IM(SV|CL)(-[\\dA-Za-z]{4}){8}$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex("^IM(SV|CL)(-[\\dA-Za-z]{4}){8}$")
    }),
};
static PATTERN_7: crate::zod::Pattern = crate::zod::Pattern {
    source: "^[\\p{L}\\p{M}\\p{N}.!#$%&'*+/=?^_`{|}~-]+@[\\p{L}\\p{N}](?:[\\p{L}\\p{M}\\p{N}-]{0,61}[\\p{L}\\p{M}\\p{N}])?(?:\\.[\\p{L}\\p{N}](?:[\\p{L}\\p{M}\\p{N}-]{0,61}[\\p{L}\\p{M}\\p{N}])?)*$",
    flags: "u",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^[\\p{L}\\p{M}\\p{N}.!#$%&'*+/=?^_`{|}~-]+@[\\p{L}\\p{N}](?:[\\p{L}\\p{M}\\p{N}-]{0,61}[\\p{L}\\p{M}\\p{N}])?(?:\\.[\\p{L}\\p{N}](?:[\\p{L}\\p{M}\\p{N}-]{0,61}[\\p{L}\\p{M}\\p{N}])?)*$",
        )
    }),
};
static PATTERN_8: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))$",
        )
    }),
};
static PATTERN_9: crate::zod::Pattern = crate::zod::Pattern {
    source: "^#?([0-9A-Fa-f]{3}|[0-9A-Fa-f]{4}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^#?([0-9A-Fa-f]{3}|[0-9A-Fa-f]{4}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$",
        )
    }),
};
static PATTERN_10: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
        )
    }),
};
static PATTERN_11: crate::zod::Pattern = crate::zod::Pattern {
    source: "^\\d{6}$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex("^\\d{6}$")),
};
static PATTERN_12: crate::zod::Pattern = crate::zod::Pattern {
    source: "^[^/]*$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex("^[^/]*$")),
};
pub static BODY_PATTERNS: &[&crate::zod::Pattern] = &[
    &PATTERN_0,
    &PATTERN_1,
    &PATTERN_2,
    &PATTERN_3,
    &PATTERN_4,
    &PATTERN_5,
    &PATTERN_6,
    &PATTERN_7,
    &PATTERN_8,
    &PATTERN_9,
    &PATTERN_10,
    &PATTERN_11,
    &PATTERN_12,
];
pub static ACTIVITY_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ActivityCreateDto",
        fields: &[
            crate::zod::Field {
                name: "albumId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&REACTION_TYPE),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "comment",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_activity_create_dto),
    });
pub static ADD_USERS_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AddUsersDto",
    fields: &[crate::zod::Field {
        name: "albumUsers",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::Ref(&ALBUM_USER_ADD_DTO),
            min_items: Some(1u64),
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static ADMIN_CONFIG_APPRISE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigAppriseDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "url",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: Some(crate::refine::fields::apprise_url),
            },
            crate::zod::Field {
                name: "configId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "username",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "timeout",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(300f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_BACKUPS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigBackupsDto",
        fields: &[crate::zod::Field {
            name: "database",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_DATABASE_BACKUP_DTO),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_CLIP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigClipDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "modelName",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_DATABASE_BACKUP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigDatabaseBackupDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cronExpression",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "keepLastAmount",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AdminConfigDto",
    fields: &[
        crate::zod::Field {
            name: "backup",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_BACKUPS_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "upload",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_UPLOAD_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ffmpeg",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_F_FMPEG_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "integrityChecks",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_CHECKS_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "job",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "logging",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_LOGGING_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "machineLearning",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_MACHINE_LEARNING_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "map",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_MAP_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "reverseGeocoding",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_REVERSE_GEOCODING_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "metadata",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_METADATA_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "oauth",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_O_AUTH_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "passkey",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_PASSKEY_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "passwordLogin",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_PASSWORD_LOGIN_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "storageTemplate",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_STORAGE_TEMPLATE_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "image",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_IMAGE_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "newVersionCheck",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_NEW_VERSION_CHECK_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "nightlyTasks",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_NIGHTLY_TASKS_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trash",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_TRASH_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "theme",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_THEME_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "library",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "notifications",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_NOTIFICATIONS_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "templates",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_TEMPLATES_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "server",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_SERVER_DTO),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "user",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_USER_DTO),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static ADMIN_CONFIG_DUPLICATE_DETECTION_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigDuplicateDetectionDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxDistance",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0.001f64),
                    maximum: Some(0.1f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_F_FMPEG_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigFFmpegDto",
        fields: &[
            crate::zod::Field {
                name: "crf",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(51f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "threads",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "preset",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "targetVideoCodec",
                node: crate::zod::Node::Ref(&VIDEO_CODEC),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "acceptedVideoCodecs",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&VIDEO_CODEC),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "targetAudioCodec",
                node: crate::zod::Node::Ref(&AUDIO_CODEC),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "acceptedAudioCodecs",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&AUDIO_CODEC),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "acceptedContainers",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&VIDEO_CONTAINER),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "targetResolution",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxBitrate",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "bframes",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-1f64),
                    maximum: Some(16f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "refs",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(6f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "gopSize",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "temporalAQ",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cqMode",
                node: crate::zod::Node::Ref(&CQ_MODE),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "twoPass",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "preferredHwDevice",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "transcode",
                node: crate::zod::Node::Ref(&TRANSCODE_POLICY),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "accel",
                node: crate::zod::Node::Ref(&TRANSCODE_HW_ACCEL),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "accelDecode",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tonemap",
                node: crate::zod::Node::Ref(&TONE_MAPPING),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "realtime",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_F_FMPEG_REALTIME_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_F_FMPEG_REALTIME_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigFFmpegRealtimeDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "videoCodecs",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&VIDEO_CODEC),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "resolutions",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&HLS_VIDEO_RESOLUTION),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_FACES_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigFacesDto",
        fields: &[crate::zod::Field {
            name: "import",
            node: crate::zod::Node::LooseBool,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_FACIAL_RECOGNITION_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigFacialRecognitionDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "modelName",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minScore",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0.1f64),
                    maximum: Some(1f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxDistance",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0.1f64),
                    maximum: Some(2f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minFaces",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_GENERATED_FULLSIZE_IMAGE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigGeneratedFullsizeImageDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "format",
                node: crate::zod::Node::Ref(&IMAGE_FORMAT),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "quality",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(100f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "progressive",
                node: crate::zod::Node::LooseBool,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "effort",
                node: crate::zod::Node::Ref(&IMAGE_EFFORT),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_GENERATED_IMAGE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigGeneratedImageDto",
        fields: &[
            crate::zod::Field {
                name: "format",
                node: crate::zod::Node::Ref(&IMAGE_FORMAT),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "quality",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(100f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "size",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "progressive",
                node: crate::zod::Node::LooseBool,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "effort",
                node: crate::zod::Node::Ref(&IMAGE_EFFORT),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_IMAGE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigImageDto",
        fields: &[
            crate::zod::Field {
                name: "thumbnail",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_GENERATED_IMAGE_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "preview",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_GENERATED_IMAGE_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "fullsize",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_GENERATED_FULLSIZE_IMAGE_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "colorspace",
                node: crate::zod::Node::Ref(&COLORSPACE),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "extractEmbedded",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_INTEGRITY_CHECKS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigIntegrityChecksDto",
        fields: &[
            crate::zod::Field {
                name: "missingFiles",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_JOB_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "untrackedFiles",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_JOB_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "checksumFiles",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_CHECKSUM_JOB_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_INTEGRITY_CHECKSUM_JOB_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigIntegrityChecksumJobDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cronExpression",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "timeLimit",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "percentageLimit",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0f64),
                    maximum: Some(1f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_INTEGRITY_JOB_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigIntegrityJobDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cronExpression",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_JOB_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigJobDto",
        fields: &[
            crate::zod::Field {
                name: "thumbnailGeneration",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "metadataExtraction",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "videoConversion",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "faceDetection",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "smartSearch",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "backgroundTask",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "migration",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "search",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "sidecar",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "library",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notifications",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "workflow",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "editor",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "integrityCheck",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_JOB_SETTINGS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigJobSettingsDto",
        fields: &[crate::zod::Field {
            name: "concurrency",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_LIBRARY_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigLibraryDto",
        fields: &[
            crate::zod::Field {
                name: "scan",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_SCAN_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "watch",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_WATCH_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_LIBRARY_SCAN_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigLibraryScanDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cronExpression",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_LIBRARY_WATCH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigLibraryWatchDto",
        fields: &[crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::LooseBool,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_LOGGING_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigLoggingDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "level",
                node: crate::zod::Node::Ref(&LOG_LEVEL),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_MACHINE_LEARNING_AVAILABILITY_CHECKS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigMachineLearningAvailabilityChecksDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "timeout",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "interval",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_MACHINE_LEARNING_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigMachineLearningDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "urls",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "availabilityChecks",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_MACHINE_LEARNING_AVAILABILITY_CHECKS_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "clip",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_CLIP_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "duplicateDetection",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_DUPLICATE_DETECTION_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "facialRecognition",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_FACIAL_RECOGNITION_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_OCR_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_MAP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigMapDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lightStyle",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Url,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "darkStyle",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Url,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_METADATA_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigMetadataDto",
        fields: &[crate::zod::Field {
            name: "faces",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_FACES_DTO),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_NEW_VERSION_CHECK_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigNewVersionCheckDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "channel",
                node: crate::zod::Node::Ref(&RELEASE_CHANNEL),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_NIGHTLY_TASKS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigNightlyTasksDto",
        fields: &[
            crate::zod::Field {
                name: "startTime",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Other("time"),
                    pattern: Some(&PATTERN_1),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected string in HH:MM format, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected string in HH:MM format, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "databaseCleanup",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "missingThumbnails",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "clusterNewFaces",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "generateMemories",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "syncQuotaUsage",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "removeStaleUploads",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_NOTIFICATIONS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigNotificationsDto",
        fields: &[
            crate::zod::Field {
                name: "smtp",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_SMTP_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "apprise",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_APPRISE_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_O_AUTH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigOAuthDto",
        fields: &[
            crate::zod::Field {
                name: "autoLaunch",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "autoRegister",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "buttonText",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "clientId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "clientSecret",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tokenEndpointAuthMethod",
                node: crate::zod::Node::Ref(&O_AUTH_TOKEN_ENDPOINT_AUTH_METHOD),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "timeout",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "allowInsecureRequests",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "defaultStorageQuota",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(0f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "issuerUrl",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: Some(crate::refine::fields::issuer_url),
            },
            crate::zod::Field {
                name: "accountManagementUrl",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: Some("\"\""),
                check: Some(crate::refine::fields::account_management_url),
            },
            crate::zod::Field {
                name: "scope",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "prompt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "endSessionEndpoint",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: Some(crate::refine::fields::end_session_endpoint),
            },
            crate::zod::Field {
                name: "signingAlgorithm",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "profileSigningAlgorithm",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "storageLabelClaim",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "storageQuotaClaim",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "roleClaim",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "mobileOverrideEnabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "mobileRedirectUri",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_admin_config_o_auth_dto),
    });
pub static ADMIN_CONFIG_OCR_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigOcrDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "modelName",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxResolution",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minDetectionScore",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0.1f64),
                    maximum: Some(1f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minRecognitionScore",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(0.1f64),
                    maximum: Some(1f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_PASSKEY_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigPasskeyDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "domain",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Url,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "additionalDomains",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Url,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_PASSWORD_LOGIN_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigPasswordLoginDto",
        fields: &[crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::LooseBool,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_REVERSE_GEOCODING_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigReverseGeocodingDto",
        fields: &[crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::LooseBool,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_SERVER_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigServerDto",
        fields: &[
            crate::zod::Field {
                name: "externalDomain",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "loginPageMessage",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "publicUsers",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_SMTP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigSmtpDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "from",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "replyTo",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "transport",
                node: crate::zod::Node::Ref(&ADMIN_CONFIG_SMTP_TRANSPORT_DTO),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_SMTP_TRANSPORT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigSmtpTransportDto",
        fields: &[
            crate::zod::Field {
                name: "ignoreCert",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "host",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "port",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(65535f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "secure",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "username",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_STORAGE_TEMPLATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigStorageTemplateDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "hashVerificationEnabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "template",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_TEMPLATE_EMAILS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigTemplateEmailsDto",
        fields: &[
            crate::zod::Field {
                name: "welcomeTemplate",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumInviteTemplate",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumUpdateTemplate",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_TEMPLATES_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigTemplatesDto",
        fields: &[crate::zod::Field {
            name: "email",
            node: crate::zod::Node::Ref(&ADMIN_CONFIG_TEMPLATE_EMAILS_DTO),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_THEME_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigThemeDto",
        fields: &[crate::zod::Field {
            name: "customCss",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_TRASH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigTrashDto",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::LooseBool,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "days",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_CONFIG_UPLOAD_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigUploadDto",
        fields: &[
            crate::zod::Field {
                name: "maxSize",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(1f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minSize",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxAppendSize",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(1f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "minAppendSize",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(0f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "maxAge",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_admin_config_upload_dto),
    });
pub static ADMIN_CONFIG_USER_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminConfigUserDto",
        fields: &[crate::zod::Field {
            name: "deleteDelay",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ADMIN_ONBOARDING_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AdminOnboardingUpdateDto",
        fields: &[crate::zod::Field {
            name: "isOnboarded",
            node: crate::zod::Node::Boolean,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ALBUM_USER_ADD_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AlbumUserAddDto",
        fields: &[
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "role",
                node: crate::zod::Node::Ref(&ALBUM_USER_ROLE),
                optional: true,
                default: Some("\"editor\""),
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ALBUM_USER_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AlbumUserCreateDto",
        fields: &[
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "role",
                node: crate::zod::Node::Ref(&ALBUM_USER_ROLE),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ALBUM_USER_ROLE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("editor"),
    crate::zod::Literal::Str("owner"),
    crate::zod::Literal::Str("viewer"),
]);
pub static ALBUMS_ADD_ASSETS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AlbumsAddAssetsDto",
        fields: &[
            crate::zod::Field {
                name: "albumIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ALBUMS_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AlbumsUpdate",
    fields: &[crate::zod::Field {
        name: "defaultAssetOrder",
        node: crate::zod::Node::Ref(&ASSET_ORDER),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static API_KEY_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ApiKeyCreateDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "permissions",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&PERMISSION),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static API_KEY_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ApiKeyUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "permissions",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&PERMISSION),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static APPRISE_NOTIFICATIONS_UPDATE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AppriseNotificationsUpdate",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumInvite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumUpdate",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "urls",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: Some(1u64),
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "useServerConfig",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tag",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: Some(&PATTERN_2),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::apprise_tag),
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_BULK_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetBulkDeleteDto",
        fields: &[
            crate::zod::Field {
                name: "ids",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "force",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_BULK_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetBulkUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "dateTimeOriginal",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "latitude",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(-90f64),
                    maximum: Some(90f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "longitude",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: Some(-180f64),
                    maximum: Some(180f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rating",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(-1f64),
                        maximum: Some(5f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::rating),
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ids",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "duplicateId",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "dateTimeRelative",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "timeZone",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_asset_bulk_update_dto),
    });
pub static ASSET_BULK_UPLOAD_CHECK_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetBulkUploadCheckDto",
        fields: &[crate::zod::Field {
            name: "assets",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_BULK_UPLOAD_CHECK_ITEM),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_BULK_UPLOAD_CHECK_ITEM: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetBulkUploadCheckItem",
        fields: &[
            crate::zod::Field {
                name: "id",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "checksum",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_COPY_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AssetCopyDto",
    fields: &[
        crate::zod::Field {
            name: "sourceId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "targetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sharedLinks",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: Some("true"),
            check: None,
        },
        crate::zod::Field {
            name: "albums",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: Some("true"),
            check: None,
        },
        crate::zod::Field {
            name: "sidecar",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: Some("true"),
            check: None,
        },
        crate::zod::Field {
            name: "stack",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: Some("true"),
            check: None,
        },
        crate::zod::Field {
            name: "favorite",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: Some("true"),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static ASSET_EDIT_ACTION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("crop"),
    crate::zod::Literal::Str("rotate"),
    crate::zod::Literal::Str("mirror"),
]);
pub static ASSET_EDIT_ACTION_ITEM_DTO: crate::zod::Node = crate::zod::Node::Object(
    &crate::zod::ObjectNode {
        name: "AssetEditActionItemDto",
        fields: &[
            crate::zod::Field {
                name: "action",
                node: crate::zod::Node::Ref(&ASSET_EDIT_ACTION),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "parameters",
                node: crate::zod::Node::Union(&crate::zod::UnionNode {
                    options: &[
                        crate::zod::Node::Ref(&CROP_PARAMETERS),
                        crate::zod::Node::Ref(&ROTATE_PARAMETERS),
                        crate::zod::Node::Ref(&MIRROR_PARAMETERS),
                    ],
                    message: Some(
                        "Invalid parameters for action, expected keys by action: crop: [x, y, width, height]; rotate: [angle]; mirror: [axis]",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_asset_edit_action_item_dto),
    },
);
pub static ASSET_EDITS_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetEditsCreateDto",
        fields: &[crate::zod::Field {
            name: "edits",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_EDIT_ACTION_ITEM_DTO),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: false,
            default: None,
            check: Some(crate::refine::fields::unique_edit_actions),
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_FACE_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetFaceCreateDto",
        fields: &[
            crate::zod::Field {
                name: "personId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "imageWidth",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "imageHeight",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "x",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "y",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "width",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "height",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(-9007199254740991f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_FACE_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetFaceDeleteDto",
        fields: &[crate::zod::Field {
            name: "force",
            node: crate::zod::Node::Boolean,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_FACE_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetFaceUpdateDto",
        fields: &[crate::zod::Field {
            name: "data",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_FACE_UPDATE_ITEM),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_FACE_UPDATE_ITEM: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetFaceUpdateItem",
        fields: &[
            crate::zod::Field {
                name: "personId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_FILE_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("fullsize"),
    crate::zod::Literal::Str("preview"),
    crate::zod::Literal::Str("thumbnail"),
    crate::zod::Literal::Str("sidecar"),
    crate::zod::Literal::Str("encoded_video"),
]);
pub static ASSET_IDS_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AssetIdsDto",
    fields: &[crate::zod::Field {
        name: "assetIds",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: None,
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static ASSET_JOB_NAME: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("refresh-faces"),
    crate::zod::Literal::Str("refresh-metadata"),
    crate::zod::Literal::Str("regenerate-thumbnail"),
    crate::zod::Literal::Str("transcode-video"),
]);
pub static ASSET_JOBS_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AssetJobsDto",
    fields: &[
        crate::zod::Field {
            name: "assetIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::Ref(&ASSET_JOB_NAME),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static ASSET_MEDIA_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMediaCreateDto",
        fields: &[
            crate::zod::Field {
                name: "fileCreatedAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "fileModifiedAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "duration",
                node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(0f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "filename",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetData",
                node: crate::zod::Node::Binary,
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::StringBool,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "livePhotoVideoId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "metadata",
                node: crate::zod::Node::JsonParsed(&crate::zod::Node::Array(
                    &crate::zod::ArrayNode {
                        items: crate::zod::Node::Ref(&ASSET_METADATA_UPSERT_ITEM_DTO),
                        min_items: None,
                        max_items: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "sidecarData",
                node: crate::zod::Node::Binary,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_MEDIA_SIZE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("fullsize"),
    crate::zod::Literal::Str("preview"),
    crate::zod::Literal::Str("thumbnail"),
]);
pub static ASSET_METADATA_BULK_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataBulkDeleteDto",
        fields: &[crate::zod::Field {
            name: "items",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_METADATA_BULK_DELETE_ITEM_DTO),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_METADATA_BULK_DELETE_ITEM_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataBulkDeleteItemDto",
        fields: &[
            crate::zod::Field {
                name: "assetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "key",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_METADATA_BULK_UPSERT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataBulkUpsertDto",
        fields: &[crate::zod::Field {
            name: "items",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_METADATA_BULK_UPSERT_ITEM_DTO),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_METADATA_BULK_UPSERT_ITEM_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataBulkUpsertItemDto",
        fields: &[
            crate::zod::Field {
                name: "assetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "key",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "value",
                node: crate::zod::Node::Record(&crate::zod::Node::Any),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_METADATA_UPSERT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataUpsertDto",
        fields: &[crate::zod::Field {
            name: "items",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ASSET_METADATA_UPSERT_ITEM_DTO),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_METADATA_UPSERT_ITEM_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AssetMetadataUpsertItemDto",
        fields: &[
            crate::zod::Field {
                name: "key",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "value",
                node: crate::zod::Node::Record(&crate::zod::Node::Any),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static ASSET_ORDER: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("asc"),
    crate::zod::Literal::Str("desc"),
]);
pub static ASSET_ORDER_BY: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("takenAt"),
    crate::zod::Literal::Str("createdAt"),
]);
pub static ASSET_TYPE_ENUM: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("IMAGE"),
    crate::zod::Literal::Str("VIDEO"),
    crate::zod::Literal::Str("AUDIO"),
    crate::zod::Literal::Str("OTHER"),
]);
pub static ASSET_VISIBILITY: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("archive"),
    crate::zod::Literal::Str("timeline"),
    crate::zod::Literal::Str("hidden"),
    crate::zod::Literal::Str("locked"),
]);
pub static AUDIO_CODEC: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("mp3"),
    crate::zod::Literal::Str("aac"),
    crate::zod::Literal::Str("opus"),
    crate::zod::Literal::Str("pcm_s16le"),
]);
pub static AUTH_CODE_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AuthCodeCreateDto",
        fields: &[crate::zod::Field {
            name: "codeChallenge",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Other("sha256_base64url"),
                pattern: Some(&PATTERN_4),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static AUTH_CODE_EXCHANGE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "AuthCodeExchangeDto",
        fields: &[
            crate::zod::Field {
                name: "code",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "codeVerifier",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Base64Url,
                    pattern: Some(&PATTERN_5),
                    min_length: Some(43u64),
                    max_length: Some(128u64),
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static AVATAR_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "AvatarUpdate",
    fields: &[crate::zod::Field {
        name: "color",
        node: crate::zod::Node::Ref(&USER_AVATAR_COLOR),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static BOOL_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "BoolFilter",
    fields: &[crate::zod::Field {
        name: "eq",
        node: crate::zod::Node::Boolean,
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static BULK_IDS_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "BulkIdsDto",
    fields: &[crate::zod::Field {
        name: "ids",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: None,
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static CQ_MODE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("auto"),
    crate::zod::Literal::Str("cqp"),
    crate::zod::Literal::Str("icq"),
]);
pub static CALENDAR_HEATMAP_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("Upload"),
    crate::zod::Literal::Str("Taken"),
]);
pub static CAST_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "CastUpdate",
    fields: &[crate::zod::Field {
        name: "gCastEnabled",
        node: crate::zod::Node::Boolean,
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static CHANGE_PASSWORD_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ChangePasswordDto",
        fields: &[
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "newPassword",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(8u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "invalidateSessions",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: Some("false"),
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static CLUSTER_GROUP_REQUEST_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ClusterGroupRequestCreateDto",
        fields: &[crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static COLORSPACE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("srgb"),
    crate::zod::Literal::Str("p3"),
]);
pub static CREATE_ALBUM_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "CreateAlbumDto",
    fields: &[
        crate::zod::Field {
            name: "albumName",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumUsers",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&ALBUM_USER_CREATE_DTO),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "assetIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_create_album_dto),
});
pub static CREATE_LIBRARY_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "CreateLibraryDto",
        fields: &[
            crate::zod::Field {
                name: "ownerId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "importPaths",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::library_paths),
            },
            crate::zod::Field {
                name: "exclusionPatterns",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::library_paths),
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static CROP_PARAMETERS: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "CropParameters",
    fields: &[
        crate::zod::Field {
            name: "x",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "y",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "width",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "height",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static DATABASE_BACKUP_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DatabaseBackupDeleteDto",
        fields: &[crate::zod::Field {
            name: "backups",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static DATE_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "DateFilter",
    fields: &[
        crate::zod::Field {
            name: "eq",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ne",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "gt",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "gte",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lt",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lte",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_date_filter),
});
pub static DATE_FILTER_NULLABLE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DateFilterNullable",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "gt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "gte",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lte",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_date_filter_nullable),
    });
pub static DOWNLOAD_ARCHIVE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DownloadArchiveDto",
        fields: &[
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::CommaSplit(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "edited",
                node: crate::zod::Node::LooseBool,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "archiveName",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static DOWNLOAD_INFO_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DownloadInfoDto",
        fields: &[
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "archiveSize",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static DOWNLOAD_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "DownloadUpdate",
    fields: &[
        crate::zod::Field {
            name: "archiveSize",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "includeEmbeddedVideos",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static DUPLICATE_RESOLVE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DuplicateResolveDto",
        fields: &[crate::zod::Field {
            name: "groups",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&DUPLICATE_RESOLVE_GROUP_DTO),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static DUPLICATE_RESOLVE_GROUP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "DuplicateResolveGroupDto",
        fields: &[
            crate::zod::Field {
                name: "duplicateId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "keepAssetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashAssetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static EMAIL_NOTIFICATIONS_UPDATE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "EmailNotificationsUpdate",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumInvite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumUpdate",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static EMAIL_TEMPLATE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("test"),
    crate::zod::Literal::Str("welcome"),
    crate::zod::Literal::Str("reset-password"),
    crate::zod::Literal::Str("album-invite"),
    crate::zod::Literal::Str("album-update"),
]);
pub static ENUM_FILTER_ASSET_TYPE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "EnumFilterAssetType",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "in",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notIn",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_enum_filter_asset_type),
    });
pub static ENUM_FILTER_ASSET_VISIBILITY: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "EnumFilterAssetVisibility",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "in",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notIn",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_enum_filter_asset_visibility),
    });
pub static FACE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "FaceDto",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static FOLDERS_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "FoldersUpdate",
    fields: &[
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sidebarWeb",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static HLS_VIDEO_RESOLUTION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Int(480i64),
    crate::zod::Literal::Int(720i64),
    crate::zod::Literal::Int(1080i64),
    crate::zod::Literal::Int(1440i64),
    crate::zod::Literal::Int(2160i64),
]);
pub static ID_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "IdFilter",
    fields: &[
        crate::zod::Field {
            name: "eq",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ne",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_id_filter),
});
pub static ID_FILTER_NULLABLE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "IdFilterNullable",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_id_filter_nullable),
    });
pub static IDS_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "IdsFilter",
    fields: &[
        crate::zod::Field {
            name: "any",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "all",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "none",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_ids_filter),
});
pub static IMAGE_EFFORT: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("low"),
    crate::zod::Literal::Str("medium"),
    crate::zod::Literal::Str("high"),
    crate::zod::Literal::Str("max"),
]);
pub static IMAGE_FORMAT: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("jpeg"),
    crate::zod::Literal::Str("jxl"),
    crate::zod::Literal::Str("webp"),
]);
pub static INTEGRITY_REPORT: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("untracked_file"),
    crate::zod::Literal::Str("missing_file"),
    crate::zod::Literal::Str("checksum_mismatch"),
]);
pub static JOB_CREATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "JobCreateDto",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&MANUAL_JOB_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static LICENSE_KEY_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "LicenseKeyDto",
    fields: &[
        crate::zod::Field {
            name: "licenseKey",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "activationKey",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static LOG_LEVEL: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("verbose"),
    crate::zod::Literal::Str("debug"),
    crate::zod::Literal::Str("log"),
    crate::zod::Literal::Str("warn"),
    crate::zod::Literal::Str("error"),
    crate::zod::Literal::Str("fatal"),
]);
pub static LOGIN_CREDENTIAL_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "LoginCredentialDto",
        fields: &[
            crate::zod::Field {
                name: "email",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Email,
                    pattern: Some(&PATTERN_7),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_login_credential_dto),
    });
pub static MAINTENANCE_ACTION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("start"),
    crate::zod::Literal::Str("end"),
    crate::zod::Literal::Str("select_database_restore"),
    crate::zod::Literal::Str("restore_database"),
    crate::zod::Literal::Str("rollback"),
]);
pub static MAINTENANCE_LOGIN_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "MaintenanceLoginDto",
        fields: &[crate::zod::Field {
            name: "token",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static MANUAL_JOB_NAME: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("person-cleanup"),
    crate::zod::Literal::Str("tag-cleanup"),
    crate::zod::Literal::Str("user-cleanup"),
    crate::zod::Literal::Str("memory-cleanup"),
    crate::zod::Literal::Str("memory-create"),
    crate::zod::Literal::Str("backup-database"),
    crate::zod::Literal::Str("integrity-missing-files"),
    crate::zod::Literal::Str("integrity-untracked-files"),
    crate::zod::Literal::Str("integrity-checksum-mismatch"),
    crate::zod::Literal::Str("integrity-missing-files-refresh"),
    crate::zod::Literal::Str("integrity-untracked-files-refresh"),
    crate::zod::Literal::Str("integrity-checksum-mismatch-refresh"),
    crate::zod::Literal::Str("integrity-missing-files-delete-all"),
    crate::zod::Literal::Str("integrity-untracked-files-delete-all"),
    crate::zod::Literal::Str("integrity-checksum-mismatch-delete-all"),
]);
pub static MEMORIES_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "MemoriesUpdate",
    fields: &[
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "duration",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sidebarWeb",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static MEMORY_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "MemoryCreateDto",
        fields: &[
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&MEMORY_TYPE),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "data",
                node: crate::zod::Node::Ref(&MEMORY_DATA_DTO),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "memoryAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isSaved",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "seenAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "showAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "hideAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_memory_create_dto),
    });
pub static MEMORY_DATA_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "MemoryDataDto",
    fields: &[
        crate::zod::Field {
            name: "year",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1000f64),
                maximum: Some(9999f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personName",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static MEMORY_SEARCH_ORDER: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("asc"),
    crate::zod::Literal::Str("desc"),
    crate::zod::Literal::Str("random"),
]);
pub static MEMORY_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("on_this_day"),
    crate::zod::Literal::Str("birthday"),
]);
pub static MEMORY_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "MemoryUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "isSaved",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "seenAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "memoryAt",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_memory_update_dto),
    });
pub static MERGE_PERSON_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "MergePersonDto",
    fields: &[crate::zod::Field {
        name: "ids",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: None,
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static METADATA_SEARCH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "MetadataSearchDto",
        fields: &[
            crate::zod::Field {
                name: "libraryId",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isEncoded",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isMotion",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isOffline",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "city",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "country",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "make",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "model",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lensModel",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isNotInAlbum",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "personIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tagIds",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Array(
                    &crate::zod::ArrayNode {
                        items: crate::zod::Node::String(&crate::zod::StringNode {
                            format: crate::zod::StringFormat::Uuid,
                            pattern: Some(&PATTERN_0),
                            min_length: None,
                            max_length: None,
                            type_message: crate::zod::Message::Default,
                            format_message: crate::zod::Message::Default,
                        }),
                        min_items: None,
                        max_items: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rating",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(1f64),
                        maximum: Some(5f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withDeleted",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withExif",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "size",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(1000f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: Some("250"),
                check: None,
            },
            crate::zod::Field {
                name: "withStacked",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withPeople",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "filter",
                node: crate::zod::Node::Ref(&SEARCH_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "id",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "checksum",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "originalFileName",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "originalPath",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "previewPath",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "thumbnailPath",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "encodedVideoPath",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "order",
                node: crate::zod::Node::Ref(&ASSET_ORDER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "page",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "orderBy",
                node: crate::zod::Node::Ref(&SEARCH_ORDER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cursor",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_metadata_search_dto),
    });
pub static MIRROR_AXIS: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("horizontal"),
    crate::zod::Literal::Str("vertical"),
]);
pub static MIRROR_PARAMETERS: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "MirrorParameters",
        fields: &[crate::zod::Field {
            name: "axis",
            node: crate::zod::Node::Ref(&MIRROR_AXIS),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static NOTIFICATION_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "NotificationCreateDto",
        fields: &[
            crate::zod::Field {
                name: "level",
                node: crate::zod::Node::Ref(&NOTIFICATION_LEVEL),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&NOTIFICATION_TYPE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "title",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "data",
                node: crate::zod::Node::Record(&crate::zod::Node::Any),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "readAt",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static NOTIFICATION_DELETE_ALL_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "NotificationDeleteAllDto",
        fields: &[crate::zod::Field {
            name: "ids",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static NOTIFICATION_LEVEL: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("success"),
    crate::zod::Literal::Str("error"),
    crate::zod::Literal::Str("warning"),
    crate::zod::Literal::Str("info"),
]);
pub static NOTIFICATION_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("JobFailed"),
    crate::zod::Literal::Str("BackupFailed"),
    crate::zod::Literal::Str("SystemMessage"),
    crate::zod::Literal::Str("AlbumInvite"),
    crate::zod::Literal::Str("AlbumUpdate"),
    crate::zod::Literal::Str("ClusterGroupRequest"),
    crate::zod::Literal::Str("Custom"),
]);
pub static NOTIFICATION_UPDATE_ALL_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "NotificationUpdateAllDto",
        fields: &[
            crate::zod::Field {
                name: "ids",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "readAt",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static NOTIFICATION_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "NotificationUpdateDto",
        fields: &[crate::zod::Field {
            name: "readAt",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            })),
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static NUMBER_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "NumberFilter",
    fields: &[
        crate::zod::Field {
            name: "eq",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ne",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lt",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lte",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "gt",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "gte",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "in",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "notIn",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_number_filter),
});
pub static NUMBER_FILTER_NULLABLE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "NumberFilterNullable",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: false,
                        minimum: None,
                        maximum: None,
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: false,
                        minimum: None,
                        maximum: None,
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lt",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lte",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "gt",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "gte",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: false,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "in",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Number(&crate::zod::NumberNode {
                        integer: false,
                        minimum: None,
                        maximum: None,
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notIn",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Number(&crate::zod::NumberNode {
                        integer: false,
                        minimum: None,
                        maximum: None,
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_number_filter_nullable),
    });
pub static O_AUTH_BACKCHANNEL_LOGOUT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "OAuthBackchannelLogoutDto",
        fields: &[crate::zod::Field {
            name: "logout_token",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static O_AUTH_CALLBACK_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "OAuthCallbackDto",
        fields: &[
            crate::zod::Field {
                name: "url",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "codeVerifier",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static O_AUTH_CONFIG_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "OAuthConfigDto",
        fields: &[
            crate::zod::Field {
                name: "redirectUri",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "codeChallenge",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static O_AUTH_TOKEN_ENDPOINT_AUTH_METHOD: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("client_secret_post"),
    crate::zod::Literal::Str("client_secret_basic"),
]);
pub static ONBOARDING_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "OnboardingDto",
    fields: &[crate::zod::Field {
        name: "isOnboarded",
        node: crate::zod::Node::Boolean,
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static PARTNER_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PartnerCreateDto",
        fields: &[crate::zod::Field {
            name: "sharedWithId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PARTNER_DIRECTION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("shared-by"),
    crate::zod::Literal::Str("shared-with"),
]);
pub static PARTNER_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PartnerUpdateDto",
        fields: &[crate::zod::Field {
            name: "inTimeline",
            node: crate::zod::Node::Boolean,
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PASSKEY_AUTHENTICATION_FINISH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PasskeyAuthenticationFinishDto",
        fields: &[crate::zod::Field {
            name: "response",
            node: crate::zod::Node::Object(&crate::zod::ObjectNode {
                name: "",
                fields: &[
                    crate::zod::Field {
                        name: "id",
                        node: crate::zod::Node::String(&crate::zod::StringNode {
                            format: crate::zod::StringFormat::Base64Url,
                            pattern: Some(&PATTERN_5),
                            min_length: None,
                            max_length: None,
                            type_message: crate::zod::Message::Default,
                            format_message: crate::zod::Message::Default,
                        }),
                        optional: false,
                        default: None,
                        check: None,
                    },
                    crate::zod::Field {
                        name: "response",
                        node: crate::zod::Node::Object(&crate::zod::ObjectNode {
                            name: "",
                            fields: &[crate::zod::Field {
                                name: "userHandle",
                                node: crate::zod::Node::String(&crate::zod::StringNode {
                                    format: crate::zod::StringFormat::Base64Url,
                                    pattern: Some(&PATTERN_5),
                                    min_length: None,
                                    max_length: None,
                                    type_message: crate::zod::Message::Default,
                                    format_message: crate::zod::Message::Default,
                                }),
                                optional: true,
                                default: None,
                                check: None,
                            }],
                            unknown: crate::zod::Unknown::Keep(&crate::zod::Node::Any),
                            refine: None,
                        }),
                        optional: false,
                        default: None,
                        check: None,
                    },
                ],
                unknown: crate::zod::Unknown::Keep(&crate::zod::Node::Any),
                refine: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PASSKEY_REGISTRATION_FINISH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PasskeyRegistrationFinishDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "response",
                node: crate::zod::Node::Any,
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PASSKEY_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PasskeyUpdateDto",
        fields: &[crate::zod::Field {
            name: "name",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: Some(1u64),
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PEOPLE_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PeopleDeleteDto",
        fields: &[
            crate::zod::Field {
                name: "ids",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PEOPLE_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "PeopleUpdate",
    fields: &[
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sidebarWeb",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "minimumFaces",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updateStrategy",
            node: crate::zod::Node::Ref(&PERSON_UPDATE_STRATEGY),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static PEOPLE_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PeopleUpdateDto",
        fields: &[crate::zod::Field {
            name: "people",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&PEOPLE_UPDATE_ITEM),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PEOPLE_UPDATE_ITEM: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PeopleUpdateItem",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "birthDate",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Date,
                        pattern: Some(&PATTERN_8),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::birth_date),
            },
            crate::zod::Field {
                name: "isHidden",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "color",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: Some(&PATTERN_9),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "featureFaceAssetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_10),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "id",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_people_update_item),
    });
pub static PEOPLE_USERS_UPSERT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PeopleUsersUpsertDto",
        fields: &[
            crate::zod::Field {
                name: "personIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_10),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::unique_items),
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&PEOPLE_USERS_UPSERT_TYPE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "sharedWithIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_10),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: Some(crate::refine::fields::unique_items),
            },
            crate::zod::Field {
                name: "role",
                node: crate::zod::Node::Ref(&PERSON_USER_ROLE),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_people_users_upsert_dto),
    });
pub static PEOPLE_USERS_UPSERT_TYPE: crate::zod::Node =
    crate::zod::Node::Enum(&[crate::zod::Literal::Str("everyone")]);
pub static PERMISSION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("all"),
    crate::zod::Literal::Str("activity.create"),
    crate::zod::Literal::Str("activity.read"),
    crate::zod::Literal::Str("activity.update"),
    crate::zod::Literal::Str("activity.delete"),
    crate::zod::Literal::Str("activity.statistics"),
    crate::zod::Literal::Str("apiKey.create"),
    crate::zod::Literal::Str("apiKey.read"),
    crate::zod::Literal::Str("apiKey.update"),
    crate::zod::Literal::Str("apiKey.delete"),
    crate::zod::Literal::Str("apiKey.rotate"),
    crate::zod::Literal::Str("asset.read"),
    crate::zod::Literal::Str("asset.update"),
    crate::zod::Literal::Str("asset.delete"),
    crate::zod::Literal::Str("asset.statistics"),
    crate::zod::Literal::Str("asset.share"),
    crate::zod::Literal::Str("asset.view"),
    crate::zod::Literal::Str("asset.download"),
    crate::zod::Literal::Str("asset.upload"),
    crate::zod::Literal::Str("asset.copy"),
    crate::zod::Literal::Str("asset.derive"),
    crate::zod::Literal::Str("assetFile.read"),
    crate::zod::Literal::Str("assetFile.delete"),
    crate::zod::Literal::Str("assetFile.download"),
    crate::zod::Literal::Str("asset.edit.get"),
    crate::zod::Literal::Str("asset.edit.create"),
    crate::zod::Literal::Str("asset.edit.delete"),
    crate::zod::Literal::Str("album.create"),
    crate::zod::Literal::Str("album.read"),
    crate::zod::Literal::Str("album.update"),
    crate::zod::Literal::Str("album.delete"),
    crate::zod::Literal::Str("album.statistics"),
    crate::zod::Literal::Str("album.share"),
    crate::zod::Literal::Str("album.download"),
    crate::zod::Literal::Str("albumAsset.create"),
    crate::zod::Literal::Str("albumAsset.delete"),
    crate::zod::Literal::Str("albumUser.create"),
    crate::zod::Literal::Str("albumUser.update"),
    crate::zod::Literal::Str("albumUser.delete"),
    crate::zod::Literal::Str("auth.changePassword"),
    crate::zod::Literal::Str("authDevice.delete"),
    crate::zod::Literal::Str("archive.read"),
    crate::zod::Literal::Str("backup.list"),
    crate::zod::Literal::Str("backup.download"),
    crate::zod::Literal::Str("backup.upload"),
    crate::zod::Literal::Str("backup.delete"),
    crate::zod::Literal::Str("clusterGroup.read"),
    crate::zod::Literal::Str("clusterGroup.leave"),
    crate::zod::Literal::Str("clusterGroup.admin"),
    crate::zod::Literal::Str("clusterGroupRequest.create"),
    crate::zod::Literal::Str("clusterGroupRequest.read"),
    crate::zod::Literal::Str("clusterGroupRequest.delete"),
    crate::zod::Literal::Str("adminConfig.read"),
    crate::zod::Literal::Str("adminConfig.update"),
    crate::zod::Literal::Str("userConfig.read"),
    crate::zod::Literal::Str("duplicate.read"),
    crate::zod::Literal::Str("duplicate.delete"),
    crate::zod::Literal::Str("face.create"),
    crate::zod::Literal::Str("face.read"),
    crate::zod::Literal::Str("face.update"),
    crate::zod::Literal::Str("face.delete"),
    crate::zod::Literal::Str("folder.read"),
    crate::zod::Literal::Str("job.create"),
    crate::zod::Literal::Str("job.read"),
    crate::zod::Literal::Str("library.create"),
    crate::zod::Literal::Str("library.read"),
    crate::zod::Literal::Str("library.update"),
    crate::zod::Literal::Str("library.delete"),
    crate::zod::Literal::Str("library.statistics"),
    crate::zod::Literal::Str("timeline.read"),
    crate::zod::Literal::Str("timeline.download"),
    crate::zod::Literal::Str("maintenance"),
    crate::zod::Literal::Str("map.read"),
    crate::zod::Literal::Str("map.search"),
    crate::zod::Literal::Str("memory.create"),
    crate::zod::Literal::Str("memory.read"),
    crate::zod::Literal::Str("memory.update"),
    crate::zod::Literal::Str("memory.delete"),
    crate::zod::Literal::Str("memory.statistics"),
    crate::zod::Literal::Str("memoryAsset.create"),
    crate::zod::Literal::Str("memoryAsset.delete"),
    crate::zod::Literal::Str("notification.create"),
    crate::zod::Literal::Str("notification.read"),
    crate::zod::Literal::Str("notification.update"),
    crate::zod::Literal::Str("notification.delete"),
    crate::zod::Literal::Str("partner.create"),
    crate::zod::Literal::Str("partner.read"),
    crate::zod::Literal::Str("partner.update"),
    crate::zod::Literal::Str("partner.delete"),
    crate::zod::Literal::Str("passkey.read"),
    crate::zod::Literal::Str("passkey.update"),
    crate::zod::Literal::Str("passkey.delete"),
    crate::zod::Literal::Str("person.create"),
    crate::zod::Literal::Str("person.read"),
    crate::zod::Literal::Str("person.update"),
    crate::zod::Literal::Str("person.delete"),
    crate::zod::Literal::Str("person.statistics"),
    crate::zod::Literal::Str("person.merge"),
    crate::zod::Literal::Str("person.reassign"),
    crate::zod::Literal::Str("pinCode.create"),
    crate::zod::Literal::Str("pinCode.update"),
    crate::zod::Literal::Str("pinCode.delete"),
    crate::zod::Literal::Str("plugin.create"),
    crate::zod::Literal::Str("plugin.read"),
    crate::zod::Literal::Str("plugin.update"),
    crate::zod::Literal::Str("plugin.delete"),
    crate::zod::Literal::Str("server.about"),
    crate::zod::Literal::Str("server.apkLinks"),
    crate::zod::Literal::Str("server.storage"),
    crate::zod::Literal::Str("server.statistics"),
    crate::zod::Literal::Str("server.versionCheck"),
    crate::zod::Literal::Str("serverLicense.read"),
    crate::zod::Literal::Str("serverLicense.update"),
    crate::zod::Literal::Str("serverLicense.delete"),
    crate::zod::Literal::Str("session.create"),
    crate::zod::Literal::Str("session.read"),
    crate::zod::Literal::Str("session.update"),
    crate::zod::Literal::Str("session.delete"),
    crate::zod::Literal::Str("session.lock"),
    crate::zod::Literal::Str("sharedLink.create"),
    crate::zod::Literal::Str("sharedLink.read"),
    crate::zod::Literal::Str("sharedLink.update"),
    crate::zod::Literal::Str("sharedLink.delete"),
    crate::zod::Literal::Str("stack.create"),
    crate::zod::Literal::Str("stack.read"),
    crate::zod::Literal::Str("stack.update"),
    crate::zod::Literal::Str("stack.delete"),
    crate::zod::Literal::Str("sync.stream"),
    crate::zod::Literal::Str("syncCheckpoint.read"),
    crate::zod::Literal::Str("syncCheckpoint.update"),
    crate::zod::Literal::Str("syncCheckpoint.delete"),
    crate::zod::Literal::Str("systemConfig.read"),
    crate::zod::Literal::Str("systemConfig.update"),
    crate::zod::Literal::Str("systemMetadata.read"),
    crate::zod::Literal::Str("systemMetadata.update"),
    crate::zod::Literal::Str("tag.create"),
    crate::zod::Literal::Str("tag.read"),
    crate::zod::Literal::Str("tag.update"),
    crate::zod::Literal::Str("tag.delete"),
    crate::zod::Literal::Str("tag.asset"),
    crate::zod::Literal::Str("user.read"),
    crate::zod::Literal::Str("user.update"),
    crate::zod::Literal::Str("userLicense.create"),
    crate::zod::Literal::Str("userLicense.read"),
    crate::zod::Literal::Str("userLicense.update"),
    crate::zod::Literal::Str("userLicense.delete"),
    crate::zod::Literal::Str("userOnboarding.read"),
    crate::zod::Literal::Str("userOnboarding.update"),
    crate::zod::Literal::Str("userOnboarding.delete"),
    crate::zod::Literal::Str("userPreference.read"),
    crate::zod::Literal::Str("userPreference.update"),
    crate::zod::Literal::Str("userProfileImage.create"),
    crate::zod::Literal::Str("userProfileImage.read"),
    crate::zod::Literal::Str("userProfileImage.update"),
    crate::zod::Literal::Str("userProfileImage.delete"),
    crate::zod::Literal::Str("queue.read"),
    crate::zod::Literal::Str("queue.update"),
    crate::zod::Literal::Str("queueJob.create"),
    crate::zod::Literal::Str("queueJob.read"),
    crate::zod::Literal::Str("queueJob.update"),
    crate::zod::Literal::Str("queueJob.delete"),
    crate::zod::Literal::Str("workflow.create"),
    crate::zod::Literal::Str("workflow.read"),
    crate::zod::Literal::Str("workflow.update"),
    crate::zod::Literal::Str("workflow.delete"),
    crate::zod::Literal::Str("workflow.logs"),
    crate::zod::Literal::Str("adminUser.create"),
    crate::zod::Literal::Str("adminUser.read"),
    crate::zod::Literal::Str("adminUser.update"),
    crate::zod::Literal::Str("adminUser.delete"),
    crate::zod::Literal::Str("adminSession.read"),
    crate::zod::Literal::Str("adminAuth.unlinkAll"),
]);
pub static PERSON_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PersonCreateDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "birthDate",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Date,
                        pattern: Some(&PATTERN_8),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::birth_date),
            },
            crate::zod::Field {
                name: "isHidden",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "color",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: Some(&PATTERN_9),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_person_create_dto),
    });
pub static PERSON_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PersonDeleteDto",
        fields: &[crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PERSON_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PersonUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "birthDate",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Date,
                        pattern: Some(&PATTERN_8),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::birth_date),
            },
            crate::zod::Field {
                name: "isHidden",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "color",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: Some(&PATTERN_9),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "featureFaceAssetId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "userId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_10),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_person_update_dto),
    });
pub static PERSON_UPDATE_STRATEGY: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("self"),
    crate::zod::Literal::Str("everyone"),
]);
pub static PERSON_USER_ROLE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("read"),
    crate::zod::Literal::Str("write"),
    crate::zod::Literal::Str("admin"),
]);
pub static PERSON_USERS_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Array(&crate::zod::ArrayNode {
        items: crate::zod::Node::Object(&crate::zod::ObjectNode {
            name: "",
            fields: &[
                crate::zod::Field {
                    name: "personId",
                    node: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_10),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    optional: false,
                    default: None,
                    check: None,
                },
                crate::zod::Field {
                    name: "sharedById",
                    node: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_10),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    optional: true,
                    default: None,
                    check: None,
                },
                crate::zod::Field {
                    name: "sharedWithId",
                    node: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_10),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    optional: false,
                    default: None,
                    check: None,
                },
            ],
            unknown: crate::zod::Unknown::Strip,
            refine: None,
        }),
        min_items: None,
        max_items: None,
    });
pub static PIN_CODE_CHANGE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PinCodeChangeDto",
        fields: &[
            crate::zod::Field {
                name: "pinCode",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: Some(&PATTERN_11),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "newPinCode",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: Some(&PATTERN_11),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PIN_CODE_RESET_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PinCodeResetDto",
        fields: &[
            crate::zod::Field {
                name: "pinCode",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: Some(&PATTERN_11),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PIN_CODE_SETUP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "PinCodeSetupDto",
        fields: &[crate::zod::Field {
            name: "pinCode",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_11),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static PURCHASE_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "PurchaseUpdate",
    fields: &[
        crate::zod::Field {
            name: "showSupportBadge",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hideBuyButtonUntil",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static QUEUE_COMMAND: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("start"),
    crate::zod::Literal::Str("pause"),
    crate::zod::Literal::Str("resume"),
    crate::zod::Literal::Str("empty"),
    crate::zod::Literal::Str("clear-failed"),
]);
pub static QUEUE_COMMAND_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "QueueCommandDto",
        fields: &[
            crate::zod::Field {
                name: "command",
                node: crate::zod::Node::Ref(&QUEUE_COMMAND),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "force",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static QUEUE_DELETE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "QueueDeleteDto",
    fields: &[crate::zod::Field {
        name: "failed",
        node: crate::zod::Node::Boolean,
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static QUEUE_JOB_STATUS: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("active"),
    crate::zod::Literal::Str("failed"),
    crate::zod::Literal::Str("completed"),
    crate::zod::Literal::Str("delayed"),
    crate::zod::Literal::Str("waiting"),
]);
pub static QUEUE_NAME: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("thumbnailGeneration"),
    crate::zod::Literal::Str("metadataExtraction"),
    crate::zod::Literal::Str("videoConversion"),
    crate::zod::Literal::Str("faceDetection"),
    crate::zod::Literal::Str("facialRecognition"),
    crate::zod::Literal::Str("smartSearch"),
    crate::zod::Literal::Str("duplicateDetection"),
    crate::zod::Literal::Str("backgroundTask"),
    crate::zod::Literal::Str("storageTemplateMigration"),
    crate::zod::Literal::Str("migration"),
    crate::zod::Literal::Str("search"),
    crate::zod::Literal::Str("sidecar"),
    crate::zod::Literal::Str("library"),
    crate::zod::Literal::Str("notifications"),
    crate::zod::Literal::Str("backupDatabase"),
    crate::zod::Literal::Str("ocr"),
    crate::zod::Literal::Str("workflow"),
    crate::zod::Literal::Str("integrityCheck"),
    crate::zod::Literal::Str("editor"),
]);
pub static QUEUE_UPDATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "QueueUpdateDto",
    fields: &[crate::zod::Field {
        name: "isPaused",
        node: crate::zod::Node::Boolean,
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static RANDOM_SEARCH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "RandomSearchDto",
        fields: &[
            crate::zod::Field {
                name: "libraryId",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isEncoded",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isMotion",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isOffline",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "city",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "country",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "make",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "model",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lensModel",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isNotInAlbum",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "personIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tagIds",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Array(
                    &crate::zod::ArrayNode {
                        items: crate::zod::Node::String(&crate::zod::StringNode {
                            format: crate::zod::StringFormat::Uuid,
                            pattern: Some(&PATTERN_0),
                            min_length: None,
                            max_length: None,
                            type_message: crate::zod::Message::Default,
                            format_message: crate::zod::Message::Default,
                        }),
                        min_items: None,
                        max_items: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rating",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(1f64),
                        maximum: Some(5f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withDeleted",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withExif",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "size",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(1000f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: Some("250"),
                check: None,
            },
            crate::zod::Field {
                name: "withStacked",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "withPeople",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "filter",
                node: crate::zod::Node::Ref(&SEARCH_FILTER),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_random_search_dto),
    });
pub static RATINGS_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "RatingsUpdate",
    fields: &[crate::zod::Field {
        name: "enabled",
        node: crate::zod::Node::Boolean,
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static REACTION_LEVEL: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("album"),
    crate::zod::Literal::Str("asset"),
]);
pub static REACTION_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("comment"),
    crate::zod::Literal::Str("like"),
]);
pub static RECENTLY_ADDED_UPDATE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "RecentlyAddedUpdate",
        fields: &[crate::zod::Field {
            name: "sidebarWeb",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static RELEASE_CHANNEL: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("stable"),
    crate::zod::Literal::Str("releaseCandidate"),
]);
pub static ROTATE_PARAMETERS: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "RotateParameters",
        fields: &[crate::zod::Field {
            name: "angle",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(270f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: Some(crate::refine::fields::rotate_angle),
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SEARCH_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SearchFilter",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::Ref(&ID_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "libraryId",
            node: crate::zod::Node::Ref(&ID_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&ENUM_FILTER_ASSET_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&ENUM_FILTER_ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isMotion",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isOffline",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isEncoded",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hasAlbums",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hasPeople",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hasTags",
            node: crate::zod::Node::Ref(&BOOL_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "city",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "state",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "country",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "make",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "model",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lensModel",
            node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "originalFileName",
            node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "originalPath",
            node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ocr",
            node: crate::zod::Node::Ref(&STRING_SIMILARITY_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "rating",
            node: crate::zod::Node::Ref(&NUMBER_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "fileSizeInBytes",
            node: crate::zod::Node::Ref(&NUMBER_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "takenAt",
            node: crate::zod::Node::Ref(&DATE_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "createdAt",
            node: crate::zod::Node::Ref(&DATE_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updatedAt",
            node: crate::zod::Node::Ref(&DATE_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trashedAt",
            node: crate::zod::Node::Ref(&DATE_FILTER_NULLABLE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personIds",
            node: crate::zod::Node::Ref(&IDS_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "tagIds",
            node: crate::zod::Node::Ref(&IDS_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumIds",
            node: crate::zod::Node::Ref(&IDS_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "checksum",
            node: crate::zod::Node::Ref(&STRING_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "encodedVideoPath",
            node: crate::zod::Node::Ref(&STRING_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "or",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&SEARCH_FILTER_BRANCH),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Reject,
    refine: None,
});
pub static SEARCH_FILTER_BRANCH: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SearchFilterBranch",
        fields: &[
            crate::zod::Field {
                name: "id",
                node: crate::zod::Node::Ref(&ID_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "libraryId",
                node: crate::zod::Node::Ref(&ID_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&ENUM_FILTER_ASSET_TYPE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ENUM_FILTER_ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isMotion",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isOffline",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isEncoded",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "hasAlbums",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "hasPeople",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "hasTags",
                node: crate::zod::Node::Ref(&BOOL_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "city",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "country",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "make",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "model",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lensModel",
                node: crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "originalFileName",
                node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "originalPath",
                node: crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::Ref(&STRING_SIMILARITY_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rating",
                node: crate::zod::Node::Ref(&NUMBER_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "fileSizeInBytes",
                node: crate::zod::Node::Ref(&NUMBER_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenAt",
                node: crate::zod::Node::Ref(&DATE_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdAt",
                node: crate::zod::Node::Ref(&DATE_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedAt",
                node: crate::zod::Node::Ref(&DATE_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedAt",
                node: crate::zod::Node::Ref(&DATE_FILTER_NULLABLE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "personIds",
                node: crate::zod::Node::Ref(&IDS_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tagIds",
                node: crate::zod::Node::Ref(&IDS_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumIds",
                node: crate::zod::Node::Ref(&IDS_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "checksum",
                node: crate::zod::Node::Ref(&STRING_FILTER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "encodedVideoPath",
                node: crate::zod::Node::Ref(&STRING_FILTER),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Reject,
        refine: Some(crate::generated::bodies::refine_search_filter_branch),
    });
pub static SEARCH_ORDER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SearchOrder",
    fields: &[
        crate::zod::Field {
            name: "field",
            node: crate::zod::Node::Ref(&SEARCH_ORDER_FIELD),
            optional: true,
            default: Some("\"fileCreatedAt\""),
            check: None,
        },
        crate::zod::Field {
            name: "direction",
            node: crate::zod::Node::Ref(&ASSET_ORDER),
            optional: true,
            default: Some("\"desc\""),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static SEARCH_ORDER_FIELD: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("fileCreatedAt"),
    crate::zod::Literal::Str("localDateTime"),
    crate::zod::Literal::Str("fileSizeInBytes"),
    crate::zod::Literal::Str("rating"),
]);
pub static SEARCH_SUGGESTION_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("country"),
    crate::zod::Literal::Str("state"),
    crate::zod::Literal::Str("city"),
    crate::zod::Literal::Str("camera-make"),
    crate::zod::Literal::Str("camera-model"),
    crate::zod::Literal::Str("camera-lens-model"),
]);
pub static SESSION_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SessionCreateDto",
        fields: &[
            crate::zod::Field {
                name: "duration",
                node: crate::zod::Node::Number(&crate::zod::NumberNode {
                    integer: true,
                    minimum: Some(1f64),
                    maximum: Some(9007199254740991f64),
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "deviceType",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "deviceOS",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_session_create_dto),
    });
pub static SESSION_UNLOCK_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SessionUnlockDto",
        fields: &[
            crate::zod::Field {
                name: "pinCode",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: Some(&PATTERN_11),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SESSION_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SessionUpdateDto",
        fields: &[crate::zod::Field {
            name: "isPendingSyncReset",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SET_MAINTENANCE_MODE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SetMaintenanceModeDto",
        fields: &[
            crate::zod::Field {
                name: "action",
                node: crate::zod::Node::Ref(&MAINTENANCE_ACTION),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "restoreBackupFilename",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rollbackRepositoryId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rollbackSnapshotId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_set_maintenance_mode_dto),
    });
pub static SHARED_LINK_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SharedLinkCreateDto",
        fields: &[
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&SHARED_LINK_TYPE),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumId",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "slug",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "expiresAt",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "allowUpload",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: Some("false"),
                check: None,
            },
            crate::zod::Field {
                name: "allowDownload",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: Some("true"),
                check: None,
            },
            crate::zod::Field {
                name: "showMetadata",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: Some("true"),
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_shared_link_create_dto),
    });
pub static SHARED_LINK_EDIT_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SharedLinkEditDto",
        fields: &[
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "slug",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "expiresAt",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::DateTime,
                        pattern: Some(&PATTERN_3),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                        format_message: crate::zod::Message::Typeof(
                            "Invalid input: expected ISO 8601 datetime string, received ",
                        ),
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "allowUpload",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "allowDownload",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "showMetadata",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_shared_link_edit_dto),
    });
pub static SHARED_LINK_LOGIN_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SharedLinkLoginDto",
        fields: &[crate::zod::Field {
            name: "password",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: Some(1u64),
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SHARED_LINK_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("ALBUM"),
    crate::zod::Literal::Str("INDIVIDUAL"),
]);
pub static SHARED_LINKS_UPDATE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SharedLinksUpdate",
        fields: &[
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "sidebarWeb",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SHARING_DIRECTION: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("shared-by"),
    crate::zod::Literal::Str("shared-with"),
]);
pub static SIGN_UP_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SignUpDto",
    fields: &[
        crate::zod::Field {
            name: "email",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Email,
                pattern: Some(&PATTERN_7),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected email, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected email, received ",
                ),
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "password",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: Some(1u64),
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_sign_up_dto),
});
pub static SMART_SEARCH_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SmartSearchDto",
    fields: &[
        crate::zod::Field {
            name: "libraryId",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isEncoded",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isMotion",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isOffline",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "createdBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "createdAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updatedBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updatedAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trashedBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trashedAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "takenBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "takenAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "city",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "state",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "country",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "make",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "model",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lensModel",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isNotInAlbum",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "tagIds",
            node: crate::zod::Node::Nullable(&crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "rating",
            node: crate::zod::Node::Nullable(&crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(5f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ocr",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withDeleted",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withExif",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(1000f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("100"),
            check: None,
        },
        crate::zod::Field {
            name: "query",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "queryAssetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "language",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "page",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "filter",
            node: crate::zod::Node::Ref(&SEARCH_FILTER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "cursor",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: Some(1u64),
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_smart_search_dto),
});
pub static STACK_CREATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "StackCreateDto",
    fields: &[crate::zod::Field {
        name: "assetIds",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: Some(2u64),
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static STACK_UPDATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "StackUpdateDto",
    fields: &[crate::zod::Field {
        name: "primaryAssetId",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static STATISTICS_SEARCH_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "StatisticsSearchDto",
        fields: &[
            crate::zod::Field {
                name: "libraryId",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "type",
                node: crate::zod::Node::Ref(&ASSET_TYPE_ENUM),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isEncoded",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isFavorite",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isMotion",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isOffline",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "visibility",
                node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "createdAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "updatedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "trashedAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenBefore",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "takenAfter",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::DateTime,
                    pattern: Some(&PATTERN_3),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected ISO 8601 datetime string, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "city",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "state",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "country",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "make",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "model",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "lensModel",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isNotInAlbum",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "personIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tagIds",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Array(
                    &crate::zod::ArrayNode {
                        items: crate::zod::Node::String(&crate::zod::StringNode {
                            format: crate::zod::StringFormat::Uuid,
                            pattern: Some(&PATTERN_0),
                            min_length: None,
                            max_length: None,
                            type_message: crate::zod::Message::Default,
                            format_message: crate::zod::Message::Default,
                        }),
                        min_items: None,
                        max_items: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "albumIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "rating",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(1f64),
                        maximum: Some(5f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ocr",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "filter",
                node: crate::zod::Node::Ref(&SEARCH_FILTER),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_statistics_search_dto),
    });
pub static STORAGE_TEMPLATE_PREVIEW_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "StorageTemplatePreviewDto",
        fields: &[crate::zod::Field {
            name: "template",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static STRING_FILTER: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "StringFilter",
    fields: &[
        crate::zod::Field {
            name: "eq",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ne",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "in",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "notIn",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_string_filter),
});
pub static STRING_FILTER_NULLABLE: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "StringFilterNullable",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "in",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notIn",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_string_filter_nullable),
    });
pub static STRING_PATTERN_FILTER: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "StringPatternFilter",
        fields: &[
            crate::zod::Field {
                name: "eq",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ne",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "in",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notIn",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: Some(1u64),
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "like",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notLike",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "startsWith",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "endsWith",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_string_pattern_filter),
    });
pub static STRING_SIMILARITY_FILTER: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "StringSimilarityFilter",
        fields: &[crate::zod::Field {
            name: "matches",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: Some(1u64),
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SYNC_ACK_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "SyncAckDeleteDto",
        fields: &[crate::zod::Field {
            name: "types",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&SYNC_ENTITY_TYPE),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SYNC_ACK_SET_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SyncAckSetDto",
    fields: &[crate::zod::Field {
        name: "acks",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: None,
            max_items: Some(1000u64),
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static SYNC_ENTITY_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("AuthUserV1"),
    crate::zod::Literal::Str("AuthUserV2"),
    crate::zod::Literal::Str("UserV1"),
    crate::zod::Literal::Str("UserDeleteV1"),
    crate::zod::Literal::Str("AssetV1"),
    crate::zod::Literal::Str("AssetV2"),
    crate::zod::Literal::Str("AssetDeleteV1"),
    crate::zod::Literal::Str("AssetExifV1"),
    crate::zod::Literal::Str("AssetEditV1"),
    crate::zod::Literal::Str("AssetEditDeleteV1"),
    crate::zod::Literal::Str("AssetMetadataV1"),
    crate::zod::Literal::Str("AssetMetadataDeleteV1"),
    crate::zod::Literal::Str("AssetOcrV1"),
    crate::zod::Literal::Str("AssetOcrDeleteV1"),
    crate::zod::Literal::Str("PartnerV1"),
    crate::zod::Literal::Str("PartnerDeleteV1"),
    crate::zod::Literal::Str("PartnerAssetV1"),
    crate::zod::Literal::Str("PartnerAssetV2"),
    crate::zod::Literal::Str("PartnerAssetBackfillV1"),
    crate::zod::Literal::Str("PartnerAssetBackfillV2"),
    crate::zod::Literal::Str("PartnerAssetDeleteV1"),
    crate::zod::Literal::Str("PartnerAssetExifV1"),
    crate::zod::Literal::Str("PartnerAssetExifBackfillV1"),
    crate::zod::Literal::Str("PartnerStackBackfillV1"),
    crate::zod::Literal::Str("PartnerStackDeleteV1"),
    crate::zod::Literal::Str("PartnerStackV1"),
    crate::zod::Literal::Str("AlbumV1"),
    crate::zod::Literal::Str("AlbumV2"),
    crate::zod::Literal::Str("AlbumV3"),
    crate::zod::Literal::Str("AlbumDeleteV1"),
    crate::zod::Literal::Str("AlbumUserV1"),
    crate::zod::Literal::Str("AlbumUserBackfillV1"),
    crate::zod::Literal::Str("AlbumUserDeleteV1"),
    crate::zod::Literal::Str("AlbumAssetCreateV1"),
    crate::zod::Literal::Str("AlbumAssetCreateV2"),
    crate::zod::Literal::Str("AlbumAssetUpdateV1"),
    crate::zod::Literal::Str("AlbumAssetUpdateV2"),
    crate::zod::Literal::Str("AlbumAssetBackfillV1"),
    crate::zod::Literal::Str("AlbumAssetBackfillV2"),
    crate::zod::Literal::Str("AlbumAssetExifCreateV1"),
    crate::zod::Literal::Str("AlbumAssetExifUpdateV1"),
    crate::zod::Literal::Str("AlbumAssetExifBackfillV1"),
    crate::zod::Literal::Str("AlbumToAssetV1"),
    crate::zod::Literal::Str("AlbumToAssetDeleteV1"),
    crate::zod::Literal::Str("AlbumToAssetBackfillV1"),
    crate::zod::Literal::Str("MemoryV1"),
    crate::zod::Literal::Str("MemoryV2"),
    crate::zod::Literal::Str("MemoryDeleteV1"),
    crate::zod::Literal::Str("MemoryToAssetV1"),
    crate::zod::Literal::Str("MemoryToAssetV2"),
    crate::zod::Literal::Str("MemoryToAssetDeleteV1"),
    crate::zod::Literal::Str("StackV1"),
    crate::zod::Literal::Str("StackDeleteV1"),
    crate::zod::Literal::Str("PersonV1"),
    crate::zod::Literal::Str("PersonDeleteV1"),
    crate::zod::Literal::Str("AssetFaceV1"),
    crate::zod::Literal::Str("AssetFaceV2"),
    crate::zod::Literal::Str("AssetFaceV3"),
    crate::zod::Literal::Str("AssetFaceDeleteV1"),
    crate::zod::Literal::Str("UserMetadataV1"),
    crate::zod::Literal::Str("UserMetadataDeleteV1"),
    crate::zod::Literal::Str("SyncAckV1"),
    crate::zod::Literal::Str("SyncResetV1"),
    crate::zod::Literal::Str("SyncCompleteV1"),
    crate::zod::Literal::Str("SyncPendingResetV1"),
]);
pub static SYNC_REQUEST_TYPE: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("AlbumsV2"),
    crate::zod::Literal::Str("AlbumsV3"),
    crate::zod::Literal::Str("AlbumUsersV1"),
    crate::zod::Literal::Str("AlbumToAssetsV1"),
    crate::zod::Literal::Str("AlbumAssetsV2"),
    crate::zod::Literal::Str("AlbumAssetExifsV1"),
    crate::zod::Literal::Str("AssetsV2"),
    crate::zod::Literal::Str("AssetExifsV1"),
    crate::zod::Literal::Str("AssetEditsV1"),
    crate::zod::Literal::Str("AssetMetadataV1"),
    crate::zod::Literal::Str("AssetOcrV1"),
    crate::zod::Literal::Str("AuthUsersV1"),
    crate::zod::Literal::Str("AuthUsersV2"),
    crate::zod::Literal::Str("MemoriesV1"),
    crate::zod::Literal::Str("MemoriesV2"),
    crate::zod::Literal::Str("MemoryToAssetsV1"),
    crate::zod::Literal::Str("MemoryToAssetsV2"),
    crate::zod::Literal::Str("PartnersV1"),
    crate::zod::Literal::Str("PartnerAssetsV2"),
    crate::zod::Literal::Str("PartnerAssetExifsV1"),
    crate::zod::Literal::Str("PartnerStacksV1"),
    crate::zod::Literal::Str("StacksV1"),
    crate::zod::Literal::Str("UsersV1"),
    crate::zod::Literal::Str("PeopleV1"),
    crate::zod::Literal::Str("AssetFacesV2"),
    crate::zod::Literal::Str("AssetFacesV3"),
    crate::zod::Literal::Str("UserMetadataV1"),
    crate::zod::Literal::Str("PendingResetV1"),
]);
pub static SYNC_STREAM_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "SyncStreamDto",
    fields: &[
        crate::zod::Field {
            name: "types",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::Ref(&SYNC_REQUEST_TYPE),
                min_items: None,
                max_items: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "reset",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static TAG_BULK_ASSETS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "TagBulkAssetsDto",
        fields: &[
            crate::zod::Field {
                name: "tagIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "assetIds",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::Uuid,
                        pattern: Some(&PATTERN_0),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: None,
                }),
                optional: false,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static TAG_CREATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "TagCreateDto",
    fields: &[
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_12),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Fixed(
                    "Tag name cannot contain slash characters (\"/\")",
                ),
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "parentId",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "color",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_9),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_tag_create_dto),
});
pub static TAG_UPDATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "TagUpdateDto",
    fields: &[
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_12),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Fixed(
                    "Tag name cannot contain slash characters (\"/\")",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "color",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_9),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_tag_update_dto),
});
pub static TAG_UPSERT_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "TagUpsertDto",
    fields: &[crate::zod::Field {
        name: "tags",
        node: crate::zod::Node::Array(&crate::zod::ArrayNode {
            items: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            min_items: None,
            max_items: None,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static TAGS_FOR_ASSETS_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "TagsForAssetsDto",
        fields: &[crate::zod::Field {
            name: "assetIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: Some(1u64),
                max_items: Some(10000u64),
            }),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static TAGS_UPDATE: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "TagsUpdate",
    fields: &[
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sidebarWeb",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static TEMPLATE_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "TemplateDto",
    fields: &[crate::zod::Field {
        name: "template",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::None,
            pattern: None,
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
});
pub static TONE_MAPPING: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("hable"),
    crate::zod::Literal::Str("mobius"),
    crate::zod::Literal::Str("reinhard"),
    crate::zod::Literal::Str("disabled"),
]);
pub static TRANSCODE_HW_ACCEL: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("nvenc"),
    crate::zod::Literal::Str("qsv"),
    crate::zod::Literal::Str("vaapi"),
    crate::zod::Literal::Str("rkmpp"),
    crate::zod::Literal::Str("disabled"),
]);
pub static TRANSCODE_POLICY: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("all"),
    crate::zod::Literal::Str("optimal"),
    crate::zod::Literal::Str("bitrate"),
    crate::zod::Literal::Str("required"),
    crate::zod::Literal::Str("disabled"),
]);
pub static UPDATE_ALBUM_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "UpdateAlbumDto",
    fields: &[
        crate::zod::Field {
            name: "albumName",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumThumbnailAssetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isActivityEnabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isPinned",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "order",
            node: crate::zod::Node::Ref(&ASSET_ORDER),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_update_album_dto),
});
pub static UPDATE_ALBUM_USER_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UpdateAlbumUserDto",
        fields: &[crate::zod::Field {
            name: "role",
            node: crate::zod::Node::Ref(&ALBUM_USER_ROLE),
            optional: false,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static UPDATE_ASSET_DTO: crate::zod::Node = crate::zod::Node::Object(&crate::zod::ObjectNode {
    name: "UpdateAssetDto",
    fields: &[
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "dateTimeOriginal",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "latitude",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: Some(-90f64),
                maximum: Some(90f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "longitude",
            node: crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: false,
                minimum: Some(-180f64),
                maximum: Some(180f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "rating",
            node: crate::zod::Node::Nullable(&crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(-1f64),
                maximum: Some(5f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            })),
            optional: true,
            default: None,
            check: Some(crate::refine::fields::rating),
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "livePhotoVideoId",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: Some(crate::generated::bodies::refine_update_asset_dto),
});
pub static UPDATE_LIBRARY_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UpdateLibraryDto",
        fields: &[
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "importPaths",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::library_paths),
            },
            crate::zod::Field {
                name: "exclusionPatterns",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: Some(crate::refine::fields::library_paths),
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static USER_ADMIN_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UserAdminCreateDto",
        fields: &[
            crate::zod::Field {
                name: "email",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Email,
                    pattern: Some(&PATTERN_7),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "avatarColor",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Ref(&USER_AVATAR_COLOR)),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "pinCode",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: Some(&PATTERN_11),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "storageLabel",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "quotaSizeInBytes",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(0f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "shouldChangePassword",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "notify",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isAdmin",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_user_admin_create_dto),
    });
pub static USER_ADMIN_DELETE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UserAdminDeleteDto",
        fields: &[crate::zod::Field {
            name: "force",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        }],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static USER_ADMIN_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UserAdminUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "email",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Email,
                    pattern: Some(&PATTERN_7),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "password",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: Some(1u64),
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "pinCode",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: Some(&PATTERN_11),
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "avatarColor",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Ref(&USER_AVATAR_COLOR)),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "storageLabel",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "shouldChangePassword",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "quotaSizeInBytes",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Number(
                    &crate::zod::NumberNode {
                        integer: true,
                        minimum: Some(0f64),
                        maximum: Some(9007199254740991f64),
                        exclusive_minimum: None,
                        exclusive_maximum: None,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "isAdmin",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_user_admin_update_dto),
    });
pub static USER_AVATAR_COLOR: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("primary"),
    crate::zod::Literal::Str("pink"),
    crate::zod::Literal::Str("red"),
    crate::zod::Literal::Str("yellow"),
    crate::zod::Literal::Str("blue"),
    crate::zod::Literal::Str("green"),
    crate::zod::Literal::Str("purple"),
    crate::zod::Literal::Str("orange"),
    crate::zod::Literal::Str("gray"),
    crate::zod::Literal::Str("amber"),
]);
pub static USER_PREFERENCES_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UserPreferencesUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "albums",
                node: crate::zod::Node::Ref(&ALBUMS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "avatar",
                node: crate::zod::Node::Ref(&AVATAR_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "cast",
                node: crate::zod::Node::Ref(&CAST_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "download",
                node: crate::zod::Node::Ref(&DOWNLOAD_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "emailNotifications",
                node: crate::zod::Node::Ref(&EMAIL_NOTIFICATIONS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "appriseNotifications",
                node: crate::zod::Node::Ref(&APPRISE_NOTIFICATIONS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "folders",
                node: crate::zod::Node::Ref(&FOLDERS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "memories",
                node: crate::zod::Node::Ref(&MEMORIES_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "people",
                node: crate::zod::Node::Ref(&PEOPLE_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "purchase",
                node: crate::zod::Node::Ref(&PURCHASE_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "ratings",
                node: crate::zod::Node::Ref(&RATINGS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "sharedLinks",
                node: crate::zod::Node::Ref(&SHARED_LINKS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "tags",
                node: crate::zod::Node::Ref(&TAGS_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "recentlyAdded",
                node: crate::zod::Node::Ref(&RECENTLY_ADDED_UPDATE),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static USER_UPDATE_ME_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "UserUpdateMeDto",
        fields: &[
            crate::zod::Field {
                name: "email",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Email,
                    pattern: Some(&PATTERN_7),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                    format_message: crate::zod::Message::Typeof(
                        "Invalid input: expected email, received ",
                    ),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "avatarColor",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Ref(&USER_AVATAR_COLOR)),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: Some(crate::generated::bodies::refine_user_update_me_dto),
    });
pub static VALIDATE_LIBRARY_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "ValidateLibraryDto",
        fields: &[
            crate::zod::Field {
                name: "importPaths",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "exclusionPatterns",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::String(&crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    }),
                    min_items: None,
                    max_items: Some(128u64),
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static VIDEO_CODEC: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("h264"),
    crate::zod::Literal::Str("hevc"),
    crate::zod::Literal::Str("vp9"),
    crate::zod::Literal::Str("av1"),
]);
pub static VIDEO_CONTAINER: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("mov"),
    crate::zod::Literal::Str("mp4"),
    crate::zod::Literal::Str("ogg"),
    crate::zod::Literal::Str("webm"),
]);
pub static WORKFLOW_CREATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "WorkflowCreateDto",
        fields: &[
            crate::zod::Field {
                name: "trigger",
                node: crate::zod::Node::Ref(&WORKFLOW_TRIGGER),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "logging",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "steps",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&WORKFLOW_STEP_DTO),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static WORKFLOW_RESULT: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("completed"),
    crate::zod::Literal::Str("halted"),
    crate::zod::Literal::Str("error"),
]);
pub static WORKFLOW_STEP_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "WorkflowStepDto",
        fields: &[
            crate::zod::Field {
                name: "method",
                node: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::None,
                    pattern: None,
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "config",
                node: crate::zod::Node::Nullable(&crate::zod::Node::Record(&crate::zod::Node::Any)),
                optional: false,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static WORKFLOW_TRIGGER: crate::zod::Node = crate::zod::Node::Enum(&[
    crate::zod::Literal::Str("AssetCreate"),
    crate::zod::Literal::Str("AssetMetadataExtraction"),
    crate::zod::Literal::Str("AssetOcrExtraction"),
    crate::zod::Literal::Str("AssetTagged"),
]);
pub static WORKFLOW_TYPE: crate::zod::Node =
    crate::zod::Node::Enum(&[crate::zod::Literal::Str("AssetV1")]);
pub static WORKFLOW_UPDATE_DTO: crate::zod::Node =
    crate::zod::Node::Object(&crate::zod::ObjectNode {
        name: "WorkflowUpdateDto",
        fields: &[
            crate::zod::Field {
                name: "trigger",
                node: crate::zod::Node::Ref(&WORKFLOW_TRIGGER),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "name",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "description",
                node: crate::zod::Node::Nullable(&crate::zod::Node::String(
                    &crate::zod::StringNode {
                        format: crate::zod::StringFormat::None,
                        pattern: None,
                        min_length: None,
                        max_length: None,
                        type_message: crate::zod::Message::Default,
                        format_message: crate::zod::Message::Default,
                    },
                )),
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "enabled",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "logging",
                node: crate::zod::Node::Boolean,
                optional: true,
                default: None,
                check: None,
            },
            crate::zod::Field {
                name: "steps",
                node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                    items: crate::zod::Node::Ref(&WORKFLOW_STEP_DTO),
                    min_items: None,
                    max_items: None,
                }),
                optional: true,
                default: None,
                check: None,
            },
        ],
        unknown: crate::zod::Unknown::Strip,
        refine: None,
    });
pub static SCHEMA_NODES: &[(&str, crate::zod::Node)] = &[
    (
        "ActivityCreateDto",
        crate::zod::Node::Ref(&ACTIVITY_CREATE_DTO),
    ),
    ("AddUsersDto", crate::zod::Node::Ref(&ADD_USERS_DTO)),
    (
        "AdminConfigAppriseDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_APPRISE_DTO),
    ),
    (
        "AdminConfigBackupsDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_BACKUPS_DTO),
    ),
    (
        "AdminConfigClipDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_CLIP_DTO),
    ),
    (
        "AdminConfigDatabaseBackupDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_DATABASE_BACKUP_DTO),
    ),
    ("AdminConfigDto", crate::zod::Node::Ref(&ADMIN_CONFIG_DTO)),
    (
        "AdminConfigDuplicateDetectionDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_DUPLICATE_DETECTION_DTO),
    ),
    (
        "AdminConfigFFmpegDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_F_FMPEG_DTO),
    ),
    (
        "AdminConfigFFmpegRealtimeDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_F_FMPEG_REALTIME_DTO),
    ),
    (
        "AdminConfigFacesDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_FACES_DTO),
    ),
    (
        "AdminConfigFacialRecognitionDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_FACIAL_RECOGNITION_DTO),
    ),
    (
        "AdminConfigGeneratedFullsizeImageDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_GENERATED_FULLSIZE_IMAGE_DTO),
    ),
    (
        "AdminConfigGeneratedImageDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_GENERATED_IMAGE_DTO),
    ),
    (
        "AdminConfigImageDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_IMAGE_DTO),
    ),
    (
        "AdminConfigIntegrityChecksDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_CHECKS_DTO),
    ),
    (
        "AdminConfigIntegrityChecksumJobDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_CHECKSUM_JOB_DTO),
    ),
    (
        "AdminConfigIntegrityJobDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_INTEGRITY_JOB_DTO),
    ),
    (
        "AdminConfigJobDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_DTO),
    ),
    (
        "AdminConfigJobSettingsDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_JOB_SETTINGS_DTO),
    ),
    (
        "AdminConfigLibraryDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_DTO),
    ),
    (
        "AdminConfigLibraryScanDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_SCAN_DTO),
    ),
    (
        "AdminConfigLibraryWatchDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_LIBRARY_WATCH_DTO),
    ),
    (
        "AdminConfigLoggingDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_LOGGING_DTO),
    ),
    (
        "AdminConfigMachineLearningAvailabilityChecksDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_MACHINE_LEARNING_AVAILABILITY_CHECKS_DTO),
    ),
    (
        "AdminConfigMachineLearningDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_MACHINE_LEARNING_DTO),
    ),
    (
        "AdminConfigMapDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_MAP_DTO),
    ),
    (
        "AdminConfigMetadataDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_METADATA_DTO),
    ),
    (
        "AdminConfigNewVersionCheckDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_NEW_VERSION_CHECK_DTO),
    ),
    (
        "AdminConfigNightlyTasksDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_NIGHTLY_TASKS_DTO),
    ),
    (
        "AdminConfigNotificationsDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_NOTIFICATIONS_DTO),
    ),
    (
        "AdminConfigOAuthDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_O_AUTH_DTO),
    ),
    (
        "AdminConfigOcrDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_OCR_DTO),
    ),
    (
        "AdminConfigPasskeyDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_PASSKEY_DTO),
    ),
    (
        "AdminConfigPasswordLoginDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_PASSWORD_LOGIN_DTO),
    ),
    (
        "AdminConfigReverseGeocodingDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_REVERSE_GEOCODING_DTO),
    ),
    (
        "AdminConfigServerDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_SERVER_DTO),
    ),
    (
        "AdminConfigSmtpDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_SMTP_DTO),
    ),
    (
        "AdminConfigSmtpTransportDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_SMTP_TRANSPORT_DTO),
    ),
    (
        "AdminConfigStorageTemplateDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_STORAGE_TEMPLATE_DTO),
    ),
    (
        "AdminConfigTemplateEmailsDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_TEMPLATE_EMAILS_DTO),
    ),
    (
        "AdminConfigTemplatesDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_TEMPLATES_DTO),
    ),
    (
        "AdminConfigThemeDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_THEME_DTO),
    ),
    (
        "AdminConfigTrashDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_TRASH_DTO),
    ),
    (
        "AdminConfigUploadDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_UPLOAD_DTO),
    ),
    (
        "AdminConfigUserDto",
        crate::zod::Node::Ref(&ADMIN_CONFIG_USER_DTO),
    ),
    (
        "AdminOnboardingUpdateDto",
        crate::zod::Node::Ref(&ADMIN_ONBOARDING_UPDATE_DTO),
    ),
    (
        "AlbumUserAddDto",
        crate::zod::Node::Ref(&ALBUM_USER_ADD_DTO),
    ),
    (
        "AlbumUserCreateDto",
        crate::zod::Node::Ref(&ALBUM_USER_CREATE_DTO),
    ),
    ("AlbumUserRole", crate::zod::Node::Ref(&ALBUM_USER_ROLE)),
    (
        "AlbumsAddAssetsDto",
        crate::zod::Node::Ref(&ALBUMS_ADD_ASSETS_DTO),
    ),
    ("AlbumsUpdate", crate::zod::Node::Ref(&ALBUMS_UPDATE)),
    (
        "ApiKeyCreateDto",
        crate::zod::Node::Ref(&API_KEY_CREATE_DTO),
    ),
    (
        "ApiKeyUpdateDto",
        crate::zod::Node::Ref(&API_KEY_UPDATE_DTO),
    ),
    (
        "AppriseNotificationsUpdate",
        crate::zod::Node::Ref(&APPRISE_NOTIFICATIONS_UPDATE),
    ),
    (
        "AssetBulkDeleteDto",
        crate::zod::Node::Ref(&ASSET_BULK_DELETE_DTO),
    ),
    (
        "AssetBulkUpdateDto",
        crate::zod::Node::Ref(&ASSET_BULK_UPDATE_DTO),
    ),
    (
        "AssetBulkUploadCheckDto",
        crate::zod::Node::Ref(&ASSET_BULK_UPLOAD_CHECK_DTO),
    ),
    (
        "AssetBulkUploadCheckItem",
        crate::zod::Node::Ref(&ASSET_BULK_UPLOAD_CHECK_ITEM),
    ),
    ("AssetCopyDto", crate::zod::Node::Ref(&ASSET_COPY_DTO)),
    ("AssetEditAction", crate::zod::Node::Ref(&ASSET_EDIT_ACTION)),
    (
        "AssetEditActionItemDto",
        crate::zod::Node::Ref(&ASSET_EDIT_ACTION_ITEM_DTO),
    ),
    (
        "AssetEditsCreateDto",
        crate::zod::Node::Ref(&ASSET_EDITS_CREATE_DTO),
    ),
    (
        "AssetFaceCreateDto",
        crate::zod::Node::Ref(&ASSET_FACE_CREATE_DTO),
    ),
    (
        "AssetFaceDeleteDto",
        crate::zod::Node::Ref(&ASSET_FACE_DELETE_DTO),
    ),
    (
        "AssetFaceUpdateDto",
        crate::zod::Node::Ref(&ASSET_FACE_UPDATE_DTO),
    ),
    (
        "AssetFaceUpdateItem",
        crate::zod::Node::Ref(&ASSET_FACE_UPDATE_ITEM),
    ),
    ("AssetFileType", crate::zod::Node::Ref(&ASSET_FILE_TYPE)),
    ("AssetIdsDto", crate::zod::Node::Ref(&ASSET_IDS_DTO)),
    ("AssetJobName", crate::zod::Node::Ref(&ASSET_JOB_NAME)),
    ("AssetJobsDto", crate::zod::Node::Ref(&ASSET_JOBS_DTO)),
    (
        "AssetMediaCreateDto",
        crate::zod::Node::Ref(&ASSET_MEDIA_CREATE_DTO),
    ),
    ("AssetMediaSize", crate::zod::Node::Ref(&ASSET_MEDIA_SIZE)),
    (
        "AssetMetadataBulkDeleteDto",
        crate::zod::Node::Ref(&ASSET_METADATA_BULK_DELETE_DTO),
    ),
    (
        "AssetMetadataBulkDeleteItemDto",
        crate::zod::Node::Ref(&ASSET_METADATA_BULK_DELETE_ITEM_DTO),
    ),
    (
        "AssetMetadataBulkUpsertDto",
        crate::zod::Node::Ref(&ASSET_METADATA_BULK_UPSERT_DTO),
    ),
    (
        "AssetMetadataBulkUpsertItemDto",
        crate::zod::Node::Ref(&ASSET_METADATA_BULK_UPSERT_ITEM_DTO),
    ),
    (
        "AssetMetadataUpsertDto",
        crate::zod::Node::Ref(&ASSET_METADATA_UPSERT_DTO),
    ),
    (
        "AssetMetadataUpsertItemDto",
        crate::zod::Node::Ref(&ASSET_METADATA_UPSERT_ITEM_DTO),
    ),
    ("AssetOrder", crate::zod::Node::Ref(&ASSET_ORDER)),
    ("AssetOrderBy", crate::zod::Node::Ref(&ASSET_ORDER_BY)),
    ("AssetTypeEnum", crate::zod::Node::Ref(&ASSET_TYPE_ENUM)),
    ("AssetVisibility", crate::zod::Node::Ref(&ASSET_VISIBILITY)),
    ("AudioCodec", crate::zod::Node::Ref(&AUDIO_CODEC)),
    (
        "AuthCodeCreateDto",
        crate::zod::Node::Ref(&AUTH_CODE_CREATE_DTO),
    ),
    (
        "AuthCodeExchangeDto",
        crate::zod::Node::Ref(&AUTH_CODE_EXCHANGE_DTO),
    ),
    ("AvatarUpdate", crate::zod::Node::Ref(&AVATAR_UPDATE)),
    ("BoolFilter", crate::zod::Node::Ref(&BOOL_FILTER)),
    ("BulkIdsDto", crate::zod::Node::Ref(&BULK_IDS_DTO)),
    ("CQMode", crate::zod::Node::Ref(&CQ_MODE)),
    (
        "CalendarHeatmapType",
        crate::zod::Node::Ref(&CALENDAR_HEATMAP_TYPE),
    ),
    ("CastUpdate", crate::zod::Node::Ref(&CAST_UPDATE)),
    (
        "ChangePasswordDto",
        crate::zod::Node::Ref(&CHANGE_PASSWORD_DTO),
    ),
    (
        "ClusterGroupRequestCreateDto",
        crate::zod::Node::Ref(&CLUSTER_GROUP_REQUEST_CREATE_DTO),
    ),
    ("Colorspace", crate::zod::Node::Ref(&COLORSPACE)),
    ("CreateAlbumDto", crate::zod::Node::Ref(&CREATE_ALBUM_DTO)),
    (
        "CreateLibraryDto",
        crate::zod::Node::Ref(&CREATE_LIBRARY_DTO),
    ),
    ("CropParameters", crate::zod::Node::Ref(&CROP_PARAMETERS)),
    (
        "DatabaseBackupDeleteDto",
        crate::zod::Node::Ref(&DATABASE_BACKUP_DELETE_DTO),
    ),
    ("DateFilter", crate::zod::Node::Ref(&DATE_FILTER)),
    (
        "DateFilterNullable",
        crate::zod::Node::Ref(&DATE_FILTER_NULLABLE),
    ),
    (
        "DownloadArchiveDto",
        crate::zod::Node::Ref(&DOWNLOAD_ARCHIVE_DTO),
    ),
    ("DownloadInfoDto", crate::zod::Node::Ref(&DOWNLOAD_INFO_DTO)),
    ("DownloadUpdate", crate::zod::Node::Ref(&DOWNLOAD_UPDATE)),
    (
        "DuplicateResolveDto",
        crate::zod::Node::Ref(&DUPLICATE_RESOLVE_DTO),
    ),
    (
        "DuplicateResolveGroupDto",
        crate::zod::Node::Ref(&DUPLICATE_RESOLVE_GROUP_DTO),
    ),
    (
        "EmailNotificationsUpdate",
        crate::zod::Node::Ref(&EMAIL_NOTIFICATIONS_UPDATE),
    ),
    ("EmailTemplate", crate::zod::Node::Ref(&EMAIL_TEMPLATE)),
    (
        "EnumFilterAssetType",
        crate::zod::Node::Ref(&ENUM_FILTER_ASSET_TYPE),
    ),
    (
        "EnumFilterAssetVisibility",
        crate::zod::Node::Ref(&ENUM_FILTER_ASSET_VISIBILITY),
    ),
    ("FaceDto", crate::zod::Node::Ref(&FACE_DTO)),
    ("FoldersUpdate", crate::zod::Node::Ref(&FOLDERS_UPDATE)),
    (
        "HlsVideoResolution",
        crate::zod::Node::Ref(&HLS_VIDEO_RESOLUTION),
    ),
    ("IdFilter", crate::zod::Node::Ref(&ID_FILTER)),
    (
        "IdFilterNullable",
        crate::zod::Node::Ref(&ID_FILTER_NULLABLE),
    ),
    ("IdsFilter", crate::zod::Node::Ref(&IDS_FILTER)),
    ("ImageEffort", crate::zod::Node::Ref(&IMAGE_EFFORT)),
    ("ImageFormat", crate::zod::Node::Ref(&IMAGE_FORMAT)),
    ("IntegrityReport", crate::zod::Node::Ref(&INTEGRITY_REPORT)),
    ("JobCreateDto", crate::zod::Node::Ref(&JOB_CREATE_DTO)),
    ("LicenseKeyDto", crate::zod::Node::Ref(&LICENSE_KEY_DTO)),
    ("LogLevel", crate::zod::Node::Ref(&LOG_LEVEL)),
    (
        "LoginCredentialDto",
        crate::zod::Node::Ref(&LOGIN_CREDENTIAL_DTO),
    ),
    (
        "MaintenanceAction",
        crate::zod::Node::Ref(&MAINTENANCE_ACTION),
    ),
    (
        "MaintenanceLoginDto",
        crate::zod::Node::Ref(&MAINTENANCE_LOGIN_DTO),
    ),
    ("ManualJobName", crate::zod::Node::Ref(&MANUAL_JOB_NAME)),
    ("MemoriesUpdate", crate::zod::Node::Ref(&MEMORIES_UPDATE)),
    ("MemoryCreateDto", crate::zod::Node::Ref(&MEMORY_CREATE_DTO)),
    ("MemoryDataDto", crate::zod::Node::Ref(&MEMORY_DATA_DTO)),
    (
        "MemorySearchOrder",
        crate::zod::Node::Ref(&MEMORY_SEARCH_ORDER),
    ),
    ("MemoryType", crate::zod::Node::Ref(&MEMORY_TYPE)),
    ("MemoryUpdateDto", crate::zod::Node::Ref(&MEMORY_UPDATE_DTO)),
    ("MergePersonDto", crate::zod::Node::Ref(&MERGE_PERSON_DTO)),
    (
        "MetadataSearchDto",
        crate::zod::Node::Ref(&METADATA_SEARCH_DTO),
    ),
    ("MirrorAxis", crate::zod::Node::Ref(&MIRROR_AXIS)),
    (
        "MirrorParameters",
        crate::zod::Node::Ref(&MIRROR_PARAMETERS),
    ),
    (
        "NotificationCreateDto",
        crate::zod::Node::Ref(&NOTIFICATION_CREATE_DTO),
    ),
    (
        "NotificationDeleteAllDto",
        crate::zod::Node::Ref(&NOTIFICATION_DELETE_ALL_DTO),
    ),
    (
        "NotificationLevel",
        crate::zod::Node::Ref(&NOTIFICATION_LEVEL),
    ),
    (
        "NotificationType",
        crate::zod::Node::Ref(&NOTIFICATION_TYPE),
    ),
    (
        "NotificationUpdateAllDto",
        crate::zod::Node::Ref(&NOTIFICATION_UPDATE_ALL_DTO),
    ),
    (
        "NotificationUpdateDto",
        crate::zod::Node::Ref(&NOTIFICATION_UPDATE_DTO),
    ),
    ("NumberFilter", crate::zod::Node::Ref(&NUMBER_FILTER)),
    (
        "NumberFilterNullable",
        crate::zod::Node::Ref(&NUMBER_FILTER_NULLABLE),
    ),
    (
        "OAuthBackchannelLogoutDto",
        crate::zod::Node::Ref(&O_AUTH_BACKCHANNEL_LOGOUT_DTO),
    ),
    (
        "OAuthCallbackDto",
        crate::zod::Node::Ref(&O_AUTH_CALLBACK_DTO),
    ),
    ("OAuthConfigDto", crate::zod::Node::Ref(&O_AUTH_CONFIG_DTO)),
    (
        "OAuthTokenEndpointAuthMethod",
        crate::zod::Node::Ref(&O_AUTH_TOKEN_ENDPOINT_AUTH_METHOD),
    ),
    ("OnboardingDto", crate::zod::Node::Ref(&ONBOARDING_DTO)),
    (
        "PartnerCreateDto",
        crate::zod::Node::Ref(&PARTNER_CREATE_DTO),
    ),
    (
        "PartnerDirection",
        crate::zod::Node::Ref(&PARTNER_DIRECTION),
    ),
    (
        "PartnerUpdateDto",
        crate::zod::Node::Ref(&PARTNER_UPDATE_DTO),
    ),
    (
        "PasskeyAuthenticationFinishDto",
        crate::zod::Node::Ref(&PASSKEY_AUTHENTICATION_FINISH_DTO),
    ),
    (
        "PasskeyRegistrationFinishDto",
        crate::zod::Node::Ref(&PASSKEY_REGISTRATION_FINISH_DTO),
    ),
    (
        "PasskeyUpdateDto",
        crate::zod::Node::Ref(&PASSKEY_UPDATE_DTO),
    ),
    ("PeopleDeleteDto", crate::zod::Node::Ref(&PEOPLE_DELETE_DTO)),
    ("PeopleUpdate", crate::zod::Node::Ref(&PEOPLE_UPDATE)),
    ("PeopleUpdateDto", crate::zod::Node::Ref(&PEOPLE_UPDATE_DTO)),
    (
        "PeopleUpdateItem",
        crate::zod::Node::Ref(&PEOPLE_UPDATE_ITEM),
    ),
    (
        "PeopleUsersUpsertDto",
        crate::zod::Node::Ref(&PEOPLE_USERS_UPSERT_DTO),
    ),
    (
        "PeopleUsersUpsertType",
        crate::zod::Node::Ref(&PEOPLE_USERS_UPSERT_TYPE),
    ),
    ("Permission", crate::zod::Node::Ref(&PERMISSION)),
    ("PersonCreateDto", crate::zod::Node::Ref(&PERSON_CREATE_DTO)),
    ("PersonDeleteDto", crate::zod::Node::Ref(&PERSON_DELETE_DTO)),
    ("PersonUpdateDto", crate::zod::Node::Ref(&PERSON_UPDATE_DTO)),
    (
        "PersonUpdateStrategy",
        crate::zod::Node::Ref(&PERSON_UPDATE_STRATEGY),
    ),
    ("PersonUserRole", crate::zod::Node::Ref(&PERSON_USER_ROLE)),
    (
        "PersonUsersDeleteDto",
        crate::zod::Node::Ref(&PERSON_USERS_DELETE_DTO),
    ),
    (
        "PinCodeChangeDto",
        crate::zod::Node::Ref(&PIN_CODE_CHANGE_DTO),
    ),
    (
        "PinCodeResetDto",
        crate::zod::Node::Ref(&PIN_CODE_RESET_DTO),
    ),
    (
        "PinCodeSetupDto",
        crate::zod::Node::Ref(&PIN_CODE_SETUP_DTO),
    ),
    ("PurchaseUpdate", crate::zod::Node::Ref(&PURCHASE_UPDATE)),
    ("QueueCommand", crate::zod::Node::Ref(&QUEUE_COMMAND)),
    ("QueueCommandDto", crate::zod::Node::Ref(&QUEUE_COMMAND_DTO)),
    ("QueueDeleteDto", crate::zod::Node::Ref(&QUEUE_DELETE_DTO)),
    ("QueueJobStatus", crate::zod::Node::Ref(&QUEUE_JOB_STATUS)),
    ("QueueName", crate::zod::Node::Ref(&QUEUE_NAME)),
    ("QueueUpdateDto", crate::zod::Node::Ref(&QUEUE_UPDATE_DTO)),
    ("RandomSearchDto", crate::zod::Node::Ref(&RANDOM_SEARCH_DTO)),
    ("RatingsUpdate", crate::zod::Node::Ref(&RATINGS_UPDATE)),
    ("ReactionLevel", crate::zod::Node::Ref(&REACTION_LEVEL)),
    ("ReactionType", crate::zod::Node::Ref(&REACTION_TYPE)),
    (
        "RecentlyAddedUpdate",
        crate::zod::Node::Ref(&RECENTLY_ADDED_UPDATE),
    ),
    ("ReleaseChannel", crate::zod::Node::Ref(&RELEASE_CHANNEL)),
    (
        "RotateParameters",
        crate::zod::Node::Ref(&ROTATE_PARAMETERS),
    ),
    ("SearchFilter", crate::zod::Node::Ref(&SEARCH_FILTER)),
    (
        "SearchFilterBranch",
        crate::zod::Node::Ref(&SEARCH_FILTER_BRANCH),
    ),
    ("SearchOrder", crate::zod::Node::Ref(&SEARCH_ORDER)),
    (
        "SearchOrderField",
        crate::zod::Node::Ref(&SEARCH_ORDER_FIELD),
    ),
    (
        "SearchSuggestionType",
        crate::zod::Node::Ref(&SEARCH_SUGGESTION_TYPE),
    ),
    (
        "SessionCreateDto",
        crate::zod::Node::Ref(&SESSION_CREATE_DTO),
    ),
    (
        "SessionUnlockDto",
        crate::zod::Node::Ref(&SESSION_UNLOCK_DTO),
    ),
    (
        "SessionUpdateDto",
        crate::zod::Node::Ref(&SESSION_UPDATE_DTO),
    ),
    (
        "SetMaintenanceModeDto",
        crate::zod::Node::Ref(&SET_MAINTENANCE_MODE_DTO),
    ),
    (
        "SharedLinkCreateDto",
        crate::zod::Node::Ref(&SHARED_LINK_CREATE_DTO),
    ),
    (
        "SharedLinkEditDto",
        crate::zod::Node::Ref(&SHARED_LINK_EDIT_DTO),
    ),
    (
        "SharedLinkLoginDto",
        crate::zod::Node::Ref(&SHARED_LINK_LOGIN_DTO),
    ),
    ("SharedLinkType", crate::zod::Node::Ref(&SHARED_LINK_TYPE)),
    (
        "SharedLinksUpdate",
        crate::zod::Node::Ref(&SHARED_LINKS_UPDATE),
    ),
    (
        "SharingDirection",
        crate::zod::Node::Ref(&SHARING_DIRECTION),
    ),
    ("SignUpDto", crate::zod::Node::Ref(&SIGN_UP_DTO)),
    ("SmartSearchDto", crate::zod::Node::Ref(&SMART_SEARCH_DTO)),
    ("StackCreateDto", crate::zod::Node::Ref(&STACK_CREATE_DTO)),
    ("StackUpdateDto", crate::zod::Node::Ref(&STACK_UPDATE_DTO)),
    (
        "StatisticsSearchDto",
        crate::zod::Node::Ref(&STATISTICS_SEARCH_DTO),
    ),
    (
        "StorageTemplatePreviewDto",
        crate::zod::Node::Ref(&STORAGE_TEMPLATE_PREVIEW_DTO),
    ),
    ("StringFilter", crate::zod::Node::Ref(&STRING_FILTER)),
    (
        "StringFilterNullable",
        crate::zod::Node::Ref(&STRING_FILTER_NULLABLE),
    ),
    (
        "StringPatternFilter",
        crate::zod::Node::Ref(&STRING_PATTERN_FILTER),
    ),
    (
        "StringSimilarityFilter",
        crate::zod::Node::Ref(&STRING_SIMILARITY_FILTER),
    ),
    (
        "SyncAckDeleteDto",
        crate::zod::Node::Ref(&SYNC_ACK_DELETE_DTO),
    ),
    ("SyncAckSetDto", crate::zod::Node::Ref(&SYNC_ACK_SET_DTO)),
    ("SyncEntityType", crate::zod::Node::Ref(&SYNC_ENTITY_TYPE)),
    ("SyncRequestType", crate::zod::Node::Ref(&SYNC_REQUEST_TYPE)),
    ("SyncStreamDto", crate::zod::Node::Ref(&SYNC_STREAM_DTO)),
    (
        "TagBulkAssetsDto",
        crate::zod::Node::Ref(&TAG_BULK_ASSETS_DTO),
    ),
    ("TagCreateDto", crate::zod::Node::Ref(&TAG_CREATE_DTO)),
    ("TagUpdateDto", crate::zod::Node::Ref(&TAG_UPDATE_DTO)),
    ("TagUpsertDto", crate::zod::Node::Ref(&TAG_UPSERT_DTO)),
    (
        "TagsForAssetsDto",
        crate::zod::Node::Ref(&TAGS_FOR_ASSETS_DTO),
    ),
    ("TagsUpdate", crate::zod::Node::Ref(&TAGS_UPDATE)),
    ("TemplateDto", crate::zod::Node::Ref(&TEMPLATE_DTO)),
    ("ToneMapping", crate::zod::Node::Ref(&TONE_MAPPING)),
    (
        "TranscodeHWAccel",
        crate::zod::Node::Ref(&TRANSCODE_HW_ACCEL),
    ),
    ("TranscodePolicy", crate::zod::Node::Ref(&TRANSCODE_POLICY)),
    ("UpdateAlbumDto", crate::zod::Node::Ref(&UPDATE_ALBUM_DTO)),
    (
        "UpdateAlbumUserDto",
        crate::zod::Node::Ref(&UPDATE_ALBUM_USER_DTO),
    ),
    ("UpdateAssetDto", crate::zod::Node::Ref(&UPDATE_ASSET_DTO)),
    (
        "UpdateLibraryDto",
        crate::zod::Node::Ref(&UPDATE_LIBRARY_DTO),
    ),
    (
        "UserAdminCreateDto",
        crate::zod::Node::Ref(&USER_ADMIN_CREATE_DTO),
    ),
    (
        "UserAdminDeleteDto",
        crate::zod::Node::Ref(&USER_ADMIN_DELETE_DTO),
    ),
    (
        "UserAdminUpdateDto",
        crate::zod::Node::Ref(&USER_ADMIN_UPDATE_DTO),
    ),
    ("UserAvatarColor", crate::zod::Node::Ref(&USER_AVATAR_COLOR)),
    (
        "UserPreferencesUpdateDto",
        crate::zod::Node::Ref(&USER_PREFERENCES_UPDATE_DTO),
    ),
    (
        "UserUpdateMeDto",
        crate::zod::Node::Ref(&USER_UPDATE_ME_DTO),
    ),
    (
        "ValidateLibraryDto",
        crate::zod::Node::Ref(&VALIDATE_LIBRARY_DTO),
    ),
    ("VideoCodec", crate::zod::Node::Ref(&VIDEO_CODEC)),
    ("VideoContainer", crate::zod::Node::Ref(&VIDEO_CONTAINER)),
    (
        "WorkflowCreateDto",
        crate::zod::Node::Ref(&WORKFLOW_CREATE_DTO),
    ),
    ("WorkflowResult", crate::zod::Node::Ref(&WORKFLOW_RESULT)),
    ("WorkflowStepDto", crate::zod::Node::Ref(&WORKFLOW_STEP_DTO)),
    ("WorkflowTrigger", crate::zod::Node::Ref(&WORKFLOW_TRIGGER)),
    ("WorkflowType", crate::zod::Node::Ref(&WORKFLOW_TYPE)),
    (
        "WorkflowUpdateDto",
        crate::zod::Node::Ref(&WORKFLOW_UPDATE_DTO),
    ),
];
pub fn body_node(schema: &str) -> Option<crate::zod::Node> {
    match schema {
        "ActivityCreateDto" => Some(ACTIVITY_CREATE_DTO),
        "AddUsersDto" => Some(ADD_USERS_DTO),
        "AdminConfigAppriseDto" => Some(ADMIN_CONFIG_APPRISE_DTO),
        "AdminConfigDto" => Some(ADMIN_CONFIG_DTO),
        "AdminConfigSmtpDto" => Some(ADMIN_CONFIG_SMTP_DTO),
        "AdminOnboardingUpdateDto" => Some(ADMIN_ONBOARDING_UPDATE_DTO),
        "AlbumsAddAssetsDto" => Some(ALBUMS_ADD_ASSETS_DTO),
        "ApiKeyCreateDto" => Some(API_KEY_CREATE_DTO),
        "ApiKeyUpdateDto" => Some(API_KEY_UPDATE_DTO),
        "AssetBulkDeleteDto" => Some(ASSET_BULK_DELETE_DTO),
        "AssetBulkUpdateDto" => Some(ASSET_BULK_UPDATE_DTO),
        "AssetBulkUploadCheckDto" => Some(ASSET_BULK_UPLOAD_CHECK_DTO),
        "AssetCopyDto" => Some(ASSET_COPY_DTO),
        "AssetEditsCreateDto" => Some(ASSET_EDITS_CREATE_DTO),
        "AssetFaceCreateDto" => Some(ASSET_FACE_CREATE_DTO),
        "AssetFaceDeleteDto" => Some(ASSET_FACE_DELETE_DTO),
        "AssetFaceUpdateDto" => Some(ASSET_FACE_UPDATE_DTO),
        "AssetIdsDto" => Some(ASSET_IDS_DTO),
        "AssetJobsDto" => Some(ASSET_JOBS_DTO),
        "AssetMetadataBulkDeleteDto" => Some(ASSET_METADATA_BULK_DELETE_DTO),
        "AssetMetadataBulkUpsertDto" => Some(ASSET_METADATA_BULK_UPSERT_DTO),
        "AssetMetadataUpsertDto" => Some(ASSET_METADATA_UPSERT_DTO),
        "AuthCodeCreateDto" => Some(AUTH_CODE_CREATE_DTO),
        "AuthCodeExchangeDto" => Some(AUTH_CODE_EXCHANGE_DTO),
        "BulkIdsDto" => Some(BULK_IDS_DTO),
        "ChangePasswordDto" => Some(CHANGE_PASSWORD_DTO),
        "ClusterGroupRequestCreateDto" => Some(CLUSTER_GROUP_REQUEST_CREATE_DTO),
        "CreateAlbumDto" => Some(CREATE_ALBUM_DTO),
        "CreateLibraryDto" => Some(CREATE_LIBRARY_DTO),
        "DatabaseBackupDeleteDto" => Some(DATABASE_BACKUP_DELETE_DTO),
        "DownloadArchiveDto" => Some(DOWNLOAD_ARCHIVE_DTO),
        "DownloadInfoDto" => Some(DOWNLOAD_INFO_DTO),
        "DuplicateResolveDto" => Some(DUPLICATE_RESOLVE_DTO),
        "FaceDto" => Some(FACE_DTO),
        "JobCreateDto" => Some(JOB_CREATE_DTO),
        "LicenseKeyDto" => Some(LICENSE_KEY_DTO),
        "LoginCredentialDto" => Some(LOGIN_CREDENTIAL_DTO),
        "MaintenanceLoginDto" => Some(MAINTENANCE_LOGIN_DTO),
        "MemoryCreateDto" => Some(MEMORY_CREATE_DTO),
        "MemoryUpdateDto" => Some(MEMORY_UPDATE_DTO),
        "MergePersonDto" => Some(MERGE_PERSON_DTO),
        "MetadataSearchDto" => Some(METADATA_SEARCH_DTO),
        "NotificationCreateDto" => Some(NOTIFICATION_CREATE_DTO),
        "NotificationDeleteAllDto" => Some(NOTIFICATION_DELETE_ALL_DTO),
        "NotificationUpdateAllDto" => Some(NOTIFICATION_UPDATE_ALL_DTO),
        "NotificationUpdateDto" => Some(NOTIFICATION_UPDATE_DTO),
        "OAuthBackchannelLogoutDto" => Some(O_AUTH_BACKCHANNEL_LOGOUT_DTO),
        "OAuthCallbackDto" => Some(O_AUTH_CALLBACK_DTO),
        "OAuthConfigDto" => Some(O_AUTH_CONFIG_DTO),
        "OnboardingDto" => Some(ONBOARDING_DTO),
        "PartnerCreateDto" => Some(PARTNER_CREATE_DTO),
        "PartnerUpdateDto" => Some(PARTNER_UPDATE_DTO),
        "PasskeyAuthenticationFinishDto" => Some(PASSKEY_AUTHENTICATION_FINISH_DTO),
        "PasskeyRegistrationFinishDto" => Some(PASSKEY_REGISTRATION_FINISH_DTO),
        "PasskeyUpdateDto" => Some(PASSKEY_UPDATE_DTO),
        "PeopleDeleteDto" => Some(PEOPLE_DELETE_DTO),
        "PeopleUpdateDto" => Some(PEOPLE_UPDATE_DTO),
        "PeopleUsersUpsertDto" => Some(PEOPLE_USERS_UPSERT_DTO),
        "PersonCreateDto" => Some(PERSON_CREATE_DTO),
        "PersonDeleteDto" => Some(PERSON_DELETE_DTO),
        "PersonUpdateDto" => Some(PERSON_UPDATE_DTO),
        "PersonUsersDeleteDto" => Some(PERSON_USERS_DELETE_DTO),
        "PinCodeChangeDto" => Some(PIN_CODE_CHANGE_DTO),
        "PinCodeResetDto" => Some(PIN_CODE_RESET_DTO),
        "PinCodeSetupDto" => Some(PIN_CODE_SETUP_DTO),
        "QueueCommandDto" => Some(QUEUE_COMMAND_DTO),
        "QueueDeleteDto" => Some(QUEUE_DELETE_DTO),
        "QueueUpdateDto" => Some(QUEUE_UPDATE_DTO),
        "RandomSearchDto" => Some(RANDOM_SEARCH_DTO),
        "SessionCreateDto" => Some(SESSION_CREATE_DTO),
        "SessionUnlockDto" => Some(SESSION_UNLOCK_DTO),
        "SessionUpdateDto" => Some(SESSION_UPDATE_DTO),
        "SetMaintenanceModeDto" => Some(SET_MAINTENANCE_MODE_DTO),
        "SharedLinkCreateDto" => Some(SHARED_LINK_CREATE_DTO),
        "SharedLinkEditDto" => Some(SHARED_LINK_EDIT_DTO),
        "SharedLinkLoginDto" => Some(SHARED_LINK_LOGIN_DTO),
        "SignUpDto" => Some(SIGN_UP_DTO),
        "SmartSearchDto" => Some(SMART_SEARCH_DTO),
        "StackCreateDto" => Some(STACK_CREATE_DTO),
        "StackUpdateDto" => Some(STACK_UPDATE_DTO),
        "StatisticsSearchDto" => Some(STATISTICS_SEARCH_DTO),
        "StorageTemplatePreviewDto" => Some(STORAGE_TEMPLATE_PREVIEW_DTO),
        "SyncAckDeleteDto" => Some(SYNC_ACK_DELETE_DTO),
        "SyncAckSetDto" => Some(SYNC_ACK_SET_DTO),
        "SyncStreamDto" => Some(SYNC_STREAM_DTO),
        "TagBulkAssetsDto" => Some(TAG_BULK_ASSETS_DTO),
        "TagCreateDto" => Some(TAG_CREATE_DTO),
        "TagUpdateDto" => Some(TAG_UPDATE_DTO),
        "TagUpsertDto" => Some(TAG_UPSERT_DTO),
        "TagsForAssetsDto" => Some(TAGS_FOR_ASSETS_DTO),
        "TemplateDto" => Some(TEMPLATE_DTO),
        "UpdateAlbumDto" => Some(UPDATE_ALBUM_DTO),
        "UpdateAlbumUserDto" => Some(UPDATE_ALBUM_USER_DTO),
        "UpdateAssetDto" => Some(UPDATE_ASSET_DTO),
        "UpdateLibraryDto" => Some(UPDATE_LIBRARY_DTO),
        "UserAdminCreateDto" => Some(USER_ADMIN_CREATE_DTO),
        "UserAdminDeleteDto" => Some(USER_ADMIN_DELETE_DTO),
        "UserAdminUpdateDto" => Some(USER_ADMIN_UPDATE_DTO),
        "UserPreferencesUpdateDto" => Some(USER_PREFERENCES_UPDATE_DTO),
        "UserUpdateMeDto" => Some(USER_UPDATE_ME_DTO),
        "ValidateLibraryDto" => Some(VALIDATE_LIBRARY_DTO),
        "WorkflowCreateDto" => Some(WORKFLOW_CREATE_DTO),
        "WorkflowUpdateDto" => Some(WORKFLOW_UPDATE_DTO),
        _ => None,
    }
}
pub fn refine_activity_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::activity_create_dto);
}
pub fn refine_admin_config_o_auth_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::admin_config_o_auth_dto);
}
pub fn refine_admin_config_upload_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::admin_config_upload_dto);
}
pub fn refine_asset_bulk_update_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::asset_bulk_update_dto);
}
pub fn refine_asset_edit_action_item_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(
        value,
        path,
        issues,
        crate::refine::asset_edit_action_item_dto,
    );
}
pub fn refine_create_album_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::create_album_dto);
}
pub fn refine_date_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::date_filter);
}
pub fn refine_date_filter_nullable(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::date_filter_nullable);
}
pub fn refine_enum_filter_asset_type(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::enum_filter_asset_type);
}
pub fn refine_enum_filter_asset_visibility(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(
        value,
        path,
        issues,
        crate::refine::enum_filter_asset_visibility,
    );
}
pub fn refine_id_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::id_filter);
}
pub fn refine_id_filter_nullable(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::id_filter_nullable);
}
pub fn refine_ids_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::ids_filter);
}
pub fn refine_login_credential_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::login_credential_dto);
}
pub fn refine_memory_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::memory_create_dto);
}
pub fn refine_memory_update_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::memory_update_dto);
}
pub fn refine_metadata_search_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::metadata_search_dto);
}
pub fn refine_number_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::number_filter);
}
pub fn refine_number_filter_nullable(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::number_filter_nullable);
}
pub fn refine_people_update_item(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::people_update_item);
}
pub fn refine_people_users_upsert_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::people_users_upsert_dto);
}
pub fn refine_person_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::person_create_dto);
}
pub fn refine_person_update_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::person_update_dto);
}
pub fn refine_random_search_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::random_search_dto);
}
pub fn refine_search_filter_branch(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::search_filter_branch);
}
pub fn refine_session_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::session_create_dto);
}
pub fn refine_set_maintenance_mode_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::set_maintenance_mode_dto);
}
pub fn refine_shared_link_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::shared_link_create_dto);
}
pub fn refine_shared_link_edit_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::shared_link_edit_dto);
}
pub fn refine_sign_up_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::sign_up_dto);
}
pub fn refine_smart_search_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::smart_search_dto);
}
pub fn refine_statistics_search_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::statistics_search_dto);
}
pub fn refine_string_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::string_filter);
}
pub fn refine_string_filter_nullable(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::string_filter_nullable);
}
pub fn refine_string_pattern_filter(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::string_pattern_filter);
}
pub fn refine_tag_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::tag_create_dto);
}
pub fn refine_tag_update_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::tag_update_dto);
}
pub fn refine_update_album_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::update_album_dto);
}
pub fn refine_update_asset_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::update_asset_dto);
}
pub fn refine_user_admin_create_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::user_admin_create_dto);
}
pub fn refine_user_admin_update_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::user_admin_update_dto);
}
pub fn refine_user_update_me_dto(
    value: &mut ::serde_json::Value,
    path: &[String],
    issues: &mut Vec<crate::ValidationIssue>,
) {
    crate::refine::apply(value, path, issues, crate::refine::user_update_me_dto);
}
pub fn parse_activity_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ActivityCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ACTIVITY_CREATE_DTO, value)
}
pub fn validate_activity_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ActivityCreateDto, Vec<crate::ValidationIssue>> {
    parse_activity_create_dto(Some(value))
}
pub fn parse_add_users_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AddUsersDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ADD_USERS_DTO, value)
}
pub fn validate_add_users_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AddUsersDto, Vec<crate::ValidationIssue>> {
    parse_add_users_dto(Some(value))
}
pub fn parse_admin_config_apprise_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AdminConfigAppriseDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ADMIN_CONFIG_APPRISE_DTO, value)
}
pub fn validate_admin_config_apprise_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AdminConfigAppriseDto, Vec<crate::ValidationIssue>> {
    parse_admin_config_apprise_dto(Some(value))
}
pub fn parse_admin_config_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AdminConfigDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ADMIN_CONFIG_DTO, value)
}
pub fn validate_admin_config_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AdminConfigDto, Vec<crate::ValidationIssue>> {
    parse_admin_config_dto(Some(value))
}
pub fn parse_admin_config_smtp_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AdminConfigSmtpDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ADMIN_CONFIG_SMTP_DTO, value)
}
pub fn validate_admin_config_smtp_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AdminConfigSmtpDto, Vec<crate::ValidationIssue>> {
    parse_admin_config_smtp_dto(Some(value))
}
pub fn parse_admin_onboarding_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AdminOnboardingUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ADMIN_ONBOARDING_UPDATE_DTO, value)
}
pub fn validate_admin_onboarding_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AdminOnboardingUpdateDto, Vec<crate::ValidationIssue>> {
    parse_admin_onboarding_update_dto(Some(value))
}
pub fn parse_albums_add_assets_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AlbumsAddAssetsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ALBUMS_ADD_ASSETS_DTO, value)
}
pub fn validate_albums_add_assets_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AlbumsAddAssetsDto, Vec<crate::ValidationIssue>> {
    parse_albums_add_assets_dto(Some(value))
}
pub fn parse_api_key_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ApiKeyCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(API_KEY_CREATE_DTO, value)
}
pub fn validate_api_key_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ApiKeyCreateDto, Vec<crate::ValidationIssue>> {
    parse_api_key_create_dto(Some(value))
}
pub fn parse_api_key_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ApiKeyUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(API_KEY_UPDATE_DTO, value)
}
pub fn validate_api_key_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ApiKeyUpdateDto, Vec<crate::ValidationIssue>> {
    parse_api_key_update_dto(Some(value))
}
pub fn parse_asset_bulk_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetBulkDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_BULK_DELETE_DTO, value)
}
pub fn validate_asset_bulk_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetBulkDeleteDto, Vec<crate::ValidationIssue>> {
    parse_asset_bulk_delete_dto(Some(value))
}
pub fn parse_asset_bulk_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetBulkUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_BULK_UPDATE_DTO, value)
}
pub fn validate_asset_bulk_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetBulkUpdateDto, Vec<crate::ValidationIssue>> {
    parse_asset_bulk_update_dto(Some(value))
}
pub fn parse_asset_bulk_upload_check_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetBulkUploadCheckDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_BULK_UPLOAD_CHECK_DTO, value)
}
pub fn validate_asset_bulk_upload_check_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetBulkUploadCheckDto, Vec<crate::ValidationIssue>> {
    parse_asset_bulk_upload_check_dto(Some(value))
}
pub fn parse_asset_copy_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetCopyDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_COPY_DTO, value)
}
pub fn validate_asset_copy_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetCopyDto, Vec<crate::ValidationIssue>> {
    parse_asset_copy_dto(Some(value))
}
pub fn parse_asset_edits_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetEditsCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_EDITS_CREATE_DTO, value)
}
pub fn validate_asset_edits_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetEditsCreateDto, Vec<crate::ValidationIssue>> {
    parse_asset_edits_create_dto(Some(value))
}
pub fn parse_asset_face_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetFaceCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_FACE_CREATE_DTO, value)
}
pub fn validate_asset_face_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetFaceCreateDto, Vec<crate::ValidationIssue>> {
    parse_asset_face_create_dto(Some(value))
}
pub fn parse_asset_face_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetFaceDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_FACE_DELETE_DTO, value)
}
pub fn validate_asset_face_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetFaceDeleteDto, Vec<crate::ValidationIssue>> {
    parse_asset_face_delete_dto(Some(value))
}
pub fn parse_asset_face_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetFaceUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_FACE_UPDATE_DTO, value)
}
pub fn validate_asset_face_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetFaceUpdateDto, Vec<crate::ValidationIssue>> {
    parse_asset_face_update_dto(Some(value))
}
pub fn parse_asset_ids_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetIdsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_IDS_DTO, value)
}
pub fn validate_asset_ids_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetIdsDto, Vec<crate::ValidationIssue>> {
    parse_asset_ids_dto(Some(value))
}
pub fn parse_asset_jobs_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetJobsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_JOBS_DTO, value)
}
pub fn validate_asset_jobs_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetJobsDto, Vec<crate::ValidationIssue>> {
    parse_asset_jobs_dto(Some(value))
}
pub fn parse_asset_metadata_bulk_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetMetadataBulkDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_METADATA_BULK_DELETE_DTO, value)
}
pub fn validate_asset_metadata_bulk_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetMetadataBulkDeleteDto, Vec<crate::ValidationIssue>> {
    parse_asset_metadata_bulk_delete_dto(Some(value))
}
pub fn parse_asset_metadata_bulk_upsert_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetMetadataBulkUpsertDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_METADATA_BULK_UPSERT_DTO, value)
}
pub fn validate_asset_metadata_bulk_upsert_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetMetadataBulkUpsertDto, Vec<crate::ValidationIssue>> {
    parse_asset_metadata_bulk_upsert_dto(Some(value))
}
pub fn parse_asset_metadata_upsert_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AssetMetadataUpsertDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ASSET_METADATA_UPSERT_DTO, value)
}
pub fn validate_asset_metadata_upsert_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AssetMetadataUpsertDto, Vec<crate::ValidationIssue>> {
    parse_asset_metadata_upsert_dto(Some(value))
}
pub fn parse_auth_code_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AuthCodeCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(AUTH_CODE_CREATE_DTO, value)
}
pub fn validate_auth_code_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AuthCodeCreateDto, Vec<crate::ValidationIssue>> {
    parse_auth_code_create_dto(Some(value))
}
pub fn parse_auth_code_exchange_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::AuthCodeExchangeDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(AUTH_CODE_EXCHANGE_DTO, value)
}
pub fn validate_auth_code_exchange_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::AuthCodeExchangeDto, Vec<crate::ValidationIssue>> {
    parse_auth_code_exchange_dto(Some(value))
}
pub fn parse_bulk_ids_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::BulkIdsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(BULK_IDS_DTO, value)
}
pub fn validate_bulk_ids_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::BulkIdsDto, Vec<crate::ValidationIssue>> {
    parse_bulk_ids_dto(Some(value))
}
pub fn parse_change_password_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ChangePasswordDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(CHANGE_PASSWORD_DTO, value)
}
pub fn validate_change_password_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ChangePasswordDto, Vec<crate::ValidationIssue>> {
    parse_change_password_dto(Some(value))
}
pub fn parse_cluster_group_request_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ClusterGroupRequestCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(CLUSTER_GROUP_REQUEST_CREATE_DTO, value)
}
pub fn validate_cluster_group_request_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ClusterGroupRequestCreateDto, Vec<crate::ValidationIssue>> {
    parse_cluster_group_request_create_dto(Some(value))
}
pub fn parse_create_album_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::CreateAlbumDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(CREATE_ALBUM_DTO, value)
}
pub fn validate_create_album_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::CreateAlbumDto, Vec<crate::ValidationIssue>> {
    parse_create_album_dto(Some(value))
}
pub fn parse_create_library_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::CreateLibraryDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(CREATE_LIBRARY_DTO, value)
}
pub fn validate_create_library_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::CreateLibraryDto, Vec<crate::ValidationIssue>> {
    parse_create_library_dto(Some(value))
}
pub fn parse_database_backup_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::DatabaseBackupDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(DATABASE_BACKUP_DELETE_DTO, value)
}
pub fn validate_database_backup_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::DatabaseBackupDeleteDto, Vec<crate::ValidationIssue>> {
    parse_database_backup_delete_dto(Some(value))
}
pub fn parse_download_archive_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::DownloadArchiveDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(DOWNLOAD_ARCHIVE_DTO, value)
}
pub fn validate_download_archive_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::DownloadArchiveDto, Vec<crate::ValidationIssue>> {
    parse_download_archive_dto(Some(value))
}
pub fn parse_download_info_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::DownloadInfoDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(DOWNLOAD_INFO_DTO, value)
}
pub fn validate_download_info_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::DownloadInfoDto, Vec<crate::ValidationIssue>> {
    parse_download_info_dto(Some(value))
}
pub fn parse_duplicate_resolve_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::DuplicateResolveDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(DUPLICATE_RESOLVE_DTO, value)
}
pub fn validate_duplicate_resolve_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::DuplicateResolveDto, Vec<crate::ValidationIssue>> {
    parse_duplicate_resolve_dto(Some(value))
}
pub fn parse_face_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::FaceDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(FACE_DTO, value)
}
pub fn validate_face_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::FaceDto, Vec<crate::ValidationIssue>> {
    parse_face_dto(Some(value))
}
pub fn parse_job_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::JobCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(JOB_CREATE_DTO, value)
}
pub fn validate_job_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::JobCreateDto, Vec<crate::ValidationIssue>> {
    parse_job_create_dto(Some(value))
}
pub fn parse_license_key_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::LicenseKeyDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(LICENSE_KEY_DTO, value)
}
pub fn validate_license_key_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::LicenseKeyDto, Vec<crate::ValidationIssue>> {
    parse_license_key_dto(Some(value))
}
pub fn parse_login_credential_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::LoginCredentialDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(LOGIN_CREDENTIAL_DTO, value)
}
pub fn validate_login_credential_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::LoginCredentialDto, Vec<crate::ValidationIssue>> {
    parse_login_credential_dto(Some(value))
}
pub fn parse_maintenance_login_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::MaintenanceLoginDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(MAINTENANCE_LOGIN_DTO, value)
}
pub fn validate_maintenance_login_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::MaintenanceLoginDto, Vec<crate::ValidationIssue>> {
    parse_maintenance_login_dto(Some(value))
}
pub fn parse_memory_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::MemoryCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(MEMORY_CREATE_DTO, value)
}
pub fn validate_memory_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::MemoryCreateDto, Vec<crate::ValidationIssue>> {
    parse_memory_create_dto(Some(value))
}
pub fn parse_memory_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::MemoryUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(MEMORY_UPDATE_DTO, value)
}
pub fn validate_memory_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::MemoryUpdateDto, Vec<crate::ValidationIssue>> {
    parse_memory_update_dto(Some(value))
}
pub fn parse_merge_person_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::MergePersonDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(MERGE_PERSON_DTO, value)
}
pub fn validate_merge_person_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::MergePersonDto, Vec<crate::ValidationIssue>> {
    parse_merge_person_dto(Some(value))
}
pub fn parse_metadata_search_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::MetadataSearchDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(METADATA_SEARCH_DTO, value)
}
pub fn validate_metadata_search_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::MetadataSearchDto, Vec<crate::ValidationIssue>> {
    parse_metadata_search_dto(Some(value))
}
pub fn parse_notification_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::NotificationCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(NOTIFICATION_CREATE_DTO, value)
}
pub fn validate_notification_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::NotificationCreateDto, Vec<crate::ValidationIssue>> {
    parse_notification_create_dto(Some(value))
}
pub fn parse_notification_delete_all_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::NotificationDeleteAllDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(NOTIFICATION_DELETE_ALL_DTO, value)
}
pub fn validate_notification_delete_all_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::NotificationDeleteAllDto, Vec<crate::ValidationIssue>> {
    parse_notification_delete_all_dto(Some(value))
}
pub fn parse_notification_update_all_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::NotificationUpdateAllDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(NOTIFICATION_UPDATE_ALL_DTO, value)
}
pub fn validate_notification_update_all_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::NotificationUpdateAllDto, Vec<crate::ValidationIssue>> {
    parse_notification_update_all_dto(Some(value))
}
pub fn parse_notification_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::NotificationUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(NOTIFICATION_UPDATE_DTO, value)
}
pub fn validate_notification_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::NotificationUpdateDto, Vec<crate::ValidationIssue>> {
    parse_notification_update_dto(Some(value))
}
pub fn parse_o_auth_backchannel_logout_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::OAuthBackchannelLogoutDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(O_AUTH_BACKCHANNEL_LOGOUT_DTO, value)
}
pub fn validate_o_auth_backchannel_logout_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::OAuthBackchannelLogoutDto, Vec<crate::ValidationIssue>> {
    parse_o_auth_backchannel_logout_dto(Some(value))
}
pub fn parse_o_auth_callback_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::OAuthCallbackDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(O_AUTH_CALLBACK_DTO, value)
}
pub fn validate_o_auth_callback_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::OAuthCallbackDto, Vec<crate::ValidationIssue>> {
    parse_o_auth_callback_dto(Some(value))
}
pub fn parse_o_auth_config_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::OAuthConfigDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(O_AUTH_CONFIG_DTO, value)
}
pub fn validate_o_auth_config_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::OAuthConfigDto, Vec<crate::ValidationIssue>> {
    parse_o_auth_config_dto(Some(value))
}
pub fn parse_onboarding_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::OnboardingDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(ONBOARDING_DTO, value)
}
pub fn validate_onboarding_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::OnboardingDto, Vec<crate::ValidationIssue>> {
    parse_onboarding_dto(Some(value))
}
pub fn parse_partner_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PartnerCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PARTNER_CREATE_DTO, value)
}
pub fn validate_partner_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PartnerCreateDto, Vec<crate::ValidationIssue>> {
    parse_partner_create_dto(Some(value))
}
pub fn parse_partner_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PartnerUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PARTNER_UPDATE_DTO, value)
}
pub fn validate_partner_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PartnerUpdateDto, Vec<crate::ValidationIssue>> {
    parse_partner_update_dto(Some(value))
}
pub fn parse_passkey_authentication_finish_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PasskeyAuthenticationFinishDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PASSKEY_AUTHENTICATION_FINISH_DTO, value)
}
pub fn validate_passkey_authentication_finish_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PasskeyAuthenticationFinishDto, Vec<crate::ValidationIssue>> {
    parse_passkey_authentication_finish_dto(Some(value))
}
pub fn parse_passkey_registration_finish_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PasskeyRegistrationFinishDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PASSKEY_REGISTRATION_FINISH_DTO, value)
}
pub fn validate_passkey_registration_finish_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PasskeyRegistrationFinishDto, Vec<crate::ValidationIssue>> {
    parse_passkey_registration_finish_dto(Some(value))
}
pub fn parse_passkey_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PasskeyUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PASSKEY_UPDATE_DTO, value)
}
pub fn validate_passkey_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PasskeyUpdateDto, Vec<crate::ValidationIssue>> {
    parse_passkey_update_dto(Some(value))
}
pub fn parse_people_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PeopleDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PEOPLE_DELETE_DTO, value)
}
pub fn validate_people_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PeopleDeleteDto, Vec<crate::ValidationIssue>> {
    parse_people_delete_dto(Some(value))
}
pub fn parse_people_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PeopleUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PEOPLE_UPDATE_DTO, value)
}
pub fn validate_people_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PeopleUpdateDto, Vec<crate::ValidationIssue>> {
    parse_people_update_dto(Some(value))
}
pub fn parse_people_users_upsert_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PeopleUsersUpsertDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PEOPLE_USERS_UPSERT_DTO, value)
}
pub fn validate_people_users_upsert_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PeopleUsersUpsertDto, Vec<crate::ValidationIssue>> {
    parse_people_users_upsert_dto(Some(value))
}
pub fn parse_person_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PersonCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PERSON_CREATE_DTO, value)
}
pub fn validate_person_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PersonCreateDto, Vec<crate::ValidationIssue>> {
    parse_person_create_dto(Some(value))
}
pub fn parse_person_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PersonDeleteDto, Vec<crate::ValidationIssue>> {
    match value {
        Some(value) => crate::zod::parse_opt(PERSON_DELETE_DTO, Some(value)),
        None => {
            let fallback: ::serde_json::Value = ::serde_json::from_str("{}").unwrap_or_default();
            crate::zod::parse_opt(PERSON_DELETE_DTO, Some(&fallback))
        }
    }
}
pub fn validate_person_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PersonDeleteDto, Vec<crate::ValidationIssue>> {
    parse_person_delete_dto(Some(value))
}
pub fn parse_person_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PersonUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PERSON_UPDATE_DTO, value)
}
pub fn validate_person_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PersonUpdateDto, Vec<crate::ValidationIssue>> {
    parse_person_update_dto(Some(value))
}
pub fn parse_person_users_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PersonUsersDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PERSON_USERS_DELETE_DTO, value)
}
pub fn validate_person_users_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PersonUsersDeleteDto, Vec<crate::ValidationIssue>> {
    parse_person_users_delete_dto(Some(value))
}
pub fn parse_pin_code_change_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PinCodeChangeDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PIN_CODE_CHANGE_DTO, value)
}
pub fn validate_pin_code_change_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PinCodeChangeDto, Vec<crate::ValidationIssue>> {
    parse_pin_code_change_dto(Some(value))
}
pub fn parse_pin_code_reset_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PinCodeResetDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PIN_CODE_RESET_DTO, value)
}
pub fn validate_pin_code_reset_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PinCodeResetDto, Vec<crate::ValidationIssue>> {
    parse_pin_code_reset_dto(Some(value))
}
pub fn parse_pin_code_setup_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::PinCodeSetupDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(PIN_CODE_SETUP_DTO, value)
}
pub fn validate_pin_code_setup_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::PinCodeSetupDto, Vec<crate::ValidationIssue>> {
    parse_pin_code_setup_dto(Some(value))
}
pub fn parse_queue_command_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::QueueCommandDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(QUEUE_COMMAND_DTO, value)
}
pub fn validate_queue_command_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::QueueCommandDto, Vec<crate::ValidationIssue>> {
    parse_queue_command_dto(Some(value))
}
pub fn parse_queue_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::QueueDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(QUEUE_DELETE_DTO, value)
}
pub fn validate_queue_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::QueueDeleteDto, Vec<crate::ValidationIssue>> {
    parse_queue_delete_dto(Some(value))
}
pub fn parse_queue_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::QueueUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(QUEUE_UPDATE_DTO, value)
}
pub fn validate_queue_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::QueueUpdateDto, Vec<crate::ValidationIssue>> {
    parse_queue_update_dto(Some(value))
}
pub fn parse_random_search_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::RandomSearchDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(RANDOM_SEARCH_DTO, value)
}
pub fn validate_random_search_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::RandomSearchDto, Vec<crate::ValidationIssue>> {
    parse_random_search_dto(Some(value))
}
pub fn parse_session_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SessionCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SESSION_CREATE_DTO, value)
}
pub fn validate_session_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SessionCreateDto, Vec<crate::ValidationIssue>> {
    parse_session_create_dto(Some(value))
}
pub fn parse_session_unlock_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SessionUnlockDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SESSION_UNLOCK_DTO, value)
}
pub fn validate_session_unlock_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SessionUnlockDto, Vec<crate::ValidationIssue>> {
    parse_session_unlock_dto(Some(value))
}
pub fn parse_session_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SessionUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SESSION_UPDATE_DTO, value)
}
pub fn validate_session_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SessionUpdateDto, Vec<crate::ValidationIssue>> {
    parse_session_update_dto(Some(value))
}
pub fn parse_set_maintenance_mode_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SetMaintenanceModeDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SET_MAINTENANCE_MODE_DTO, value)
}
pub fn validate_set_maintenance_mode_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SetMaintenanceModeDto, Vec<crate::ValidationIssue>> {
    parse_set_maintenance_mode_dto(Some(value))
}
pub fn parse_shared_link_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SharedLinkCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SHARED_LINK_CREATE_DTO, value)
}
pub fn validate_shared_link_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SharedLinkCreateDto, Vec<crate::ValidationIssue>> {
    parse_shared_link_create_dto(Some(value))
}
pub fn parse_shared_link_edit_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SharedLinkEditDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SHARED_LINK_EDIT_DTO, value)
}
pub fn validate_shared_link_edit_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SharedLinkEditDto, Vec<crate::ValidationIssue>> {
    parse_shared_link_edit_dto(Some(value))
}
pub fn parse_shared_link_login_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SharedLinkLoginDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SHARED_LINK_LOGIN_DTO, value)
}
pub fn validate_shared_link_login_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SharedLinkLoginDto, Vec<crate::ValidationIssue>> {
    parse_shared_link_login_dto(Some(value))
}
pub fn parse_sign_up_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SignUpDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SIGN_UP_DTO, value)
}
pub fn validate_sign_up_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SignUpDto, Vec<crate::ValidationIssue>> {
    parse_sign_up_dto(Some(value))
}
pub fn parse_smart_search_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SmartSearchDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SMART_SEARCH_DTO, value)
}
pub fn validate_smart_search_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SmartSearchDto, Vec<crate::ValidationIssue>> {
    parse_smart_search_dto(Some(value))
}
pub fn parse_stack_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::StackCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(STACK_CREATE_DTO, value)
}
pub fn validate_stack_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::StackCreateDto, Vec<crate::ValidationIssue>> {
    parse_stack_create_dto(Some(value))
}
pub fn parse_stack_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::StackUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(STACK_UPDATE_DTO, value)
}
pub fn validate_stack_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::StackUpdateDto, Vec<crate::ValidationIssue>> {
    parse_stack_update_dto(Some(value))
}
pub fn parse_statistics_search_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::StatisticsSearchDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(STATISTICS_SEARCH_DTO, value)
}
pub fn validate_statistics_search_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::StatisticsSearchDto, Vec<crate::ValidationIssue>> {
    parse_statistics_search_dto(Some(value))
}
pub fn parse_storage_template_preview_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::StorageTemplatePreviewDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(STORAGE_TEMPLATE_PREVIEW_DTO, value)
}
pub fn validate_storage_template_preview_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::StorageTemplatePreviewDto, Vec<crate::ValidationIssue>> {
    parse_storage_template_preview_dto(Some(value))
}
pub fn parse_sync_ack_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SyncAckDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SYNC_ACK_DELETE_DTO, value)
}
pub fn validate_sync_ack_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SyncAckDeleteDto, Vec<crate::ValidationIssue>> {
    parse_sync_ack_delete_dto(Some(value))
}
pub fn parse_sync_ack_set_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SyncAckSetDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SYNC_ACK_SET_DTO, value)
}
pub fn validate_sync_ack_set_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SyncAckSetDto, Vec<crate::ValidationIssue>> {
    parse_sync_ack_set_dto(Some(value))
}
pub fn parse_sync_stream_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::SyncStreamDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(SYNC_STREAM_DTO, value)
}
pub fn validate_sync_stream_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::SyncStreamDto, Vec<crate::ValidationIssue>> {
    parse_sync_stream_dto(Some(value))
}
pub fn parse_tag_bulk_assets_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TagBulkAssetsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TAG_BULK_ASSETS_DTO, value)
}
pub fn validate_tag_bulk_assets_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TagBulkAssetsDto, Vec<crate::ValidationIssue>> {
    parse_tag_bulk_assets_dto(Some(value))
}
pub fn parse_tag_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TagCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TAG_CREATE_DTO, value)
}
pub fn validate_tag_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TagCreateDto, Vec<crate::ValidationIssue>> {
    parse_tag_create_dto(Some(value))
}
pub fn parse_tag_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TagUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TAG_UPDATE_DTO, value)
}
pub fn validate_tag_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TagUpdateDto, Vec<crate::ValidationIssue>> {
    parse_tag_update_dto(Some(value))
}
pub fn parse_tag_upsert_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TagUpsertDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TAG_UPSERT_DTO, value)
}
pub fn validate_tag_upsert_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TagUpsertDto, Vec<crate::ValidationIssue>> {
    parse_tag_upsert_dto(Some(value))
}
pub fn parse_tags_for_assets_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TagsForAssetsDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TAGS_FOR_ASSETS_DTO, value)
}
pub fn validate_tags_for_assets_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TagsForAssetsDto, Vec<crate::ValidationIssue>> {
    parse_tags_for_assets_dto(Some(value))
}
pub fn parse_template_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::TemplateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(TEMPLATE_DTO, value)
}
pub fn validate_template_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::TemplateDto, Vec<crate::ValidationIssue>> {
    parse_template_dto(Some(value))
}
pub fn parse_update_album_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UpdateAlbumDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(UPDATE_ALBUM_DTO, value)
}
pub fn validate_update_album_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UpdateAlbumDto, Vec<crate::ValidationIssue>> {
    parse_update_album_dto(Some(value))
}
pub fn parse_update_album_user_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UpdateAlbumUserDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(UPDATE_ALBUM_USER_DTO, value)
}
pub fn validate_update_album_user_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UpdateAlbumUserDto, Vec<crate::ValidationIssue>> {
    parse_update_album_user_dto(Some(value))
}
pub fn parse_update_asset_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UpdateAssetDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(UPDATE_ASSET_DTO, value)
}
pub fn validate_update_asset_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UpdateAssetDto, Vec<crate::ValidationIssue>> {
    parse_update_asset_dto(Some(value))
}
pub fn parse_update_library_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UpdateLibraryDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(UPDATE_LIBRARY_DTO, value)
}
pub fn validate_update_library_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UpdateLibraryDto, Vec<crate::ValidationIssue>> {
    parse_update_library_dto(Some(value))
}
pub fn parse_user_admin_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UserAdminCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(USER_ADMIN_CREATE_DTO, value)
}
pub fn validate_user_admin_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UserAdminCreateDto, Vec<crate::ValidationIssue>> {
    parse_user_admin_create_dto(Some(value))
}
pub fn parse_user_admin_delete_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UserAdminDeleteDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(USER_ADMIN_DELETE_DTO, value)
}
pub fn validate_user_admin_delete_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UserAdminDeleteDto, Vec<crate::ValidationIssue>> {
    parse_user_admin_delete_dto(Some(value))
}
pub fn parse_user_admin_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UserAdminUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(USER_ADMIN_UPDATE_DTO, value)
}
pub fn validate_user_admin_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UserAdminUpdateDto, Vec<crate::ValidationIssue>> {
    parse_user_admin_update_dto(Some(value))
}
pub fn parse_user_preferences_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UserPreferencesUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(USER_PREFERENCES_UPDATE_DTO, value)
}
pub fn validate_user_preferences_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UserPreferencesUpdateDto, Vec<crate::ValidationIssue>> {
    parse_user_preferences_update_dto(Some(value))
}
pub fn parse_user_update_me_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::UserUpdateMeDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(USER_UPDATE_ME_DTO, value)
}
pub fn validate_user_update_me_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::UserUpdateMeDto, Vec<crate::ValidationIssue>> {
    parse_user_update_me_dto(Some(value))
}
pub fn parse_validate_library_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::ValidateLibraryDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(VALIDATE_LIBRARY_DTO, value)
}
pub fn validate_validate_library_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::ValidateLibraryDto, Vec<crate::ValidationIssue>> {
    parse_validate_library_dto(Some(value))
}
pub fn parse_workflow_create_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::WorkflowCreateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(WORKFLOW_CREATE_DTO, value)
}
pub fn validate_workflow_create_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::WorkflowCreateDto, Vec<crate::ValidationIssue>> {
    parse_workflow_create_dto(Some(value))
}
pub fn parse_workflow_update_dto(
    value: Option<&::serde_json::Value>,
) -> Result<crate::generated::types::WorkflowUpdateDto, Vec<crate::ValidationIssue>> {
    crate::zod::parse_opt(WORKFLOW_UPDATE_DTO, value)
}
pub fn validate_workflow_update_dto(
    value: &::serde_json::Value,
) -> Result<crate::generated::types::WorkflowUpdateDto, Vec<crate::ValidationIssue>> {
    parse_workflow_update_dto(Some(value))
}
pub fn parse_multipart_asset_media_create_dto(
    fields: &[(String, String)],
) -> Result<crate::generated::types::AssetMediaCreateDto, Vec<crate::ValidationIssue>> {
    crate::form::parse_multipart(ASSET_MEDIA_CREATE_DTO, fields)
}
