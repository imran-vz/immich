use futures::future::BoxFuture;
use http::Method;
use serde_json::{Map, Value};

use crate::Orchestrator;
use crate::backends::YuccaBackend;
use crate::cloud::client::{self, ApiOptions};
use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;

#[derive(Clone, Copy)]
pub enum BillingCall {
    Get,
    Countries,
    Checkout,
    CreateSubscription,
    ConfirmSubscription,
    StartPaymentMethod,
    ReplacePaymentMethod,
    FinishPaymentMethod,
}

async fn call(backend: &YuccaBackend, call: BillingCall, body: &Value) -> FutoResult<Value> {
    match call {
        BillingCall::Get => backend.get_billing().await,
        BillingCall::Countries => backend.get_billing_countries().await,
        BillingCall::Checkout => backend.start_checkout(body).await,
        BillingCall::CreateSubscription => backend.create_subscription(body).await,
        BillingCall::ConfirmSubscription => backend.confirm_subscription(body).await,
        BillingCall::StartPaymentMethod => backend.start_payment_method().await,
        BillingCall::ReplacePaymentMethod => backend.replace_payment_method(body).await,
        BillingCall::FinishPaymentMethod => backend.finish_payment_method(body).await,
    }
}

impl Orchestrator {
    pub async fn billing_pricing(&self) -> FutoResult<Value> {
        let web_url = match self.cloud_yucca_backend().await? {
            Some(cloud) => cloud.backend.get_base_url().await?,
            None => self.well_known.get_base_url().await?,
        };
        let pricing = client::get_billing_pricing(&ApiOptions::new(web_url.clone())).await?;
        let mut result = Value::Object(Map::new());
        js::spread(&mut result, &pricing);
        if let Some(object) = result.as_object_mut() {
            object.insert("webUrl".to_owned(), Value::String(web_url));
        }
        Ok(result)
    }

    pub async fn billing_proxy(
        &self,
        billing_call: BillingCall,
        body: Option<&Value>,
    ) -> FutoResult<Value> {
        let Some(cloud) = self.cloud_yucca_backend().await? else {
            return Err(FutoError::not_found("No FUTO Backups account is connected"));
        };
        let body = body.cloned().unwrap_or(Value::Null);
        call(&cloud.backend, billing_call, &body)
            .await
            .map_err(FutoError::explain_upstream)
    }
}

async fn handle(request: &mut HttpRequest, billing_call: BillingCall) -> HandlerResult {
    let body = request.body.clone();
    Ok(Reply::Json(
        request
            .orchestrator
            .billing_proxy(billing_call, body.as_ref())
            .await?,
    ))
}

fn get_billing(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::Get))
}

fn get_billing_pricing(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.billing_pricing().await?)) })
}

fn get_billing_countries(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::Countries))
}

fn start_checkout(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::Checkout))
}

fn create_subscription(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::CreateSubscription))
}

fn confirm_subscription(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::ConfirmSubscription))
}

fn start_payment_method(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::StartPaymentMethod))
}

fn replace_payment_method(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::ReplacePaymentMethod))
}

fn finish_payment_method(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(handle(request, BillingCall::FinishPaymentMethod))
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::GET,
            "/futo-backups/backend/billing",
            "getBilling",
            get_billing,
        ),
        route(
            Method::GET,
            "/futo-backups/backend/billing/pricing",
            "getBillingPricing",
            get_billing_pricing,
        ),
        route(
            Method::GET,
            "/futo-backups/backend/billing/countries",
            "getBillingCountries",
            get_billing_countries,
        ),
        route(
            Method::POST,
            "/futo-backups/backend/billing/checkout",
            "startCheckout",
            start_checkout,
        ),
        route(
            Method::POST,
            "/futo-backups/backend/billing/subscription",
            "createSubscription",
            create_subscription,
        )
        .status(200),
        route(
            Method::POST,
            "/futo-backups/backend/billing/subscription/confirm",
            "confirmSubscription",
            confirm_subscription,
        )
        .status(200),
        route(
            Method::POST,
            "/futo-backups/backend/billing/payment-method/start",
            "startPaymentMethod",
            start_payment_method,
        ),
        route(
            Method::POST,
            "/futo-backups/backend/billing/payment-method/replace",
            "replacePaymentMethod",
            replace_payment_method,
        )
        .status(200),
        route(
            Method::POST,
            "/futo-backups/backend/billing/payment-method/finish",
            "finishPaymentMethod",
            finish_payment_method,
        )
        .status(200),
    ]
}
