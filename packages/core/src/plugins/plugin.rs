use deno_core::error::CoreError;
use std::io;

pub trait Plugin {
    fn new() -> Self;
    fn initialize(&mut self) -> Result<(), io::Error>;
    fn load(&mut self);
    async fn exec_plugin(&self, file_path: &str) -> Result<(), CoreError>;
}
