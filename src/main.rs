use eframe::egui;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

use crate::config::load_tools;
use crate::tool::Tool;
mod ansi;
mod config;
mod style;
mod tool;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_min_inner_size(egui::vec2(560.0, 520.0)),
        ..Default::default()
    };
    eframe::run_native(
        "Shell Simplefier",
        options,
        Box::new(|_| Box::new(State::default())),
    )
}

struct State {
    commands: Vec<Tool>,
    tools_path: PathBuf,
    tools_last_modified: Option<SystemTime>,
    tools_last_check: Instant,
    tools_error: Option<String>,

    output: String,
    output_rx: Option<mpsc::Receiver<String>>,
    output_running: bool,
    output_autoscroll: bool,
    last_output_scroll_y: f32,
    ui_scale: f32,
    ui_scale_default: f32,
    ui_scale_initialized: bool,
}

const MIN_OUTPUT_HEIGHT: f32 = 220.0;
const EDGE_PAD: f32 = 24.0;
const FIXED_STACK_HEIGHT: f32 = 26.0 + 14.0 + 36.0 + 18.0 + 40.0 + 14.0 + 6.0;
const TOOLS_CONFIG_PATH: &str = "tools.toml";
const TOOLS_RELOAD_INTERVAL: Duration = Duration::from_secs(1);

impl Default for State {
    fn default() -> Self {
        Self {
            commands: Self::initial_commands(),
            tools_path: PathBuf::from(TOOLS_CONFIG_PATH),
            tools_last_modified: Self::read_tools_modified(TOOLS_CONFIG_PATH),
            tools_last_check: Instant::now(),
            tools_error: None,

            output: String::new(),
            output_rx: None,
            output_running: false,
            output_autoscroll: true,
            last_output_scroll_y: 0.0,
            ui_scale: 1.0,
            ui_scale_default: 1.0,
            ui_scale_initialized: false,
        }
    }
}

impl State {
    fn initial_commands() -> Vec<Tool> {
        load_tools(TOOLS_CONFIG_PATH).unwrap_or_else(|err| {
            eprintln!("{err}");
            Self::default_commands()
        })
    }

    fn read_tools_modified<P: AsRef<std::path::Path>>(path: P) -> Option<SystemTime> {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    }

    fn set_tools_error(&mut self, err: String) {
        if self.tools_error.as_deref() != Some(err.as_str()) {
            eprintln!("{err}");
        }
        self.tools_error = Some(err);
    }

    fn reload_tools_if_changed(&mut self) {
        if self.tools_last_check.elapsed() < TOOLS_RELOAD_INTERVAL {
            return;
        }
        self.tools_last_check = Instant::now();

        let modified = match Self::read_tools_modified(&self.tools_path) {
            Some(modified) => Some(modified),
            None => {
                let err = format!("failed to stat {}", self.tools_path.display());
                self.tools_last_modified = None;
                self.set_tools_error(err);
                return;
            }
        };

        if self.tools_last_modified == modified {
            return;
        }

        match load_tools(&self.tools_path) {
            Ok(tools) => {
                self.commands = tools;
                self.tools_last_modified = modified;
                self.tools_error = None;
            }
            Err(err) => {
                self.set_tools_error(err);
            }
        }
    }

    fn default_commands() -> Vec<Tool> {
        vec![
            Tool {
                name: "Voxeled Ausführen".into(),
                script: "cd ~/Projekte/voxeled\n\
                cargo run --release"
                    .into(),
            },
            Tool {
                name: "Ausführen".into(),
                script: "echo Ausführen".into(),
            },
            Tool {
                name: "Update".into(),
                script: "echo Update".into(),
            },
        ]
    }

