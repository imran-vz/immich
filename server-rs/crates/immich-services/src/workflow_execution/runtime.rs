use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use extism::{
    CompiledPlugin, CurrentPlugin, Function, Manifest, PTR, Plugin, PluginBuilder, UserData, Val,
    Wasm,
};
use immich_db::repos::plugin as plugin_repo;
use tokio::runtime::Handle;
use tokio::sync::Semaphore;
use uuid::Uuid;

use super::host::{self, HostFunction};
use crate::ctx::Ctx;

const LOG_TARGET: &str = "WorkflowExecutionService";
const MAX_INSTANCES: usize = 5;
const STUB_ERROR: &str = "Calling host functions is not allowed without setting methods[].hostFunctions=true in the plugin manifest";

#[derive(Clone)]
pub struct HostContext {
    pub ctx: Ctx,
    pub handle: Handle,
    pub allowed_hosts: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PluginKey {
    pub id: Uuid,
    pub host_functions: bool,
}

struct LoadedPlugin {
    label: String,
    compiled: CompiledPlugin,
    idle: Mutex<Vec<Plugin>>,
    permits: Semaphore,
}

static LOADED: LazyLock<tokio::sync::Mutex<HashMap<PluginKey, Arc<LoadedPlugin>>>> =
    LazyLock::new(|| tokio::sync::Mutex::new(HashMap::new()));

fn read_input(plugin: &mut CurrentPlugin, inputs: &[Val]) -> Result<Option<String>, extism::Error> {
    let Some(handle) = inputs
        .first()
        .and_then(|value| plugin.memory_from_val(value))
    else {
        return Ok(None);
    };
    Ok(Some(plugin.memory_str(handle)?.to_owned()))
}

fn host_function(function: HostFunction, enabled: bool) -> Function {
    Function::new(
        function.name(),
        [PTR],
        [PTR],
        UserData::new(()),
        move |plugin: &mut CurrentPlugin, inputs: &[Val], outputs: &mut [Val], _: UserData<()>| {
            if !enabled {
                return Err(extism::Error::msg(STUB_ERROR));
            }
            let input = read_input(plugin, inputs)?;
            let context = plugin.host_context::<HostContext>()?.clone();
            let response = context
                .handle
                .block_on(host::dispatch(&context, function, input));
            let handle = plugin.memory_new(&response)?;
            if let Some(output) = outputs.first_mut() {
                *output = plugin.memory_to_val(handle);
            }
            Ok(())
        },
    )
}

fn compile(wasm: Vec<u8>, host_functions: bool) -> Result<CompiledPlugin, extism::Error> {
    let functions = HostFunction::ALL
        .iter()
        .map(|function| host_function(*function, host_functions));
    CompiledPlugin::new(
        PluginBuilder::new(Manifest::new([Wasm::data(wasm)]))
            .with_wasi(true)
            .with_functions(functions),
    )
}

async fn load(ctx: &Ctx, key: PluginKey) -> anyhow::Result<Option<Arc<LoadedPlugin>>> {
    let mut loaded = LOADED.lock().await;
    if let Some(plugin) = loaded.get(&key) {
        return Ok(Some(plugin.clone()));
    }
    let Some(row) = plugin_repo::get_for_load_by_id(&ctx.db.jobs, key.id).await? else {
        return Ok(None);
    };
    if !row
        .methods
        .0
        .iter()
        .any(|method| method.host_functions == key.host_functions)
    {
        return Ok(None);
    }
    let label = if key.host_functions {
        format!("{}@{}/worker", row.name, row.version)
    } else {
        format!("{}@{}", row.name, row.version)
    };
    let host_functions = key.host_functions;
    let compiled =
        tokio::task::spawn_blocking(move || compile(row.wasm_bytes, host_functions)).await?;
    let compiled = match compiled {
        Ok(compiled) => compiled,
        Err(error) => {
            if host_functions {
                tracing::error!(target: LOG_TARGET, "Unable to load plugin with host functions {label} ({}): {error:#}", key.id);
            } else {
                tracing::error!(target: LOG_TARGET, "Unable to load plugin {label} ({}): {error:#}", key.id);
            }
            return Ok(None);
        }
    };
    if host_functions {
        tracing::info!(target: LOG_TARGET, "Loaded plugin with host functions: {label}");
    } else {
        tracing::info!(target: LOG_TARGET, "Loaded plugin: {label}");
    }
    let plugin = Arc::new(LoadedPlugin {
        label,
        compiled,
        idle: Mutex::new(Vec::new()),
        permits: Semaphore::new(MAX_INSTANCES),
    });
    loaded.insert(key, plugin.clone());
    Ok(Some(plugin))
}

pub async fn reset() {
    LOADED.lock().await.clear();
}

fn take_idle(plugin: &LoadedPlugin) -> Option<Plugin> {
    match plugin.idle.lock() {
        Ok(mut idle) => idle.pop(),
        Err(poisoned) => poisoned.into_inner().pop(),
    }
}

fn give_back(plugin: &LoadedPlugin, instance: Plugin) {
    match plugin.idle.lock() {
        Ok(mut idle) => idle.push(instance),
        Err(poisoned) => poisoned.into_inner().push(instance),
    }
}

pub async fn call_method(
    ctx: &Ctx,
    key: PluginKey,
    method_name: &str,
    input: String,
    allowed_hosts: Vec<String>,
) -> anyhow::Result<Option<serde_json::Value>> {
    let suffix = if key.host_functions { "/worker" } else { "" };
    let Some(plugin) = load(ctx, key).await? else {
        anyhow::bail!("No loaded plugin found for {}{suffix}", key.id);
    };
    let label = plugin.label.clone();
    let failure = |error: anyhow::Error| {
        error.context(format!("Plugin method call failed: {label}#{method_name}"))
    };
    let _permit = plugin
        .permits
        .acquire()
        .await
        .map_err(|error| failure(error.into()))?;
    let context = HostContext {
        ctx: ctx.clone(),
        handle: Handle::current(),
        allowed_hosts,
    };
    let method = method_name.to_owned();
    let worker = plugin.clone();
    let output = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let mut instance = match take_idle(&worker) {
            Some(instance) => instance,
            None => Plugin::new_from_compiled(&worker.compiled)?,
        };
        let output = instance
            .call_with_host_context::<&str, &[u8], HostContext>(&method, &input, context)
            .map(<[u8]>::to_vec);
        give_back(&worker, instance);
        output
    })
    .await
    .map_err(|error| failure(error.into()))?
    .map_err(failure)?;
    if output.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        serde_json::from_slice(&output).map_err(|error| failure(error.into()))?,
    ))
}
