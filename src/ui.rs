use ratatui::{prelude::*, widgets::*};

use crate::App;
use crate::quarter::Pillar;

// ─── Palette ──────────────────────────────────────────────────────────────────
const DIM: Color = Color::DarkGray;
const SUBTLE: Color = Color::Gray;
const GOLD: Color = Color::Yellow;
const FG: Color = Color::White;

// ─── Entry point ──────────────────────────────────────────────────────────────
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.size();

    let root = Layout::vertical([
        Constraint::Length(5),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(area);

    draw_header(frame, app, root[0]);

    let body = Layout::horizontal([Constraint::Length(30), Constraint::Min(0)]).split(root[1]);

    draw_sidebar(frame, app, body[0]);
    draw_detail(frame, app, body[1]);
    draw_statusbar(frame, app, root[2]);
}

// ─── Header ───────────────────────────────────────────────────────────────────
fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let q = &app.data.quarter;
    let pct = app.data.percent_complete();
    let total_w = area.width.saturating_sub(4) as usize;
    let filled = ((pct / 100.0) * total_w as f64) as usize;
    let empty = total_w.saturating_sub(filled);

    let avg: u16 = if app.data.pillars.is_empty() {
        0
    } else {
        (app.data
            .pillars
            .iter()
            .map(|p| p.progress as u32)
            .sum::<u32>()
            / app.data.pillars.len() as u32) as u16
    };

    let days_left = app.data.days_remaining();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(GOLD));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(30)]).split(inner);

    let left = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(cols[0]);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(&q.name, Style::default().fg(GOLD).bold()),
            Span::styled("  ·  ", Style::default().fg(DIM)),
            Span::styled(&q.title, Style::default().fg(FG).italic()),
            Span::styled("  ·  ", Style::default().fg(DIM)),
            Span::styled(&q.theme, Style::default().fg(SUBTLE)),
        ])),
        left[0],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{:.0}%", pct), Style::default().fg(GOLD).bold()),
            Span::styled("  ", Style::default()),
            Span::styled("▰".repeat(filled), Style::default().fg(GOLD)),
            Span::styled(
                "▱".repeat(empty),
                Style::default().fg(Color::Rgb(60, 60, 60)),
            ),
        ])),
        left[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{days_left}"), Style::default().fg(FG).bold()),
            Span::styled(" days remaining  ·  avg pillar ", Style::default().fg(DIM)),
            Span::styled(format!("{avg}%"), Style::default().fg(FG).bold()),
        ])),
        left[2],
    );

    frame.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                format!("{} -> {}", q.start, q.end),
                Style::default().fg(SUBTLE),
            )),
        ])
        .alignment(Alignment::Right),
        cols[1],
    );
}

// ─── Sidebar ──────────────────────────────────────────────────────────────────
fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(Span::styled(" Pillars ", Style::default().fg(FG).bold()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(FG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let n = app.data.pillars.len();
    let rows: Vec<Constraint> = (0..n).map(|_| Constraint::Length(3)).collect();
    let chunks = Layout::vertical(rows).split(inner);

    for (i, pillar) in app.data.pillars.iter().enumerate() {
        if i >= chunks.len() {
            break;
        }
        let c = chunks[i];
        let selected = i == app.selected_pillar;
        let accent = pillar.accent_color();

        if selected {
            frame.render_widget(
                Block::default().style(Style::default().bg(Color::Rgb(28, 28, 28))),
                c,
            );
        }

        let rows = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(c);

        let mut name_style = Style::default().fg(accent);
        if selected {
            name_style = name_style.bold();
        }

        let name_line = Line::from(vec![
            Span::styled(
                if selected { " > " } else { "   " },
                Style::default().fg(accent).bold(),
            ),
            Span::styled(format!("{} {}", pillar.icon, pillar.name), name_style),
            Span::styled(
                format!("  {}%", pillar.progress),
                Style::default().fg(if selected { FG } else { accent }),
            ),
        ]);
        frame.render_widget(Paragraph::new(name_line), rows[0]);

        let bar_w = c.width.saturating_sub(4) as usize;
        let filled = ((pillar.progress as usize) * bar_w) / 100;
        let empty = bar_w.saturating_sub(filled);

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw("   "),
                Span::styled("█".repeat(filled), Style::default().fg(accent)),
                Span::styled(
                    "░".repeat(empty),
                    Style::default().fg(Color::Rgb(45, 45, 45)),
                ),
            ])),
            rows[1],
        );
    }
}

