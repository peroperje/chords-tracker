mod audio;
mod config;
mod ui;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};
use std::{
    io,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use crate::{
    config::{AudioConfig, ChordReading},
    ui::ChordsWidget,
};

pub struct App {
    reading: ChordReading,
    config: Arc<Mutex<AudioConfig>>,
    history: Vec<String>,
    exit: bool,
}

impl App {
    pub fn new(config: Arc<Mutex<AudioConfig>>) -> Self {
        Self {
            reading: ChordReading::default(),
            config,
            history: Vec::new(),
            exit: false,
        }
    }

    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        rx: mpsc::Receiver<ChordReading>,
    ) -> io::Result<()> {
        while !self.exit {
            while let Ok(new_reading) = rx.try_recv() {
                if new_reading.is_active {
                    // Dodaj u istoriju samo ako se razlikuje od poslednjeg upisanog
                    if self.history.last() != Some(&new_reading.chord_name) {
                        self.history.push(new_reading.chord_name.clone());
                        // Čuvaj poslednjih 12 akorda da stane u jedan red
                        if self.history.len() > 12 {
                            self.history.remove(0);
                        }
                    }
                }
                self.reading = new_reading;
            }

            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let cfg = self.config.lock().unwrap().clone();
        let widget = ChordsWidget {
            reading: &self.reading,
            config: &cfg,
            history: &self.history,
        };
        frame.render_widget(widget, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == KeyEventKind::Press {
                    self.handle_key_event(key_event);
                }
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.exit = true,
            KeyCode::Char('c') | KeyCode::Char('C') => self.history.clear(),
            KeyCode::Up | KeyCode::Char('k') => {
                self.config.lock().unwrap().prev_param();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.config.lock().unwrap().next_param();
            }
            KeyCode::Left | KeyCode::Char('h') => {
                self.config.lock().unwrap().adjust(false);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.config.lock().unwrap().adjust(true);
            }
            _ => {}
        }
    }
}

fn main() -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    let config = Arc::new(Mutex::new(AudioConfig::default()));

    audio::start_audio_thread(tx, Arc::clone(&config));

    ratatui::run(|terminal| App::new(config).run(terminal, rx))
}
