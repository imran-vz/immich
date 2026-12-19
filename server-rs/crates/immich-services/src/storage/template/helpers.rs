use handlebars::{
    BlockContext, Context, Handlebars, Helper, HelperDef, HelperResult, JsonValue, Output,
    RenderContext, RenderError, RenderErrorReason, Renderable, ScopedJson,
};

fn is_js_empty(value: &JsonValue) -> bool {
    match value {
        JsonValue::Null => true,
        JsonValue::Bool(flag) => !flag,
        JsonValue::String(text) => text.is_empty(),
        JsonValue::Array(items) => items.is_empty(),
        JsonValue::Number(number) => number.as_f64().is_some_and(f64::is_nan),
        JsonValue::Object(_) => false,
    }
}

fn param_value(h: &Helper<'_>, index: usize) -> JsonValue {
    h.param(index)
        .map(|param| param.value().clone())
        .unwrap_or(JsonValue::Null)
}

fn render_inverse<'reg: 'rc, 'rc>(
    h: &Helper<'rc>,
    r: &'reg Handlebars<'reg>,
    ctx: &'rc Context,
    rc: &mut RenderContext<'reg, 'rc>,
    out: &mut dyn Output,
) -> HelperResult {
    if let Some(template) = h.inverse() {
        template.render(r, ctx, rc, out)?;
    }
    Ok(())
}

fn render_with_base<'reg: 'rc, 'rc>(
    h: &Helper<'rc>,
    r: &'reg Handlebars<'reg>,
    ctx: &'rc Context,
    rc: &mut RenderContext<'reg, 'rc>,
    out: &mut dyn Output,
    block: BlockContext<'rc>,
) -> HelperResult {
    if let Some(template) = h.template() {
        rc.push_block(block);
        let result = template.render(r, ctx, rc, out);
        rc.pop_block();
        result?;
    }
    Ok(())
}

pub struct BlockHelperMissing;

impl HelperDef for BlockHelperMissing {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(value) = ctx.data().get(h.name()).cloned() else {
            return Err(RenderErrorReason::MissingVariable(Some(h.name().to_owned())).into());
        };
        match value {
            JsonValue::Bool(false) | JsonValue::Null => render_inverse(h, r, ctx, rc, out),
            JsonValue::Bool(true) => {
                if let Some(template) = h.template() {
                    template.render(r, ctx, rc, out)?;
                }
                Ok(())
            }
            JsonValue::Array(items) if items.is_empty() => render_inverse(h, r, ctx, rc, out),
            other => {
                let mut block = BlockContext::new();
                block.set_base_value(other);
                render_with_base(h, r, ctx, rc, out, block)
            }
        }
    }
}

pub struct JsWith;

impl HelperDef for JsWith {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let value = param_value(h, 0);
        if is_js_empty(&value) {
            return render_inverse(h, r, ctx, rc, out);
        }
        let mut block = BlockContext::new();
        block.set_base_value(value);
        render_with_base(h, r, ctx, rc, out, block)
    }
}

pub struct JsEach;

impl HelperDef for JsEach {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let items: Vec<(Option<String>, JsonValue)> = match param_value(h, 0) {
            JsonValue::Array(items) => items.into_iter().map(|item| (None, item)).collect(),
            JsonValue::Object(map) => map
                .into_iter()
                .map(|(key, item)| (Some(key), item))
                .collect(),
            _ => Vec::new(),
        };
        if items.is_empty() {
            return render_inverse(h, r, ctx, rc, out);
        }
        let last = items.len() - 1;
        for (index, (key, item)) in items.into_iter().enumerate() {
            let mut block = BlockContext::new();
            block.set_base_value(item);
            block.set_local_var("first", JsonValue::Bool(index == 0));
            block.set_local_var("last", JsonValue::Bool(index == last));
            block.set_local_var("index", JsonValue::from(index));
            match key {
                Some(key) => block.set_local_var("key", JsonValue::String(key)),
                None => block.set_local_var("key", JsonValue::from(index)),
            }
            render_with_base(h, r, ctx, rc, out, block)?;
        }
        Ok(())
    }
}

pub struct JsLookup;

impl HelperDef for JsLookup {
    fn call_inner<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
    ) -> Result<ScopedJson<'rc>, RenderError> {
        let found = match (param_value(h, 0), param_value(h, 1)) {
            (JsonValue::Object(map), JsonValue::String(key)) => map.get(&key).cloned(),
            (JsonValue::Object(map), JsonValue::Number(key)) => map.get(&key.to_string()).cloned(),
            (JsonValue::Array(items), JsonValue::Number(key)) => key
                .as_u64()
                .and_then(|index| usize::try_from(index).ok())
                .and_then(|index| items.get(index).cloned()),
            (JsonValue::Array(items), JsonValue::String(key)) => key
                .parse::<usize>()
                .ok()
                .and_then(|index| items.get(index).cloned()),
            _ => None,
        };
        Ok(ScopedJson::Derived(found.unwrap_or(JsonValue::Null)))
    }
}
