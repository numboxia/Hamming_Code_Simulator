use crate::{
    app::{App, AppMode},
    hamming::is_power_of_two,
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table},
};

pub fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Percentage(80),
            Constraint::Length(3),
        ])
        .split(f.area());

    let title = Paragraph::new("BLM230 Bilgisayar Mimarisi - Hamming Simülatörü")
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded),
        )
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(title, chunks[0]);

    if app.mode == AppMode::Input {
        draw_input_screen(f, app, chunks[1]);
    } else {
        draw_simulation_screen(f, app, chunks[1]);
    }

    let footer_text = if app.mode == AppMode::Input {
        "'S': Veri Boyutunu Değiştir (8/16/32) | '0-1': Veri Gir | 'Enter': Başlat | 'q': Çıkış"
    } else {
        "'Yön Tuşları': Gezin | 'Boşluk': Hata Oluştur/Düzelt | 'I': Yeni Veri Gir | 'q': Çıkış"
    };
    let footer = Paragraph::new(footer_text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(footer, chunks[2]);
}

fn draw_input_screen(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let input_text = format!(
        "\n\nSeçili Veri Boyutu: {} Bit\n\nLütfen {} adet bit (0 veya 1) girin:\n\n[ {} ]",
        app.data_size, app.data_size, app.input_buffer
    );

    let para = Paragraph::new(input_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Veri Giriş Ekranı "),
        )
        .style(Style::default().fg(Color::Cyan));

    f.render_widget(para, area);
}

fn draw_simulation_screen(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let sim_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Min(6),
            Constraint::Length(4),
        ])
        .split(area);

    let original: String = app
        .input_data
        .iter()
        .rev()
        .map(|&b| if b { "1 " } else { "0 " })
        .collect();
    let data_in = Paragraph::new(format!("\nGirdi: [ {} ]", original))
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Cyan))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" 1. Data In (Orijinal Veri) "),
        );
    f.render_widget(data_in, sim_chunks[0]);

    let mut parity_spans = Vec::new();
    for i in 1..=app.memory_data.len() {
        if is_power_of_two(i) {
            let bit_val = if app.memory_data[i - 1] { 1 } else { 0 };
            parity_spans.push(Span::styled(
                format!("  P{} = {}  ", i, bit_val),
                Style::default()
                    .fg(Color::Rgb(255, 135, 0))
                    .add_modifier(Modifier::BOLD),
            ));
        }
    }
    let parity_para = Paragraph::new(Line::from(parity_spans))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" 2. Hesaplanan Parite (Kontrol) Bitleri "),
        );
    f.render_widget(parity_para, sim_chunks[1]);

    let total_bits = app.memory_data.len();
    let mut header_cells = vec![];
    let mut value_cells = vec![];

    let mut labels = vec![String::new(); total_bits + 1];
    let mut d_idx = 1;
    for i in 1..=total_bits {
        if is_power_of_two(i) {
            labels[i] = format!("P{}\n[{}]", i, i);
        } else {
            labels[i] = format!("D{}\n[{}]", d_idx, i);
            d_idx += 1;
        }
    }

    let selected_pos = app.selected_bit + 1;

    for i in (1..=total_bits).rev() {
        let memory_idx = i - 1;
        let bit_val = app.memory_data[memory_idx];
        let is_parity = is_power_of_two(i);

        let mut is_related = false;
        if is_power_of_two(selected_pos) {
            if (i & selected_pos) != 0 && i != selected_pos {
                is_related = true;
            }
        } else {
            if is_power_of_two(i) && (selected_pos & i) != 0 {
                is_related = true;
            }
        }

        let mut bg_color = Color::Reset;
        let mut fg_color = if is_parity {
            Color::Rgb(255, 135, 0)
        } else {
            Color::Green
        };

        if is_related {
            bg_color = Color::Rgb(60, 60, 60);
        }

        if memory_idx == app.selected_bit {
            bg_color = Color::Rgb(80, 15, 15);
        }

        if app.error_signal && app.syndrome == i {
            bg_color = Color::Red;
            fg_color = Color::White;
        }

        header_cells
            .push(Cell::from(labels[i].clone()).style(Style::default().fg(fg_color).bg(bg_color)));

        value_cells.push(
            Cell::from(format!("\n{}", if bit_val { 1 } else { 0 })).style(
                Style::default()
                    .fg(fg_color)
                    .bg(bg_color)
                    .add_modifier(Modifier::BOLD),
            ),
        );
    }

    let widths: Vec<Constraint> = (0..total_bits)
        .map(|_| Constraint::Ratio(1, total_bits as u32))
        .collect();

    let table = Table::new(
        vec![
            Row::new(header_cells).height(2).bottom_margin(0),
            Row::new(value_cells).height(2),
        ],
        widths,
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" 3. Memory (Sağdan Sola Okunur - P: Parite, D: Data) "),
    );

    f.render_widget(table, sim_chunks[2]);

    let syndrome_text = if app.error_signal {
        if app.syndrome <= total_bits && app.syndrome > 0 {
            format!(
                "\nHATA TESPİT EDİLDİ! Sendrom Kelimesi: {} -> {}. Bit ({}) tersine çevrilmeli!",
                app.syndrome,
                app.syndrome,
                labels[app.syndrome].replace('\n', " pozisyon: ")
            )
        } else {
            format!(
                "\nKRİTİK HATA! Sendrom: {} -> Birden fazla hatalı bit tespit edildi. Sistem düzeltme yapamıyor!",
                app.syndrome
            )
        }
    } else {
        format!("\nSistem Temiz. Error Signal: 0 | Veri güvenle okunabilir.")
    };

    let syndrome_color = if app.error_signal {
        Color::Red
    } else {
        Color::Green
    };
    let corrector = Paragraph::new(syndrome_text)
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(syndrome_color)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" 4. Compare & Corrector "),
        );
    f.render_widget(corrector, sim_chunks[3]);
}
