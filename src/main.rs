pub mod app;

use std::time::Duration;
use std::io;
use ratatui;
use crate::app::App;

pub const TICK_RATE : Duration = Duration::from_millis(500);

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::new().run(terminal))?;

    Ok(())
}
