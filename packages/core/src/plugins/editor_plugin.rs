use crate::plugins::plugin::Plugin;
use deno_core::error::CoreError;
use deno_core::{extension, op2};
use std::path::PathBuf;
use std::rc::Rc;
use std::{fs, io};
use log::{debug, error, info};
use tokio::runtime::Runtime;

pub struct EditorPlugin {
    runtime: Runtime,
}

impl Plugin for EditorPlugin {
    fn new() -> Self {
        Self {
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap(),
        }
    }

    fn initialize(&mut self) -> Result<(), io::Error> {
        match fs::create_dir_all("./plugins") {
            Ok(ok) => Ok(ok),
            Err(error) => Err(error),
        }
    }

    fn load(&mut self) {
        let plugins: Vec<PathBuf> = match fs::read_dir("./plugins") {
            Ok(ok) => ok.map(|entry| entry.unwrap().path()).collect(),
            Err(error) => panic!("Failed to read plugins directory: {}", error),
        };

        for plugin in plugins {
            debug!("Loading plugin: {}", plugin.display());

            if let Err(error) = self
                .runtime
                .block_on(self.exec_plugin(&plugin.display().to_string()))
            {
                eprintln!("error: {}", error);
            }
        }
    }

    async fn exec_plugin(&self, file_path: &str) -> Result<(), CoreError> {
        extension!(
            exec_plugin,
            ops = [op_info, op_error],
            esm_entry_point = "ext:exec_plugin/runtime.js",
            esm = [dir "src/plugins/scripting", "runtime.js"],
        );

        let main_module = deno_core::resolve_path(file_path, &std::env::current_dir()?)
            .expect("Failed to resolve plugin path");
        let mut js_runtime = deno_core::JsRuntime::new(deno_core::RuntimeOptions {
            module_loader: Some(Rc::new(deno_core::FsModuleLoader)),
            extensions: vec![exec_plugin::init()],
            ..Default::default()
        });

        let mod_id = js_runtime.load_main_es_module(&main_module).await?;
        let result = js_runtime.mod_evaluate(mod_id);
        js_runtime.run_event_loop(Default::default()).await?;

        result.await
    }
}

#[op2(fast)]
pub fn op_info(
    #[string] msg: &str,
) -> Result<(), io::Error> {
    info!("{}", msg);

    Ok(())
}

#[op2(fast)]
pub fn op_error(
    #[string] error: &str,
) -> Result<(), io::Error> {
    error!("{}", error);

    Ok(())
}