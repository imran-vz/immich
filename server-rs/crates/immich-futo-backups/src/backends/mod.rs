pub mod local;
pub mod yucca;

use std::sync::Arc;

use serde_json::Value;

use crate::Orchestrator;
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::restic::AbortSignal;

pub use local::LocalBackend;
pub use yucca::YuccaBackend;

pub type TrafficCounter = Arc<dyn Fn() -> Option<f64> + Send + Sync>;

#[derive(Clone)]
pub struct S3Backend {
    pub configuration: Value,
}

fn not_implemented() -> FutoError {
    FutoError::error("Method not implemented.")
}

fn not_capable() -> FutoError {
    FutoError::error("not capable")
}

#[derive(Clone)]
pub enum Backend {
    Local(LocalBackend),
    S3(S3Backend),
    Yucca(YuccaBackend),
}

impl Backend {
    pub fn create(orchestrator: &Orchestrator, configuration: &Value) -> Option<Self> {
        match js::get_str(configuration, "type") {
            Some("yucca") => Some(Backend::Yucca(YuccaBackend::new(orchestrator, configuration.clone()))),
            Some("local") => Some(Backend::Local(LocalBackend::new(configuration.clone()))),
            Some("s3") => Some(Backend::S3(S3Backend {
                configuration: configuration.clone(),
            })),
            _ => None,
        }
    }

    pub fn configuration(&self) -> &Value {
        match self {
            Backend::Local(backend) => &backend.configuration,
            Backend::S3(backend) => &backend.configuration,
            Backend::Yucca(backend) => &backend.configuration,
        }
    }

    pub fn is_yucca(&self) -> bool {
        matches!(self, Backend::Yucca(_))
    }

    pub fn is_backup_capable(&self) -> bool {
        true
    }

    pub fn is_metrics_capable(&self) -> bool {
        matches!(self, Backend::Yucca(_))
    }

    pub fn is_delete_capable(&self) -> bool {
        matches!(self, Backend::Local(_))
    }

    pub fn is_signed_out(&self) -> bool {
        match self {
            Backend::Yucca(backend) => backend.is_signed_out(),
            _ => false,
        }
    }

    pub async fn verify_session(&self, signal: Option<&AbortSignal>) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => backend.verify_session(signal).await,
            _ => Ok(()),
        }
    }

    pub async fn check_online(&self) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => backend.check_online().await,
            _ => Ok(()),
        }
    }

    pub async fn create_repository(&self, dto: &Value) -> FutoResult<Value> {
        match self {
            Backend::Local(backend) => backend.create_repository(dto).await,
            Backend::S3(_) => Err(not_implemented()),
            Backend::Yucca(backend) => backend.create_repository(dto).await,
        }
    }

    pub async fn update_repository(&self, id: &str, dto: &Value) -> FutoResult<Value> {
        match self {
            Backend::Local(backend) => backend.update_repository(id, dto).await,
            Backend::S3(_) => Err(not_implemented()),
            Backend::Yucca(backend) => backend.update_repository(id, dto).await,
        }
    }

    pub async fn get_repository(&self, id: &str) -> FutoResult<Value> {
        match self {
            Backend::Local(backend) => backend.get_repository(id).await,
            Backend::S3(_) => Err(not_implemented()),
            Backend::Yucca(backend) => backend.get_repository(id).await,
        }
    }

    pub async fn get_repositories(&self) -> FutoResult<Value> {
        match self {
            Backend::Local(backend) => backend.get_repositories().await,
            Backend::S3(_) => Err(not_implemented()),
            Backend::Yucca(backend) => backend.get_repositories().await,
        }
    }

    pub async fn delete_repository(&self, id: &str) -> FutoResult<()> {
        match self {
            Backend::Local(backend) => backend.delete_repository(id).await,
            Backend::S3(_) => Err(not_implemented()),
            Backend::Yucca(_) => Ok(()),
        }
    }

    pub async fn create_ticket(&self, dto: &Value) -> FutoResult<Value> {
        match self {
            Backend::Yucca(backend) => backend.create_ticket(dto).await,
            _ => Err(FutoError::error("Invalid backend for method")),
        }
    }

    pub async fn get_restic_endpoint(&self, id: &str) -> FutoResult<String> {
        match self {
            Backend::Local(backend) => backend.repository_path(id).map(|path| path.to_string_lossy().into_owned()),
            Backend::S3(backend) => Ok(format!(
                "s3:{}/{id}",
                backend.configuration.get("endpoint").map(js::to_string).unwrap_or_else(|| "undefined".to_owned())
            )),
            Backend::Yucca(backend) => backend.get_restic_endpoint(id).await,
        }
    }

    pub async fn get_traffic_counter(&self, id: &str) -> FutoResult<Option<TrafficCounter>> {
        match self {
            Backend::Yucca(backend) => backend.get_traffic_counter(id).await,
            _ => Ok(None),
        }
    }

    pub async fn get_traffic_source(&self, id: &str) -> FutoResult<Option<yucca::TrafficSource>> {
        match self {
            Backend::Yucca(backend) => backend.get_traffic_source(id).await,
            _ => Ok(None),
        }
    }

    pub fn submit_metric_backup_start(&self, id: &str) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => {
                backend.submit_metric_backup_start(id);
                Ok(())
            }
            _ => Err(not_capable()),
        }
    }

    pub fn submit_metric_backup_end(&self, id: &str, status: &str, duration_ms: f64) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => {
                backend.submit_metric_backup_end(id, status, duration_ms);
                Ok(())
            }
            _ => Err(not_capable()),
        }
    }

    pub fn submit_metric_repository_size(&self, id: &str, size: f64) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => {
                backend.submit_metric_repository_size(id, size);
                Ok(())
            }
            _ => Err(not_capable()),
        }
    }

    pub async fn report_schedule(&self, id: &str, schedule: &Value) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => backend.report_schedule(id, schedule).await,
            _ => Err(not_capable()),
        }
    }

    pub fn submit_structured_log(&self, summary: &str, data: Value) -> FutoResult<()> {
        match self {
            Backend::Yucca(backend) => {
                backend.submit_structured_log(summary, data);
                Ok(())
            }
            _ => Err(not_capable()),
        }
    }
}