// ─── Detail panel ─────────────────────────────────────────────────────────────
fn draw_detail(frame: &mut Frame, app: &App, area: Rect) {
    let pillar = app.selected_pillar();
    let accent = pillar.accent_color();

    let block = Block::default()
        .title(Line::from(vec![
            Span::raw(" "),
            Span::styled(&pillar.icon, Style::default().fg(accent).bold()),
            Span::styled(
                format!("  {} ", pillar.name),
                Style::default().fg(FG).bold(),
            ),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let layout = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(6),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Min(0),
    ])
    .split(inner);

    draw_big_gauge(frame, pillar, layout[0]);
    draw_stats_grid(frame, pillar, accent, layout[2]);
    draw_note(frame, pillar, accent, layout[4]);
}

fn draw_big_gauge(frame: &mut Frame, pillar: &Pillar, area: Rect) {
    let accent = pillar.accent_color();
    let pct = pillar.progress;
    let w = area.width.saturating_sub(2) as usize;
    let filled = (pct as usize * w) / 100;
    let empty = w.saturating_sub(filled);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  Progress  ", Style::default().fg(DIM)),
            Span::styled(format!("{}%", pct), Style::default().fg(accent).bold()),
            Span::styled("  |  Target: ", Style::default().fg(DIM)),
            Span::styled(&pillar.target, Style::default().fg(FG)),
        ])),
        rows[0],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw("  "),
            Span::styled("█".repeat(filled), Style::default().fg(accent)),
            Span::styled(
                "░".repeat(empty),
                Style::default().fg(Color::Rgb(50, 50, 50)),
            ),
        ])),
        rows[1],
    );
}

fn draw_stats_grid(frame: &mut Frame, pillar: &Pillar, accent: Color, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(area);

    let left_rows = six_rows(cols[0]);
    let right_rows = six_rows(cols[1]);

    if left_rows.len() >= 2 {
        frame.render_widget(label("  FOCUS"), left_rows[0]);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw("  "),
                Span::styled(&pillar.focus, Style::default().fg(accent).bold()),
            ])),
            left_rows[1],
        );
    }

    if left_rows.len() >= 5 {
        frame.render_widget(label("  HABIT"), left_rows[3]);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw("  "),
                Span::styled(&pillar.weekly_habit, Style::default().fg(FG)),
            ])),
            left_rows[4],
        );
    }

    if right_rows.len() >= 2 {
        frame.render_widget(label("  MILESTONE"), right_rows[0]);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw("  "),
                Span::styled(&pillar.milestone, Style::default().fg(FG)),
            ])),
            right_rows[1],
        );
    }
}

fn draw_note(frame: &mut Frame, pillar: &Pillar, accent: Color, area: Rect) {
    if pillar.note.is_empty() {
        return;
    }

    let block = Block::default()
        .title(Span::styled(" note ", Style::default().fg(accent)))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("  {}", pillar.note),
            Style::default().fg(FG).italic(),
        )),
        inner,
    );
}

// ─── Status bar ───────────────────────────────────────────────────────────────
fn draw_statusbar(frame: &mut Frame, app: &App, area: Rect) {
    let keys = [("jk", "navigate"), ("q", "quit")];

    let mut spans: Vec<Span> = Vec::new();
    for (key, lbl) in &keys {
        spans.push(Span::styled(
            format!(" {key} "),
            Style::default().fg(Color::Black).bg(SUBTLE),
        ));
        spans.push(Span::styled(
            format!(" {lbl}  "),
            Style::default().fg(SUBTLE),
        ));
    }

    let right = format!(" {}/{} ", app.selected_pillar + 1, app.data.pillars.len());
    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(8)]).split(area);
    frame.render_widget(Paragraph::new(Line::from(spans)), cols[0]);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(right, Style::default().fg(SUBTLE))))
            .alignment(Alignment::Right),
        cols[1],
    );
}

// ─── Helpers ──────────────────────────────────────────────────────────────────
fn label(text: &str) -> Paragraph<'_> {
    Paragraph::new(Line::from(Span::styled(text, Style::default().fg(DIM))))
}

fn six_rows(area: Rect) -> std::rc::Rc<[Rect]> {
    Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area)
}
