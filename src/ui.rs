use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};
use tui_big_text::{BigText, PixelSize};

use crate::config::{AudioConfig, ChordReading};

pub struct ChordsWidget<'a> {
    pub reading: &'a ChordReading,
    pub config: &'a AudioConfig,
    pub history: &'a [String],
}

impl Widget for ChordsWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Chords-Tracker in Rust ".bold());
        let instructions = Line::from(vec![
            " Param ".into(),
            "<↑/↓> ".blue().bold(),
            " Adjust ".into(),
            "<←/→> ".blue().bold(),
            " Clear ".into(),
            "<C> ".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK)
            .padding(Padding::uniform(1));

        let inner = block.inner(area);
        block.render(area, buf);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(8), // 1. Top Part: BigText (Tekući akord)
                Constraint::Length(6), // 2. Middle Part: Klizači za podešavanja
                Constraint::Min(3),    // 3. Bottom Part: Istorija akorda
            ])
            .split(inner);

        // --- 1. TOP PART: BigText ---
        let (chord_display, status_color) = if self.reading.is_active {
            (self.reading.chord_name.clone(), Color::Green)
        } else {
            ("--".to_string(), Color::DarkGray)
        };

        let chord_text = BigText::builder()
            .pixel_size(PixelSize::Full)
            .style(Style::new().fg(status_color))
            .lines(vec![Line::from(chord_display)])
            .centered()
            .build();
        chord_text.render(chunks[0], buf);

        // --- 2. MIDDLE PART: Sliders za DSP parametre ---
        let slider_width = chunks[1].width as usize;
        let sliders = vec![
            build_param_slider(
                "Confidence",
                self.config.confidence_threshold,
                1.0,
                25.0,
                format!(
                    "{:.1} (curr:{:.1})",
                    self.config.confidence_threshold, self.reading.confidence
                ),
                self.config.selected_idx == 0,
                slider_width,
            ),
            build_param_slider(
                "Inertia (α)",
                self.config.alpha,
                0.05,
                1.0,
                format!("{:.2}", self.config.alpha),
                self.config.selected_idx == 1,
                slider_width,
            ),
            build_param_slider(
                "Bleed (Harm)",
                self.config.bleed,
                0.0,
                0.5,
                format!("{:.2}", self.config.bleed),
                self.config.selected_idx == 2,
                slider_width,
            ),
            build_toggle_row(
                "Mod",
                if self.config.simplify {
                    "Rhythm (More clean)"
                } else {
                    "Detailed (Sus/7)"
                },
                self.config.selected_idx == 3,
            ),
        ];

        Paragraph::new(sliders)
            .alignment(Alignment::Center)
            .render(chunks[1], buf);

        // --- 3. BOTTOM PART: Istorija dosadašnjih akorda ---
        let history_line = if self.history.is_empty() {
            Line::from(Span::styled(
                "Čekam akorde...",
                Style::default().fg(Color::DarkGray),
            ))
        } else {
            let mut spans = vec![Span::styled("Istorija: ", Style::default().fg(Color::Gray))];
            for (idx, chord) in self.history.iter().enumerate() {
                let is_latest = idx == self.history.len() - 1;
                let style = if is_latest {
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::DarkGray)
                };
                spans.push(Span::styled(chord.clone(), style));
                if !is_latest {
                    spans.push(Span::styled(" → ", Style::default().fg(Color::DarkGray)));
                }
            }
            Line::from(spans)
        };

        let history_block = Block::bordered()
            .title(" Progresija ")
            .border_style(Style::default().fg(Color::DarkGray));

        Paragraph::new(history_line)
            .block(history_block)
            .alignment(Alignment::Center)
            .render(chunks[2], buf);
    }
}

fn build_param_slider(
    label: &str,
    val: f32,
    min: f32,
    max: f32,
    val_text: String,
    selected: bool,
    max_width: usize,
) -> Line<'static> {
    let width = max_width.saturating_sub(32).clamp(11, 35);
    let ratio = ((val - min) / (max - min)).clamp(0.0, 1.0);
    let needle_pos = (ratio * (width - 1) as f32).round() as usize;

    let label_style = if selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let marker = if selected { "▶ " } else { "  " };
    let mut spans = vec![Span::styled(
        format!("{}{:<13} [", marker, label),
        label_style,
    )];

    for i in 0..width {
        if i == needle_pos {
            spans.push(Span::styled(
                "◆",
                Style::default()
                    .fg(if selected { Color::Yellow } else { Color::Cyan })
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::styled("─", Style::default().fg(Color::DarkGray)));
        }
    }

    spans.push(Span::styled(format!("] {:>5}", val_text), label_style));
    Line::from(spans)
}

fn build_toggle_row(label: &str, status: &str, selected: bool) -> Line<'static> {
    let style = if selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    let marker = if selected { "▶ " } else { "  " };
    Line::from(vec![
        Span::styled(format!("{}{:<13} ", marker, label), style),
        Span::styled(
            format!("< {} >", status),
            Style::default()
                .fg(if selected { Color::Green } else { Color::Cyan })
                .add_modifier(Modifier::BOLD),
        ),
    ])
}
