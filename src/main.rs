pub mod app;
pub mod ui;

use crate::app::App;
use ratatui;
use std::io;
use std::time::Duration;

const TICK_RATE: Duration = Duration::from_millis(500);
const HISTORY_LENGTH: usize = 120;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::new().run(terminal))?;

    Ok(())
}
