use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let vertical = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(4),
        Constraint::Min(4),
        Constraint::Length(3),
    ]);
    let [title_area, wpm_area, details_area, footer_area] = vertical.areas(area);

    render_title(frame, title_area);
    render_wpm(frame, wpm_area, app);
    render_details(frame, details_area, app);
    render_footer(frame, footer_area);
}

fn render_title(frame: &mut Frame, area: Rect) {
    let title = Text::from(vec![
        Line::from("").centered(),
        Line::from(" RESULTS ")
            .style(Style::new().cyan().bold())
            .centered(),
    ]);
    frame.render_widget(title, area);
}

fn render_wpm(frame: &mut Frame, area: Rect, app: &App) {
    let stats = app.typing.stats();
    let wpm_text = format!("{:.1}", stats.wpm);
    let wpm_line = Line::from(vec![
        Span::styled(&wpm_text, Style::new().green().bold()),
        Span::styled(" WPM", Style::new().dim()),
    ])
    .centered();

    let raw_line = Line::from(vec![Span::styled(
        format!("raw {:.1}", stats.raw_wpm),
        Style::new().dim(),
    )])
    .centered();

    frame.render_widget(Paragraph::new(Text::from(vec![wpm_line, raw_line])), area);
}

fn render_details(frame: &mut Frame, area: Rect, app: &App) {
    let stats = app.typing.stats();

    let rows = vec![
        Row::new(vec![
            Cell::from("Accuracy"),
            Cell::from(format!("{:.1}%", stats.accuracy)),
        ]),
        Row::new(vec![
            Cell::from("Correct chars"),
            Cell::from(format!("{}", stats.correct_chars)),
        ]),
        Row::new(vec![
            Cell::from("Incorrect chars"),
            Cell::from(format!("{}", stats.incorrect_chars)),
        ]),
        Row::new(vec![
            Cell::from("Total typed"),
            Cell::from(format!("{}", stats.total_chars)),
        ]),
        Row::new(vec![
            Cell::from("Time"),
            Cell::from(format!("{:.1}s", stats.elapsed.as_secs_f64())),
        ]),
        Row::new(vec![
            Cell::from("Target length"),
            Cell::from(format!("{} chars", app.typing.target.len())),
        ]),
    ];

    let widths = [Constraint::Length(18), Constraint::Length(10)];
    let table = Table::new(rows, widths)
        .block(
            Block::default()
                .borders(Borders::NONE)
                .title(" Details ")
                .title_alignment(Alignment::Center),
        )
        .column_spacing(2);
    frame.render_widget(table, area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(" Enter ", Style::new().green().bold()),
            Span::raw("menu  "),
            Span::styled(" r ", Style::new().cyan().bold()),
            Span::raw("retry  "),
            Span::styled(" Esc ", Style::new().red().bold()),
            Span::raw("quit"),
        ])
        .centered(),
    ];
    frame.render_widget(Paragraph::new(Text::from(footer)).centered(), area);
}
