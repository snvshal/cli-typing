use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, Padding, Paragraph, Wrap},
};

use crate::app::App;
use crate::typing::CharStatus;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let vertical = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(3),
    ]);
    let [top_area, text_area, stats_area] = vertical.areas(area);

    render_top_bar(frame, top_area, app);
    render_text(frame, text_area, app);
    render_stats(frame, stats_area, app);
}

fn render_top_bar(frame: &mut Frame, area: Rect, app: &App) {
    let elapsed = app
        .typing
        .start_time
        .map(|t| t.elapsed().as_secs_f64())
        .unwrap_or(0.0);
    let mode_str = match app.typing.mode {
        crate::typing::TypingMode::Passage => "Passage",
        crate::typing::TypingMode::Words => "Words",
    };
    let top = Line::from(vec![
        Span::styled(format!(" {mode_str} "), Style::new().cyan().bold()),
        Span::raw("  "),
        Span::styled(
            format!("{:.0}s", app.timer_remaining.max(0.0)),
            Style::new().yellow().bold(),
        ),
        Span::raw("  "),
        Span::styled(format!("{:.1}s", elapsed), Style::new().dim()),
    ]);
    frame.render_widget(Paragraph::new(top), area);
}

fn render_text(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::NONE)
        .padding(Padding::horizontal(2));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let target_len = app.typing.target.len();
    let input_len = app.typing.input.len();

    let mut spans: Vec<Span> = Vec::with_capacity(target_len + app.typing.extra.len() + 2);

    for (i, &expected) in app.typing.target.iter().enumerate() {
        if i < input_len {
            let tc = &app.typing.input[i];
            let color = match tc.status {
                CharStatus::Correct => Color::Green,
                CharStatus::Incorrect => Color::Red,
                CharStatus::Extra => Color::DarkGray,
            };
            spans.push(Span::styled(tc.c.to_string(), Style::new().fg(color)));
        } else if i == app.typing.current_pos && !app.typing.finished {
            spans.push(Span::styled(
                expected.to_string(),
                Style::new().bg(Color::White).fg(Color::Black),
            ));
        } else {
            spans.push(Span::styled(
                expected.to_string(),
                Style::new().fg(Color::DarkGray),
            ));
        }
    }

    for c in &app.typing.extra {
        spans.push(Span::styled(
            c.to_string(),
            Style::new().fg(Color::Red).dim(),
        ));
    }

    if app.typing.finished {
        spans.push(Span::styled(" ✓", Style::new().green().bold()));
    }

    let para = Paragraph::new(Text::from(Line::from(spans))).wrap(Wrap { trim: false });
    frame.render_widget(para, inner);
}

fn render_stats(frame: &mut Frame, area: Rect, app: &App) {
    let stats = app.typing.stats();
    let total = app.typing.target.len() + app.typing.extra.len();
    let progress = if total > 0 {
        app.typing.input.len() as f64 / total as f64
    } else {
        0.0
    };

    let layout = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]);
    let [info_area, gauge_area] = layout.areas(area);

    let info = Line::from(vec![
        Span::styled(
            format!(" WPM: {:.1} ", stats.wpm),
            Style::new().green().bold(),
        ),
        Span::styled(format!("| Raw: {:.1} ", stats.raw_wpm), Style::new().cyan()),
        Span::styled(
            format!("| Acc: {:.1}% ", stats.accuracy),
            Style::new().yellow(),
        ),
        Span::styled(
            format!("| {}/{} ", stats.correct_chars, stats.total_chars),
            Style::new().dim(),
        ),
        Span::styled("| Tab: restart ", Style::new().dim()),
    ]);
    frame.render_widget(
        Paragraph::new(info).block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::new().dim()),
        ),
        info_area,
    );

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE))
        .gauge_style(Style::new().green().bold())
        .percent((progress * 100.0) as u16);
    frame.render_widget(gauge, gauge_area);
}
