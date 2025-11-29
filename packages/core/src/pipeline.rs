use crate::plugins::{EditorPlugin, Plugin};
use crate::ui::{App, Heiwa};
use std::io;

pub struct Pipeline {
    plugin_system: EditorPlugin,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            plugin_system: EditorPlugin::new(),
        }
    }

    pub fn preload(&mut self) -> io::Result<()> {
        Ok(self.plugin_system.initialize()?)
    }

    pub fn run(&mut self) -> io::Result<()> {
        self.preload()?;
        self.plugin_system.load();

        let heiwa_ui: Heiwa = Heiwa::new();

        heiwa_ui.run();

        Ok(())
    }
}