    fn handle_ui_scale(&mut self, ctx: &egui::Context) {
        if !self.ui_scale_initialized {
            self.ui_scale = ctx.pixels_per_point();
            self.ui_scale_default = self.ui_scale;
            self.ui_scale_initialized = true;
        }

        let mut scale_changed = false;
        if ctx.input(|i| {
            i.modifiers.command
                && (i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals))
        }) {
            self.ui_scale = (self.ui_scale + 0.1).min(2.5);
            scale_changed = true;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Minus)) {
            self.ui_scale = (self.ui_scale - 0.1).max(0.7);
            scale_changed = true;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Num0)) {
            self.ui_scale = self.ui_scale_default;
            scale_changed = true;
        }
        if scale_changed {
            ctx.set_pixels_per_point(self.ui_scale);
        }
    }

    fn drain_output(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.output_rx {
            loop {
                match rx.try_recv() {
                    Ok(chunk) => self.output.push_str(&chunk),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.output_running = false;
                        self.output_rx = None;
                        break;
                    }
                }
            }
        }
        if self.output_running {
            ctx.request_repaint();
        }
    }

    fn render(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::Frame::none()
                .inner_margin(egui::Margin::same(EDGE_PAD))
                .show(ui, |ui| {
                    let content_width = ui.available_width();
                    let available_height = ui.available_height();
                    let target_height = available_height - FIXED_STACK_HEIGHT - EDGE_PAD;
                    let output_height = if target_height < MIN_OUTPUT_HEIGHT {
                        target_height.max(0.0)
                    } else {
                        target_height
                    };

                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(content_width, 0.0),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                ui.label(
                                    egui::RichText::new("TOOLS")
                                        .size(30.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(180, 228, 200)),
                                );
                                ui.add_space(14.0);

                                /*
                                ui.add_sized(
                                    [content_width.min(520.0), 36.0],
                                    egui::TextEdit::singleline(&mut self.text)
                                        .hint_text("Type a command...")
                                        .font(egui::TextStyle::Monospace),
                                );

                                ui.add_space(18.0);
                                */

                                self.render_tool_buttons(ui);

                                ui.label(
                                    egui::RichText::new(if self.output_running {
                                        "RUNNING ..."
                                    } else {
                                        "OUTPUT"
                                    })
                                    .size(14.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(120, 200, 160)),
                                );

                                ui.add_space(6.0);

                                let frame =
                                    self.render_output_panel(ui, content_width, output_height);
                                self.update_output_autoscroll(ui, ctx, frame);

                                ui.add_space(EDGE_PAD);
                            },
                        );
                    });
                });
        });
    }

    fn render_tool_buttons(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(!self.output_running, |ui| {
            ui.with_layout(
                egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true),
                |ui| {
                    for tool in self.commands.iter() {
                        if style::glow_button(ui, &tool.name).clicked() {
                            let (tx, rx) = mpsc::channel();
                            self.output.clear();
                            self.output_running = true;
                            self.output_autoscroll = true;
                            self.output_rx = Some(rx);
                            tool.execute(tx);
                        }
                    }
                },
            );
        });
    }

    fn render_output_panel(
        &mut self,
        ui: &mut egui::Ui,
        content_width: f32,
        output_height: f32,
    ) -> egui::InnerResponse<egui::scroll_area::ScrollAreaOutput<()>> {
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(7, 7, 7))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(28, 32, 38)))
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::same(10.0))
            .show(ui, |ui| {
                ui.set_min_height(output_height);
                ui.set_width(content_width);
                let job = ansi::ansi_to_layout(&self.output, ui.style());
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    egui::ScrollArea::vertical()
                        .id_source("output_scroll")
                        .max_height(output_height - 20.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.add(egui::Label::new(job).selectable(true));
                                if self.output_autoscroll {
                                    ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                                }
                            });
                        })
                })
                .inner
            })
    }

    fn update_output_autoscroll(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        frame: egui::InnerResponse<egui::scroll_area::ScrollAreaOutput<()>>,
    ) {
        let scroll_output = frame.inner;
        let scroll_delta = ctx.input(|i| i.raw_scroll_delta);
        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let pointer_down = ctx.input(|i| i.pointer.primary_down());
        if let Some(pos) = pointer_pos {
            if frame.response.rect.contains(pos) {
                if scroll_delta.y != 0.0
                    || (pointer_down
                        && (scroll_output.state.offset.y - self.last_output_scroll_y).abs()
                            > f32::EPSILON)
                {
                    self.output_autoscroll = false;
                }
            }
        }
        self.last_output_scroll_y = scroll_output.state.offset.y;
        if !self.output_autoscroll {
            let button_size = egui::vec2(26.0, 26.0);
            let button_pos = egui::pos2(
                frame.response.rect.right() - button_size.x - 10.0,
                frame.response.rect.bottom() - button_size.y - 10.0,
            );
            let button_rect = egui::Rect::from_min_size(button_pos, button_size);
            if ui
                .put(
                    button_rect,
                    egui::Button::new("↓")
                        .fill(egui::Color32::from_rgb(20, 24, 28))
                        .stroke(egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgb(54, 210, 120),
                        )),
                )
                .clicked()
            {
                self.output_autoscroll = true;
                ctx.request_repaint();
            }
        }
    }
}

impl eframe::App for State {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        style::setup_style(ctx);

        self.handle_ui_scale(ctx);
        self.drain_output(ctx);
        self.reload_tools_if_changed();
        self.render(ctx);
    }
}
