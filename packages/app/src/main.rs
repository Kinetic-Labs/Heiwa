use std::{env, io};
use haiwa_core::Pipeline;

fn main() -> io::Result<()> {
    unsafe { env::set_var("RUST_LOG", "TRACE"); }

    pretty_env_logger::init();

    let mut pipeline: Pipeline = Pipeline::new();

    pipeline.run()
}
