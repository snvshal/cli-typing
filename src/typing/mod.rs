pub mod words;

use crate::stats::{self, Stats};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CharStatus {
    Correct,
    Incorrect,
    #[allow(dead_code)]
    Extra,
}

#[derive(Debug, Clone)]
pub struct TypingChar {
    pub c: char,
    pub status: CharStatus,
    #[allow(dead_code)]
    pub timestamp: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypingMode {
    Passage,
    Words,
}

impl TypingMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "words" => TypingMode::Words,
            _ => TypingMode::Passage,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TypingState {
    pub target: Vec<char>,
    pub input: Vec<TypingChar>,
    pub extra: Vec<char>,
    pub current_pos: usize,
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    pub mode: TypingMode,
    pub finished: bool,
}

impl TypingState {
    pub fn new(mode: TypingMode) -> Self {
        let text = match mode {
            TypingMode::Passage => words::random_passage(),
            TypingMode::Words => words::random_words(50),
        };
        let target: Vec<char> = text.chars().collect();
        TypingState {
            target,
            input: Vec::new(),
            extra: Vec::new(),
            current_pos: 0,
            start_time: None,
            end_time: None,
            mode,
            finished: false,
        }
    }

    pub fn handle_char(&mut self, c: char) {
        if self.finished {
            return;
        }
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }

        if self.current_pos < self.target.len() {
            let expected = self.target[self.current_pos];
            let status = if c == expected {
                CharStatus::Correct
            } else {
                CharStatus::Incorrect
            };
            self.input.push(TypingChar {
                c,
                status,
                timestamp: Some(Instant::now()),
            });
            self.current_pos += 1;
        } else {
            self.extra.push(c);
        }

        if self.current_pos >= self.target.len() {
            self.finished = true;
            self.end_time = Some(Instant::now());
        }
    }

    pub fn handle_backspace(&mut self) {
        if self.finished {
            return;
        }
        if !self.extra.is_empty() {
            self.extra.pop();
        } else if self.current_pos > 0 {
            let prev = self.input.pop();
            if let Some(pc) = prev
                && matches!(pc.status, CharStatus::Incorrect | CharStatus::Correct)
            {
                self.current_pos -= 1;
            }
        }
    }

    pub fn stats(&self) -> Stats {
        stats::compute_stats(self)
    }

    pub fn regenerate(&mut self) {
        let mode = self.mode;
        *self = TypingState::new(mode);
    }
}
