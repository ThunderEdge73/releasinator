use color_eyre::Result;

use crate::util::app::App;

mod util;
mod validation;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut app = App::new();
    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}
