use crate::typing::{CharStatus, TypingState};
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
    pub correct_chars: usize,
    pub incorrect_chars: usize,
    pub total_chars: usize,
    pub elapsed: Duration,
}

pub fn compute_stats(state: &TypingState) -> Stats {
    let elapsed = match (state.start_time, state.end_time) {
        (Some(start), Some(end)) => end.duration_since(start),
        (Some(start), None) => start.elapsed(),
        _ => Duration::ZERO,
    };

    let correct_chars = state
        .input
        .iter()
        .filter(|c| matches!(c.status, CharStatus::Correct))
        .count();

    let incorrect_chars = state
        .input
        .iter()
        .filter(|c| matches!(c.status, CharStatus::Incorrect))
        .count();

    let extra_chars = state.extra.len();
    let total_typed = correct_chars + incorrect_chars + extra_chars;

    let elapsed_secs = elapsed.as_secs_f64();
    let elapsed_minutes = elapsed_secs / 60.0;

    let accuracy = if total_typed > 0 {
        (correct_chars as f64 / total_typed as f64) * 100.0
    } else {
        100.0
    };

    let wpm = if elapsed_minutes > 0.0 {
        (correct_chars as f64 / 5.0) / elapsed_minutes
    } else {
        0.0
    };

    let raw_wpm = if elapsed_minutes > 0.0 {
        (total_typed as f64 / 5.0) / elapsed_minutes
    } else {
        0.0
    };

    Stats {
        wpm,
        raw_wpm,
        accuracy,
        correct_chars,
        incorrect_chars,
        total_chars: total_typed,
        elapsed,
    }
}
