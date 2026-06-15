use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::App;

const MODE_OPTIONS: &[&str] = &["passage", "words"];
const TIMER_OPTIONS: &[u64] = &[15, 30, 60];

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let vertical = Layout::vertical([
        Constraint::Length(6),
        Constraint::Min(1),
        Constraint::Length(6),
    ]);
    let [title_area, content_area, footer_area] = vertical.areas(area);

    render_title(frame, title_area);
    render_menu(frame, content_area, app);
    render_footer(frame, footer_area);
}

fn render_title(frame: &mut Frame, area: Rect) {
    let title = Text::from(vec![
        Line::from("").centered(),
        Line::from(" ██████╗██╗     ██╗      ████████╗██╗   ██╗██████╗ ██╗███╗   ██╗ ██████╗ ")
            .style(Style::new().cyan().bold())
            .centered(),
        Line::from("██╔════╝██║     ██║      ╚══██╔══╝╚██╗ ██╔╝██╔══██╗██║████╗  ██║██╔════╝ ")
            .style(Style::new().cyan().bold())
            .centered(),
        Line::from("██║     ██║     ██║         ██║    ╚████╔╝ ██████╔╝██║██╔██╗ ██║██║  ███╗")
            .style(Style::new().cyan().bold())
            .centered(),
        Line::from("██║     ██║     ██║         ██║     ╚██╔╝  ██╔═══╝ ██║██║╚██╗██║██║   ██║")
            .style(Style::new().cyan().bold())
            .centered(),
        Line::from("╚██████╗███████╗██║         ██║      ██║   ██║     ██║██║ ╚████║╚██████╔╝")
            .style(Style::new().cyan().bold())
            .centered(),
    ]);
    frame.render_widget(title, area);
}

fn render_menu(frame: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::horizontal([
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
    ]);
    let [_left, mode_area, timer_area, _right] = layout.areas(area);

    let mode_selected = app.menu_selection == 0;

    let mode_items: Vec<Line> = MODE_OPTIONS
        .iter()
        .enumerate()
        .map(|(i, mode)| {
            let is_active = app.mode_idx == i;
            let prefix = if is_active { "▸ " } else { "  " };
            let style = if is_active {
                if mode_selected {
                    Style::new().green().bold().add_modifier(Modifier::REVERSED)
                } else {
                    Style::new().green().bold()
                }
            } else {
                Style::new().dim()
            };
            Line::from(Span::styled(format!("{prefix}{mode}"), style))
        })
        .collect();

    let mode_block = Block::default()
        .title(" Mode ")
        .borders(Borders::ALL)
        .style(if mode_selected {
            Style::new().green()
        } else {
            Style::default()
        });
    let mode_para = Paragraph::new(Text::from(mode_items))
        .block(mode_block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: false });
    frame.render_widget(mode_para, mode_area);

    let timer_selected = app.menu_selection == 1;
    let timer_items: Vec<Line> = TIMER_OPTIONS
        .iter()
        .enumerate()
        .map(|(i, secs)| {
            let is_active = app.timer_idx == i;
            let label = format!("{}s", secs);
            let prefix = if is_active { "▸ " } else { "  " };
            let style = if is_active {
                if timer_selected {
                    Style::new().green().bold().add_modifier(Modifier::REVERSED)
                } else {
                    Style::new().green().bold()
                }
            } else {
                Style::new().dim()
            };
            Line::from(Span::styled(format!("{prefix}{label}"), style))
        })
        .collect();

    let timer_block = Block::default()
        .title(" Timer ")
        .borders(Borders::ALL)
        .style(if timer_selected {
            Style::new().green()
        } else {
            Style::default()
        });
    let timer_para = Paragraph::new(Text::from(timer_items))
        .block(timer_block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: false });
    frame.render_widget(timer_para, timer_area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(" ↑/↓ or j/k ", Style::new().dim()),
            Span::raw("navigate  "),
            Span::styled(" ←/→ or h/l ", Style::new().dim()),
            Span::raw("change  "),
            Span::styled(" Enter ", Style::new().green().bold()),
            Span::raw("start  "),
            Span::styled(" Esc ", Style::new().red().bold()),
            Span::raw("quit"),
        ])
        .centered(),
    ];
    frame.render_widget(Paragraph::new(Text::from(footer)).centered(), area);
}
