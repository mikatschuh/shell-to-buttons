use eframe::egui;
use egui::epaint::Shadow;

pub fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();

    let bg = egui::Color32::from_rgb(10, 12, 14);
    let panel = egui::Color32::from_rgb(10, 10, 10); // egui::Color32::from_rgb(14, 16, 19);
    let control = egui::Color32::from_rgb(18, 21, 24);
    let text = egui::Color32::from_rgb(200, 208, 212);
    let accent = egui::Color32::from_rgb(54, 210, 120);
    let accent_dim = egui::Color32::from_rgb(36, 150, 90);

    style.visuals.window_rounding = egui::Rounding::same(12.0);
    style.visuals.window_shadow = Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 20.0,
        spread: 0.0,
        color: egui::Color32::from_black_alpha(80),
    };
    style.visuals.panel_fill = panel;
    style.visuals.window_fill = panel;
    style.visuals.faint_bg_color = control;
    style.visuals.extreme_bg_color = bg;
    style.visuals.override_text_color = Some(text);
    style.visuals.hyperlink_color = accent;
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(22, 80, 52);
    style.visuals.selection.stroke = egui::Stroke::new(1.0, accent);

    for w in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        w.rounding = egui::Rounding::same(10.0);
    }
    style.visuals.widgets.inactive.bg_fill = control;
    style.visuals.widgets.inactive.weak_bg_fill = bg;
    style.visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(28, 32, 38));
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, text);

    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(24, 28, 32);
    style.visuals.widgets.hovered.weak_bg_fill = control;
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, accent_dim);
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, text);

    style.visuals.widgets.active.bg_fill = accent;
    style.visuals.widgets.active.weak_bg_fill = accent_dim;
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, accent);
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, bg);

    style.spacing.item_spacing = egui::vec2(12.0, 12.0);
    style.spacing.button_padding = egui::vec2(18.0, 12.0);

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "JetBrainsMono-Regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
    );
    fonts.font_data.insert(
        "JetBrainsMono-Bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")),
    );
    fonts.font_data.insert(
        "JetBrainsMono-Italic".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf")),
    );
    fonts.font_data.insert(
        "JetBrainsMono-BoldItalic".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-BoldItalic.ttf"
        )),
    );
    if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        proportional.insert(0, "JetBrainsMono-Regular".to_owned());
    }
    if let Some(monospace) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        monospace.insert(0, "JetBrainsMono-Regular".to_owned());
    }
    fonts.families.insert(
        egui::FontFamily::Name("JetBrainsMonoBold".into()),
        vec!["JetBrainsMono-Bold".to_owned()],
    );
    fonts.families.insert(
        egui::FontFamily::Name("JetBrainsMonoItalic".into()),
        vec!["JetBrainsMono-Italic".to_owned()],
    );
    fonts.families.insert(
        egui::FontFamily::Name("JetBrainsMonoBoldItalic".into()),
        vec!["JetBrainsMono-BoldItalic".to_owned()],
    );
    ctx.set_fonts(fonts);

    ctx.set_style(style);
}

pub fn glow_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let accent = egui::Color32::from_rgb(54, 210, 120);
    let accent_dim = egui::Color32::from_rgb(36, 150, 90);
    let text = egui::Color32::from_rgb(8, 12, 10);

    ui.add(
        egui::Button::new(egui::RichText::new(label).strong().color(text).size(18.0))
            .fill(accent)
            .stroke(egui::Stroke::new(1.0, accent_dim))
            .rounding(egui::Rounding::same(10.0))
            .min_size(egui::vec2(130.0, 40.0)),
    )
}
