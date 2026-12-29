#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod blower_wheel;
#[allow(dead_code)]
mod common;
mod ducted_impeller;
mod nose_spinner;
mod propeller;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::{blower_wheel, ducted_impeller, nose_spinner, propeller};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            common::object(&params).map_err(from_plan)?;
            let result = match entry.as_str() {
                "propeller" => run_propeller(&params),
                "ducted-impeller" => run_impeller(&params),
                "blower-wheel" => run_blower(&params),
                "nose-spinner" => run_spinner(&params),
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() {
                let _ = commands::run("view.fit", "{}");
            }
            result
        }
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && step.part != common::NO_BODY
                && !call.get("targets").is_some()
                && !call.get("features").is_some()
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_propeller(params: &Value) -> Result<String, PluginError> {
        let r = propeller::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&propeller::steps(&r, x), vec!["Propeller".into()])?;
        Ok(propeller::reply(&r, first(&names)).to_string())
    }

    fn run_impeller(params: &Value) -> Result<String, PluginError> {
        let r = ducted_impeller::request(params).map_err(from_plan)?;
        let x = origin()?;
        let mut defs = vec!["EDF Rotor".into()];
        if r.include_shroud {
            defs.push("EDF Shroud".into());
        }
        let names = run_steps(&ducted_impeller::steps(&r, x), defs)?;
        Ok(ducted_impeller::reply(&r, &names).to_string())
    }

    fn run_blower(params: &Value) -> Result<String, PluginError> {
        let r = blower_wheel::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&blower_wheel::steps(&r, x), vec!["Blower Wheel".into()])?;
        Ok(blower_wheel::reply(&r, first(&names)).to_string())
    }

    fn run_spinner(params: &Value) -> Result<String, PluginError> {
        let r = nose_spinner::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&nose_spinner::steps(&r, x), vec!["Nose Spinner".into()])?;
        Ok(nose_spinner::reply(&r, first(&names)).to_string())
    }

    fn parse(reply: &str) -> Result<Value, PluginError> {
        serde_json::from_str(reply).map_err(|e| invalid("reply", e.to_string()))
    }

    fn created(reply: &str, default: &str) -> String {
        parse(reply)
            .ok()
            .and_then(|v| {
                v.get("body")
                    .and_then(Value::as_str)
                    .or_else(|| {
                        v.get("bodies")
                            .and_then(Value::as_array)
                            .and_then(|a| a.first())
                            .and_then(Value::as_str)
                    })
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| default.to_owned())
    }

    fn from_plan(err: PlanError) -> PluginError {
        match err {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &'static str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
