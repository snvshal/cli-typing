use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::config::Config;
use crate::typing::{TypingMode, TypingState};

const TIMER_OPTIONS: &[u64] = &[15, 30, 60];
const MODE_OPTIONS: &[&str] = &["passage", "words"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Menu,
    Typing,
    Results,
}

pub struct App {
    pub screen: Screen,
    pub config: Config,
    pub typing: TypingState,
    pub menu_selection: usize,
    pub mode_idx: usize,
    pub timer_idx: usize,
    pub timer_remaining: f64,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let config = Config::load();
        let mode_idx = MODE_OPTIONS
            .iter()
            .position(|&m| m == config.mode)
            .unwrap_or(0);
        let timer_idx = TIMER_OPTIONS
            .iter()
            .position(|&t| t == config.timer_duration)
            .unwrap_or(1);

        App {
            screen: Screen::Menu,
            config,
            typing: TypingState::new(TypingMode::from_str(MODE_OPTIONS[mode_idx])),
            menu_selection: 0,
            mode_idx,
            timer_idx,
            timer_remaining: TIMER_OPTIONS[timer_idx] as f64,
            should_quit: false,
        }
    }

    pub fn run(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            terminal.draw(|frame| crate::ui::render(frame, self))?;

            if self.should_quit {
                break;
            }

            let timeout = Duration::from_millis(100);
            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                self.handle_key(key.code);
            }

            self.update_timer();
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyCode) {
        match self.screen {
            Screen::Menu => self.handle_menu_key(key),
            Screen::Typing => self.handle_typing_key(key),
            Screen::Results => self.handle_results_key(key),
        }
    }

    fn save_config(&self) {
        self.config.save();
    }

    fn handle_menu_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => {
                self.menu_selection = self.menu_selection.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.menu_selection = (self.menu_selection + 1).min(2);
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.menu_selection == 0 {
                    self.mode_idx = self.mode_idx.saturating_sub(1);
                    self.config.mode = MODE_OPTIONS[self.mode_idx].to_string();
                    self.save_config();
                } else if self.menu_selection == 1 {
                    self.timer_idx = self.timer_idx.saturating_sub(1);
                    self.config.timer_duration = TIMER_OPTIONS[self.timer_idx];
                    self.save_config();
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.menu_selection == 0 {
                    self.mode_idx = (self.mode_idx + 1).min(MODE_OPTIONS.len() - 1);
                    self.config.mode = MODE_OPTIONS[self.mode_idx].to_string();
                    self.save_config();
                } else if self.menu_selection == 1 {
                    self.timer_idx = (self.timer_idx + 1).min(TIMER_OPTIONS.len() - 1);
                    self.config.timer_duration = TIMER_OPTIONS[self.timer_idx];
                    self.save_config();
                }
            }
            KeyCode::Enter => {
                let mode = TypingMode::from_str(MODE_OPTIONS[self.mode_idx]);
                self.typing = TypingState::new(mode);
                self.timer_remaining = TIMER_OPTIONS[self.timer_idx] as f64;
                self.screen = Screen::Typing;
            }
            _ => {}
        }
    }

    fn handle_typing_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => {
                self.screen = Screen::Menu;
            }
            KeyCode::Backspace => {
                self.typing.handle_backspace();
            }
            KeyCode::Tab => {
                self.typing.regenerate();
                self.timer_remaining = TIMER_OPTIONS[self.timer_idx] as f64;
            }
            KeyCode::Char(c) => {
                self.typing.handle_char(c);
                if self.typing.finished {
                    self.screen = Screen::Results;
                }
            }
            _ => {}
        }
    }

    fn handle_results_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.screen = Screen::Menu;
            }
            KeyCode::Char('r') => {
                let mode = self.typing.mode;
                self.typing = TypingState::new(mode);
                self.timer_remaining = TIMER_OPTIONS[self.timer_idx] as f64;
                self.screen = Screen::Typing;
            }
            _ => {}
        }
    }

    fn update_timer(&mut self) {
        if self.screen != Screen::Typing {
            return;
        }
        if self.typing.start_time.is_none() {
            return;
        }
        if self.typing.finished {
            return;
        }

        let elapsed = self
            .typing
            .start_time
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0);
        let total = TIMER_OPTIONS[self.timer_idx] as f64;
        self.timer_remaining = (total - elapsed).max(0.0);

        if self.timer_remaining <= 0.0 {
            self.typing.finished = true;
            self.typing.end_time = Some(std::time::Instant::now());
            self.screen = Screen::Results;
        }
    }
}
