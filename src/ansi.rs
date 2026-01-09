use eframe::egui::{self, FontFamily, FontId, TextFormat, text::LayoutJob};

pub fn ansi_to_layout(text: &str, style: &egui::Style) -> LayoutJob {
    let default_fg = style.visuals.text_color();
    let default_bg = egui::Color32::TRANSPARENT;
    let font_id = style
        .text_styles
        .get(&egui::TextStyle::Monospace)
        .cloned()
        .unwrap_or_else(|| egui::FontId::monospace(14.0));
    let bold_font_id = FontId {
        size: font_id.size,
        family: FontFamily::Name("JetBrainsMonoBold".into()),
    };
    let italic_font_id = FontId {
        size: font_id.size,
        family: FontFamily::Name("JetBrainsMonoItalic".into()),
    };
    let bold_italic_font_id = FontId {
        size: font_id.size,
        family: FontFamily::Name("JetBrainsMonoBoldItalic".into()),
    };
    let mut format = TextFormat {
        font_id: font_id.clone(),
        color: default_fg,
        background: default_bg,
        ..Default::default()
    };
    let mut job = LayoutJob::default();
    let mut buf = String::new();
    let mut chars = text.chars().peekable();
    let mut bold_on = false;
    let mut italic_on = false;

    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            let mut code_buf = String::new();
            while let Some(c) = chars.next() {
                if c == 'm' {
                    break;
                }
                code_buf.push(c);
            }
            if !buf.is_empty() {
                job.append(&buf, 0.0, format.clone());
                buf.clear();
            }
            apply_ansi_codes(
                &code_buf,
                &mut format,
                default_fg,
                default_bg,
                &font_id,
                &bold_font_id,
                &italic_font_id,
                &bold_italic_font_id,
                &mut bold_on,
                &mut italic_on,
            );
        } else {
            buf.push(ch);
        }
    }
    if !buf.is_empty() {
        job.append(&buf, 0.0, format);
    }
    job
}

fn apply_ansi_codes(
    codes: &str,
    format: &mut TextFormat,
    default_fg: egui::Color32,
    default_bg: egui::Color32,
    regular_font: &FontId,
    bold_font: &FontId,
    italic_font: &FontId,
    bold_italic_font: &FontId,
    bold_on: &mut bool,
    italic_on: &mut bool,
) {
    if codes.is_empty() {
        reset_format(
            format,
            default_fg,
            default_bg,
            regular_font,
            bold_on,
            italic_on,
        );
        return;
    }
    let codes: Vec<u16> = codes
        .split(';')
        .filter_map(|code| code.parse::<u16>().ok())
        .collect();
    let mut i = 0;
    while i < codes.len() {
        let code = codes[i];
        match code {
            0 => reset_format(
                format,
                default_fg,
                default_bg,
                regular_font,
                bold_on,
                italic_on,
            ),
            1 => {
                *bold_on = true;
                update_font(
                    format,
                    regular_font,
                    bold_font,
                    italic_font,
                    bold_italic_font,
                    *bold_on,
                    *italic_on,
                );
            }
            3 => {
                *italic_on = true;
                update_font(
                    format,
                    regular_font,
                    bold_font,
                    italic_font,
                    bold_italic_font,
                    *bold_on,
                    *italic_on,
                );
            }
            22 => {
                *bold_on = false;
                update_font(
                    format,
                    regular_font,
                    bold_font,
                    italic_font,
                    bold_italic_font,
                    *bold_on,
                    *italic_on,
                );
            }
            23 => {
                *italic_on = false;
                update_font(
                    format,
                    regular_font,
                    bold_font,
                    italic_font,
                    bold_italic_font,
                    *bold_on,
                    *italic_on,
                );
            }
            30..=37 => format.color = ansi_color(code as u8 - 30, false),
            90..=97 => format.color = ansi_color(code as u8 - 90, true),
            39 => format.color = default_fg,
            40..=47 => format.background = ansi_color(code as u8 - 40, false),
            100..=107 => format.background = ansi_color(code as u8 - 100, true),
            49 => format.background = default_bg,
            38 => {
                if let Some((color, consumed)) = parse_extended_color(&codes[i..]) {
                    format.color = color;
                    i += consumed;
                }
            }
            48 => {
                if let Some((color, consumed)) = parse_extended_color(&codes[i..]) {
                    format.background = color;
                    i += consumed;
                }
            }
            _ => {}
        }
        i += 1;
    }
}

fn reset_format(
    format: &mut TextFormat,
    default_fg: egui::Color32,
    default_bg: egui::Color32,
    regular_font: &FontId,
    bold_on: &mut bool,
    italic_on: &mut bool,
) {
    format.color = default_fg;
    format.background = default_bg;
    format.font_id = regular_font.clone();
    *bold_on = false;
    *italic_on = false;
}

fn update_font(
    format: &mut TextFormat,
    regular_font: &FontId,
    bold_font: &FontId,
    italic_font: &FontId,
    bold_italic_font: &FontId,
    bold_on: bool,
    italic_on: bool,
) {
    format.font_id = match (bold_on, italic_on) {
        (true, true) => bold_italic_font.clone(),
        (true, false) => bold_font.clone(),
        (false, true) => italic_font.clone(),
        (false, false) => regular_font.clone(),
    };
}

fn parse_extended_color(codes: &[u16]) -> Option<(egui::Color32, usize)> {
    if codes.len() < 2 {
        return None;
    }
    match codes[1] {
        5 if codes.len() >= 3 => Some((ansi_256_color(codes[2] as u8), 2)),
        2 if codes.len() >= 5 => {
            let r = codes[2].min(255) as u8;
            let g = codes[3].min(255) as u8;
            let b = codes[4].min(255) as u8;
            Some((egui::Color32::from_rgb(r, g, b), 4))
        }
        _ => None,
    }
}

fn ansi_color(code: u8, bright: bool) -> egui::Color32 {
    let (r, g, b): (u8, u8, u8) = match code {
        0 => (32, 36, 42),
        1 => (210, 80, 80),
        2 => (80, 210, 140),
        3 => (210, 190, 110),
        4 => (100, 160, 255),
        5 => (200, 140, 255),
        6 => (120, 210, 220),
        _ => (220, 220, 220),
    };
    if bright {
        egui::Color32::from_rgb(
            r.saturating_add(25),
            g.saturating_add(25),
            b.saturating_add(25),
        )
    } else {
        egui::Color32::from_rgb(r, g, b)
    }
}

fn ansi_256_color(code: u8) -> egui::Color32 {
    match code {
        0..=7 => ansi_color(code, false),
        8..=15 => ansi_color(code - 8, true),
        16..=231 => {
            let idx = code - 16;
            let r = idx / 36;
            let g = (idx / 6) % 6;
            let b = idx % 6;
            let steps = [0, 95, 135, 175, 215, 255];
            egui::Color32::from_rgb(steps[r as usize], steps[g as usize], steps[b as usize])
        }
        232..=255 => {
            let v = 8 + (code - 232) * 10;
            egui::Color32::from_rgb(v, v, v)
        }
    }
}
