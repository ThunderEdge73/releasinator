use std::collections::HashMap;

use color_eyre::Result;

use ratatui::{
    DefaultTerminal, Frame,
};

use crate::util::{event::{Event, EventHandler}, request::get_balatro_mod_categories};

#[derive(Debug, PartialEq, Eq)]
pub enum AppState {
    Main,
    Exit,
    Settings,
    FolderSelect,
    Publish,
}

#[derive(Debug)]
pub struct App {
    state: AppState,
    event_manager: EventHandler,
    is_connected_to_internet: bool,
    categories: HashMap<String, String>,
}

impl App {
    pub fn new() -> App {
        let categories = get_balatro_mod_categories();
        App {
            state: AppState::Main,
            event_manager: EventHandler::new(250),
            is_connected_to_internet: categories.is_some(),
            categories: categories.unwrap_or(HashMap::new()),
        }
    }
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while self.state != AppState::Exit {
            terminal.draw(|frame| {
                self.draw(frame);
            })?;
            match self.event_manager.next()? {
                Event::Tick => {}
                Event::Key(k) => {}
                Event::Mouse(m) => {
                    
                }
                Event::Resize(w, h) => {}
            }
        }
        Ok(())
    }
    pub fn draw(&self, frame: &mut Frame) {
        
    }
}

