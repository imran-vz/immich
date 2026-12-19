use std::sync::LazyLock;

use immich_openapi::ServerVersionResponseDto;

pub const SERVER_FEATURE_LEVEL: i64 = 5;

pub const SERVER_VERSION: &str = env!("IMMICH_SERVER_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: i64,
    pub minor: i64,
    pub patch: i64,
    pub prerelease: Vec<String>,
}

impl SemVer {
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim().trim_start_matches('v');
        let (core, prerelease) = match value.split_once('-') {
            Some((core, rest)) => (core, rest.split('+').next().unwrap_or_default()),
            None => (value.split('+').next().unwrap_or_default(), ""),
        };
        let mut parts = core.split('.').map(str::parse::<i64>);
        let major = parts.next()?.ok()?;
        let minor = parts.next()?.ok()?;
        let patch = parts.next()?.ok()?;
        if parts.next().is_some() {
            return None;
        }
        let prerelease = if prerelease.is_empty() {
            Vec::new()
        } else {
            prerelease.split('.').map(str::to_owned).collect()
        };
        Some(Self {
            major,
            minor,
            patch,
            prerelease,
        })
    }

    pub fn to_response(&self) -> ServerVersionResponseDto {
        ServerVersionResponseDto {
            major: self.major,
            minor: self.minor,
            patch: self.patch,
            prerelease: self
                .prerelease
                .get(1)
                .and_then(|value| value.parse::<i64>().ok()),
            feature_level: SERVER_FEATURE_LEVEL,
        }
    }
}

static PARSED: LazyLock<SemVer> = LazyLock::new(|| {
    SemVer::parse(SERVER_VERSION).unwrap_or(SemVer {
        major: 0,
        minor: 0,
        patch: 0,
        prerelease: Vec::new(),
    })
});

pub fn server_version() -> &'static SemVer {
    &PARSED
}

pub fn server_version_response() -> ServerVersionResponseDto {
    PARSED.to_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prerelease() {
        let parsed = SemVer::parse("4.0.0-rc.0");
        assert_eq!(
            parsed.as_ref().map(SemVer::to_response),
            Some(ServerVersionResponseDto {
                major: 4,
                minor: 0,
                patch: 0,
                prerelease: Some(0),
                feature_level: SERVER_FEATURE_LEVEL,
            })
        );
        let release = SemVer::parse("1.2.3").map(|v| v.to_response().prerelease);
        assert_eq!(release, Some(None));
    }
}
