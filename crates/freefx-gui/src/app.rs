use std::path::PathBuf;

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui, pos2, vec2};
use freefx_audio::{
    AudioConfig, AudioEngine, AvailableDevices, InputChannelMode, OutputChannelMode,
    list_audio_devices,
};
use freefx_dsp::{
    AmpModel, CabModel, EQ_BAND_LABELS, MeterSnapshot, Preset, RigParams, factory_presets,
};

use crate::theme::{
    ACCENT_BLUE, ACCENT_CRIMSON, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_VIOLET, BG_DARK,
    BORDER_SUBTLE, PANEL_BG, PANEL_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, apply_studio_theme,
};
use crate::widgets::{led_toggle, peak_meter, rotary_knob};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    PreFx,
    Amp,
    Cab,
    Eq,
    PostFx,
}

pub struct FreeFxApp {
    engine: AudioEngine,
    params: RigParams,
    presets: Vec<Preset>,
    selected_preset: usize,
    active_tab: ActiveTab,
    show_tuner: bool,
    show_audio_settings: bool,
    draft_audio_config: AudioConfig,
    devices: AvailableDevices,
    audio_error: Option<String>,
    save_preset_name: String,
    preset_status: Option<String>,
}

impl FreeFxApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_studio_theme(&cc.egui_ctx);

        let mut presets = factory_presets();
        Self::load_user_presets(&mut presets);

        let selected_preset = 1.min(presets.len().saturating_sub(1)); // British Crunch default
        let params = presets
            .get(selected_preset)
            .map(|p| p.params.clone())
            .unwrap_or_default();

        let devices = list_audio_devices();
        let mut audio_config = AudioConfig::default();

        // Auto-select Behringer UM2 ("USB Audio CODEC") if present, and show explicit output device
        if let Some(um2_in) = devices
            .inputs
            .iter()
            .find(|d| d.name.to_lowercase().contains("usb audio codec"))
        {
            audio_config.input_device = Some(um2_in.name.clone());
            audio_config.input_channel = InputChannelMode::Channel2;
        } else if let Some(ref def_in) = devices.default_input {
            audio_config.input_device = Some(def_in.clone());
        }

        if let Some(ref def_out) = devices.default_output {
            audio_config.output_device = Some(def_out.clone());
        } else if let Some(first_out) = devices.outputs.first() {
            audio_config.output_device = Some(first_out.name.clone());
        }

        let draft_audio_config = audio_config.clone();
        let engine = AudioEngine::new(params.clone(), audio_config);

        Self {
            engine,
            params,
            presets,
            selected_preset,
            active_tab: ActiveTab::Amp,
            show_tuner: false,
            show_audio_settings: false,
            draft_audio_config,
            devices,
            audio_error: None,
            save_preset_name: String::from("My Custom Tone"),
            preset_status: None,
        }
    }

    fn presets_dir() -> PathBuf {
        PathBuf::from("presets")
    }

    fn load_user_presets(presets: &mut Vec<Preset>) {
        let dir = Self::presets_dir();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json")
                    && let Ok(text) = std::fs::read_to_string(&path)
                    && let Ok(preset) = serde_json::from_str::<Preset>(&text)
                {
                    presets.push(preset);
                }
            }
        }
    }

    fn save_current_preset(&mut self) {
        let name = self.save_preset_name.trim();
        if name.is_empty() {
            return;
        }
        let dir = Self::presets_dir();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.preset_status = Some(format!("Error: {e}"));
            return;
        }
        let safe_name: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let path = dir.join(format!("{safe_name}.json"));
        let preset = Preset {
            name: name.to_string(),
            category: "User".into(),
            params: self.params.clone(),
        };
        match serde_json::to_string_pretty(&preset)
            .map_err(|e| e.to_string())
            .and_then(|json| std::fs::write(&path, json).map_err(|e| e.to_string()))
        {
            Ok(()) => {
                if let Some(pos) = self.presets.iter().position(|p| p.name == preset.name) {
                    self.presets[pos] = preset;
                    self.selected_preset = pos;
                } else {
                    self.presets.push(preset);
                    self.selected_preset = self.presets.len() - 1;
                }
                self.preset_status = Some(format!("Saved to {}", path.display()));
            }
            Err(e) => {
                self.preset_status = Some(format!("Save failed: {e}"));
            }
        }
    }

    fn select_preset(&mut self, idx: usize) {
        if let Some(p) = self.presets.get(idx) {
            self.selected_preset = idx;
            let mute = self.params.tuner_mute;
            self.params = p.params.clone();
            self.params.tuner_mute = mute;
            self.engine.update_params(&self.params);
        }
    }
}

impl eframe::App for FreeFxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep meters and tuner responsive at ~60fps
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        let meters = self.engine.meters();
        let prev_params = self.params.clone();

        // Top Bar (Logo, Input/Gate, Presets, Tuner, Audio Settings, Output)
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(PANEL_BG)
                    .inner_margin(Margin::symmetric(14, 10))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                self.render_top_bar(ui, meters);
            });

        // Bottom Status Bar
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(16, 19, 24))
                    .inner_margin(Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                self.render_status_bar(ui, meters);
            });

        // Main Workspace
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                self.render_signal_chain_tabs(ui);
                ui.add_space(14.0);

                egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                    ActiveTab::PreFx => self.render_pre_fx(ui),
                    ActiveTab::Amp => self.render_amp(ui),
                    ActiveTab::Cab => self.render_cab(ui),
                    ActiveTab::Eq => self.render_eq(ui),
                    ActiveTab::PostFx => self.render_post_fx(ui),
                });
            });

        // Modals
        if self.show_tuner {
            self.render_tuner_window(ctx, meters);
        }
        if self.show_audio_settings {
            self.render_audio_settings_window(ctx);
        }

        if self.params != prev_params {
            self.engine.update_params(&self.params);
        }
    }
}

impl FreeFxApp {
    fn render_top_bar(&mut self, ui: &mut Ui, meters: MeterSnapshot) {
        ui.horizontal(|ui| {
            // Brand Badge
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("FREEFX")
                        .size(20.0)
                        .strong()
                        .color(ACCENT_GOLD),
                );
                ui.label(
                    RichText::new("GUITAR AMP SUITE")
                        .size(9.0)
                        .color(TEXT_MUTED),
                );
            });

            ui.separator();

            // Input Meter + Gain + Gate
            peak_meter(ui, meters.input_peak, vec2(10.0, 42.0));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("IN").size(10.0).strong().color(TEXT_MUTED));
                    ui.add(
                        egui::Slider::new(&mut self.params.input_gain_db, -24.0..=24.0)
                            .show_value(true)
                            .suffix(" dB")
                            .fixed_decimals(1),
                    );
                });
                ui.horizontal(|ui| {
                    led_toggle(ui, &mut self.params.gate.enabled, ACCENT_EMERALD, "GATE");
                    ui.add(
                        egui::Slider::new(&mut self.params.gate.threshold_db, -90.0..=-10.0)
                            .show_value(true)
                            .suffix(" dB")
                            .fixed_decimals(0),
                    );
                });
            });

            ui.separator();

            // Neural DSP-style Transpose Control (-12 to +12 semitones)
            ui.vertical(|ui| {
                let st = self.params.transpose_semitones;
                let active = st != 0;
                ui.label(
                    RichText::new("TRANSPOSE")
                        .size(9.5)
                        .strong()
                        .color(if active { ACCENT_CYAN } else { TEXT_MUTED }),
                );
                ui.horizontal(|ui| {
                    if ui.small_button("−").clicked() {
                        self.params.transpose_semitones = (st - 1).max(-12);
                    }
                    let label = if st > 0 {
                        format!("+{st} st")
                    } else {
                        format!("{st} st")
                    };
                    let val_btn = egui::Button::new(
                        RichText::new(label)
                            .strong()
                            .size(11.5)
                            .color(if active { Color32::BLACK } else { TEXT_PRIMARY }),
                    )
                    .fill(if active { ACCENT_CYAN } else { PANEL_ELEVATED })
                    .min_size(vec2(46.0, 20.0));
                    if ui
                        .add(val_btn)
                        .on_hover_text("Click to reset to 0 st (range: -12 to +12 semitones)")
                        .clicked()
                    {
                        self.params.transpose_semitones = 0;
                    }
                    if ui.small_button("+").clicked() {
                        self.params.transpose_semitones = (st + 1).min(12);
                    }
                });
            });

            ui.separator();

            // Preset Selector
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() && !self.presets.is_empty() {
                        let next = (self.selected_preset + self.presets.len() - 1) % self.presets.len();
                        self.select_preset(next);
                    }

                    let current_name = self
                        .presets
                        .get(self.selected_preset)
                        .map(|p| p.name.as_str())
                        .unwrap_or("Custom");

                    egui::ComboBox::from_id_salt("preset_selector")
                        .width(190.0)
                        .selected_text(RichText::new(current_name).strong())
                        .show_ui(ui, |ui| {
                            let names: Vec<(usize, String, String)> = self
                                .presets
                                .iter()
                                .enumerate()
                                .map(|(i, p)| (i, p.name.clone(), p.category.clone()))
                                .collect();
                            for (idx, name, cat) in names {
                                let label = format!("[{cat}] {name}");
                                if ui
                                    .selectable_label(self.selected_preset == idx, label)
                                    .clicked()
                                {
                                    self.select_preset(idx);
                                }
                            }
                        });

                    if ui.button("▶").clicked() && !self.presets.is_empty() {
                        let next = (self.selected_preset + 1) % self.presets.len();
                        self.select_preset(next);
                    }
                });

                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.save_preset_name)
                            .desired_width(135.0)
                            .hint_text("Preset name..."),
                    );
                    if ui.button("Save").clicked() {
                        self.save_current_preset();
                    }
                });
            });

            ui.separator();

            // Action Buttons (Demo Riff, Tuner, Audio Settings)
            let demo_on = self.engine.demo_mode();
            let demo_btn = egui::Button::new(
                RichText::new(if demo_on { "■ Stop Demo" } else { "▶ Demo Riff" })
                    .strong()
                    .color(if demo_on { Color32::BLACK } else { TEXT_PRIMARY }),
            )
            .fill(if demo_on { ACCENT_EMERALD } else { PANEL_ELEVATED });
            if ui.add(demo_btn).on_hover_text("Play built-in synthetic guitar riff to audition tones").clicked() {
                self.engine.set_demo_mode(!demo_on);
            }

            let tuner_btn = egui::Button::new(
                RichText::new("♫ Tuner")
                    .strong()
                    .color(if self.show_tuner { Color32::BLACK } else { TEXT_PRIMARY }),
            )
            .fill(if self.show_tuner { ACCENT_CYAN } else { PANEL_ELEVATED });
            if ui.add(tuner_btn).clicked() {
                self.show_tuner = !self.show_tuner;
            }

            let audio_btn = egui::Button::new(
                RichText::new("⚙ Audio")
                    .strong()
                    .color(if self.show_audio_settings { Color32::BLACK } else { TEXT_PRIMARY }),
            )
            .fill(if self.show_audio_settings { ACCENT_GOLD } else { PANEL_ELEVATED });
            if ui.add(audio_btn).clicked() {
                self.devices = list_audio_devices();
                self.draft_audio_config = self.engine.config().clone();
                self.show_audio_settings = !self.show_audio_settings;
            }

            // Right-aligned Output Controls
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                peak_meter(ui, meters.output_peak_r, vec2(8.0, 42.0));
                peak_meter(ui, meters.output_peak_l, vec2(8.0, 42.0));
                ui.vertical(|ui| {
                    ui.label(RichText::new("OUT").size(10.0).strong().color(TEXT_MUTED));
                    ui.add(
                        egui::Slider::new(&mut self.params.output_gain_db, -24.0..=12.0)
                            .show_value(true)
                            .suffix(" dB")
                            .fixed_decimals(1),
                    );
                });
            });
        });
    }

    fn render_signal_chain_tabs(&mut self, ui: &mut Ui) {
        let tabs: [(ActiveTab, &str, bool, Color32); 5] = [
            (
                ActiveTab::PreFx,
                "1. PRE-FX STOMPS",
                self.params.compressor.enabled
                    || self.params.overdrive.enabled
                    || self.params.fuzz.enabled,
                ACCENT_EMERALD,
            ),
            (
                ActiveTab::Amp,
                "2. AMP HEAD",
                self.params.amp.enabled,
                ACCENT_GOLD,
            ),
            (
                ActiveTab::Cab,
                "3. CABINET SIM",
                self.params.cab.enabled,
                ACCENT_CYAN,
            ),
            (
                ActiveTab::Eq,
                "4. 9-BAND EQ",
                self.params.eq.enabled,
                ACCENT_BLUE,
            ),
            (
                ActiveTab::PostFx,
                "5. POST-FX RACK",
                self.params.chorus.enabled
                    || self.params.phaser.enabled
                    || self.params.slicer.enabled
                    || self.params.delay.enabled
                    || self.params.reverb.enabled,
                ACCENT_VIOLET,
            ),
        ];

        ui.horizontal(|ui| {
            let total_w = ui.available_width();
            let card_w = (total_w - 40.0) / 5.0;

            for (tab, label, is_active, accent) in tabs {
                let selected = self.active_tab == tab;
                let bg = if selected {
                    Color32::from_rgb(34, 40, 52)
                } else {
                    PANEL_BG
                };
                let stroke = if selected {
                    Stroke::new(1.8_f32, accent)
                } else {
                    Stroke::new(1.0_f32, BORDER_SUBTLE)
                };

                let frame = Frame::new()
                    .fill(bg)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 10));

                let resp = frame
                    .show(ui, |ui| {
                        ui.set_min_width(card_w - 24.0);
                        ui.horizontal(|ui| {
                            let (led_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                led_rect.center(),
                                4.0,
                                if is_active { accent } else { Color32::from_rgb(60, 66, 78) },
                            );
                            ui.label(
                                RichText::new(label)
                                    .size(12.0)
                                    .strong()
                                    .color(if selected { Color32::WHITE } else { TEXT_PRIMARY }),
                            );
                        });
                    })
                    .response
                    .interact(egui::Sense::click());

                if resp.clicked() {
                    self.active_tab = tab;
                }
            }
        });
    }

    fn render_pre_fx(&mut self, ui: &mut Ui) {
        ui.columns(3, |cols| {
            // Compressor Pedal (Cyan)
            pedal_frame(&mut cols[0], "DYNA COMP", "OPTICAL COMPRESSOR", ACCENT_CYAN, &mut self.params.compressor.enabled, |ui| {
                ui.columns(2, |c| {
                    rotary_knob(&mut c[0], "SUSTAIN", &mut self.params.compressor.sustain, 0.0..=1.0, 0.4, ACCENT_CYAN, 58.0, "");
                    rotary_knob(&mut c[1], "ATTACK", &mut self.params.compressor.attack, 0.0..=1.0, 0.35, ACCENT_CYAN, 58.0, "");
                });
                ui.add_space(12.0);
                ui.columns(2, |c| {
                    rotary_knob(&mut c[0], "MIX", &mut self.params.compressor.mix, 0.0..=1.0, 0.75, ACCENT_CYAN, 58.0, "");
                    rotary_knob(&mut c[1], "LEVEL", &mut self.params.compressor.level, 0.0..=1.0, 0.6, ACCENT_CYAN, 58.0, "");
                });
            });

            // Overdrive Pedal (Emerald Tube Screamer)
            pedal_frame(&mut cols[1], "GREEN DRIVE", "OVERDRIVE / BOOST", ACCENT_EMERALD, &mut self.params.overdrive.enabled, |ui| {
                ui.columns(2, |c| {
                    rotary_knob(&mut c[0], "DRIVE", &mut self.params.overdrive.drive, 0.0..=1.0, 0.35, ACCENT_EMERALD, 62.0, "");
                    rotary_knob(&mut c[1], "TONE", &mut self.params.overdrive.tone, 0.0..=1.0, 0.6, ACCENT_EMERALD, 62.0, "");
                });
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    rotary_knob(ui, "LEVEL", &mut self.params.overdrive.level, 0.0..=1.0, 0.75, ACCENT_EMERALD, 66.0, "");
                });
            });

            // Fuzz Pedal (Crimson)
            pedal_frame(&mut cols[2], "SILICON FUZZ", "ASYMMETRIC FUZZ", ACCENT_CRIMSON, &mut self.params.fuzz.enabled, |ui| {
                ui.columns(2, |c| {
                    rotary_knob(&mut c[0], "FUZZ", &mut self.params.fuzz.gain, 0.0..=1.0, 0.7, ACCENT_CRIMSON, 62.0, "");
                    rotary_knob(&mut c[1], "TONE", &mut self.params.fuzz.tone, 0.0..=1.0, 0.5, ACCENT_CRIMSON, 62.0, "");
                });
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    rotary_knob(ui, "LEVEL", &mut self.params.fuzz.level, 0.0..=1.0, 0.65, ACCENT_CRIMSON, 66.0, "");
                });
            });
        });
    }

    fn render_amp(&mut self, ui: &mut Ui) {
        let accent = match self.params.amp.model {
            AmpModel::Clean => ACCENT_CYAN,
            AmpModel::Crunch => ACCENT_GOLD,
            AmpModel::HighGain => ACCENT_CRIMSON,
        };

        // Amp Model Selector Bar
        ui.horizontal(|ui| {
            ui.label(RichText::new("AMP MODEL:").size(12.0).strong().color(TEXT_MUTED));
            for model in AmpModel::ALL {
                let selected = self.params.amp.model == model;
                let btn = egui::Button::new(
                    RichText::new(model.label())
                        .strong()
                        .color(if selected { Color32::BLACK } else { TEXT_PRIMARY }),
                )
                .fill(if selected { accent } else { PANEL_ELEVATED });
                if ui.add(btn).clicked() {
                    self.params.amp.model = model;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                led_toggle(ui, &mut self.params.amp.enabled, accent, "AMP POWER");
            });
        });

        ui.add_space(12.0);

        // Luxury Amp Head Enclosure
        Frame::new()
            .fill(Color32::from_rgb(18, 21, 27))
            .stroke(Stroke::new(2.0_f32, accent.linear_multiply(0.6)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                // Amp Grille Header
                Frame::new()
                    .fill(Color32::from_rgb(12, 14, 18))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(20, 22))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(self.params.amp.model.label().to_uppercase())
                                    .size(28.0)
                                    .strong()
                                    .color(accent),
                            );
                            ui.label(
                                RichText::new(self.params.amp.model.subtitle())
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });

                ui.add_space(20.0);

                // Brushed Control Faceplate
                Frame::new()
                    .fill(Color32::from_rgb(26, 30, 38))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(18, 20))
                    .show(ui, |ui| {
                        ui.columns(6, |cols| {
                            rotary_knob(&mut cols[0], "GAIN", &mut self.params.amp.gain, 0.0..=10.0, 5.5, accent, 72.0, "");
                            rotary_knob(&mut cols[1], "BASS", &mut self.params.amp.bass, 0.0..=10.0, 5.0, accent, 72.0, "");
                            rotary_knob(&mut cols[2], "MID", &mut self.params.amp.mid, 0.0..=10.0, 5.0, accent, 72.0, "");
                            rotary_knob(&mut cols[3], "TREBLE", &mut self.params.amp.treble, 0.0..=10.0, 5.5, accent, 72.0, "");
                            rotary_knob(&mut cols[4], "PRESENCE", &mut self.params.amp.presence, 0.0..=10.0, 5.5, accent, 72.0, "");
                            rotary_knob(&mut cols[5], "MASTER", &mut self.params.amp.master, 0.0..=10.0, 6.0, accent, 72.0, "");
                        });
                    });
            });
    }

    fn render_cab(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(1.5_f32, ACCENT_CYAN.linear_multiply(0.5)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("CABINET SIMULATOR")
                            .size(18.0)
                            .strong()
                            .color(ACCENT_CYAN),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        led_toggle(ui, &mut self.params.cab.enabled, ACCENT_CYAN, "CAB ACTIVE");
                    });
                });

                ui.add_space(14.0);

                ui.horizontal(|ui| {
                    for cab in CabModel::ALL {
                        let selected = self.params.cab.model == cab;
                        let btn = egui::Button::new(
                            RichText::new(cab.label())
                                .strong()
                                .color(if selected { Color32::BLACK } else { TEXT_PRIMARY }),
                        )
                        .fill(if selected { ACCENT_CYAN } else { PANEL_ELEVATED });
                        if ui.add(btn).clicked() {
                            self.params.cab.model = cab;
                        }
                    }
                });

                ui.add_space(20.0);

                ui.columns(4, |cols| {
                    rotary_knob(
                        &mut cols[0],
                        "LOW CUT",
                        &mut self.params.cab.low_cut_hz,
                        40.0..=250.0,
                        80.0,
                        ACCENT_CYAN,
                        72.0,
                        " Hz",
                    );
                    rotary_knob(
                        &mut cols[1],
                        "HIGH CUT",
                        &mut self.params.cab.high_cut_hz,
                        3500.0..=12000.0,
                        7800.0,
                        ACCENT_CYAN,
                        72.0,
                        " Hz",
                    );
                    rotary_knob(
                        &mut cols[2],
                        "MIC AXIS",
                        &mut self.params.cab.mic_axis,
                        -1.0..=1.0,
                        0.15,
                        ACCENT_GOLD,
                        72.0,
                        "",
                    );
                    rotary_knob(
                        &mut cols[3],
                        "CAB LEVEL",
                        &mut self.params.cab.level,
                        0.0..=1.0,
                        0.75,
                        ACCENT_EMERALD,
                        72.0,
                        "",
                    );
                });
            });
    }

    fn render_eq(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(1.5_f32, ACCENT_BLUE.linear_multiply(0.5)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("9-BAND GRAPHIC EQUALIZER")
                            .size(18.0)
                            .strong()
                            .color(ACCENT_BLUE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        led_toggle(ui, &mut self.params.eq.enabled, ACCENT_BLUE, "EQ ACTIVE");
                        if ui.button("Reset Flat").clicked() {
                            self.params.eq.bands_db = [0.0; 9];
                        }
                    });
                });

                ui.add_space(20.0);

                ui.columns(9, |cols| {
                    for i in 0..9 {
                        cols[i].vertical_centered(|ui| {
                            ui.label(
                                RichText::new(format!("{:+.1}", self.params.eq.bands_db[i]))
                                    .size(10.5)
                                    .color(if self.params.eq.bands_db[i].abs() > 0.1 {
                                        ACCENT_GOLD
                                    } else {
                                        TEXT_MUTED
                                    }),
                            );
                            ui.add(
                                egui::Slider::new(&mut self.params.eq.bands_db[i], -12.0..=12.0)
                                    .vertical()
                                    .show_value(false),
                            );
                            ui.label(
                                RichText::new(EQ_BAND_LABELS[i])
                                    .size(11.5)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                        });
                    }
                });
            });
    }

    fn render_post_fx(&mut self, ui: &mut Ui) {
        ui.columns(2, |cols| {
            // Stereo Chorus
            pedal_frame(&mut cols[0], "DIMENSION CHORUS", "STEREO MODULATION", ACCENT_CYAN, &mut self.params.chorus.enabled, |ui| {
                ui.columns(3, |c| {
                    rotary_knob(&mut c[0], "RATE", &mut self.params.chorus.rate_hz, 0.1..=6.0, 0.8, ACCENT_CYAN, 58.0, " Hz");
                    rotary_knob(&mut c[1], "DEPTH", &mut self.params.chorus.depth, 0.0..=1.0, 0.35, ACCENT_CYAN, 58.0, "");
                    rotary_knob(&mut c[2], "MIX", &mut self.params.chorus.mix, 0.0..=1.0, 0.3, ACCENT_CYAN, 58.0, "");
                });
            });

            cols[0].add_space(12.0);

            // Stereo Delay
            pedal_frame(&mut cols[0], "CHRONO DELAY", "STEREO / PING-PONG", ACCENT_GOLD, &mut self.params.delay.enabled, |ui| {
                ui.columns(4, |c| {
                    rotary_knob(&mut c[0], "TIME", &mut self.params.delay.time_ms, 40.0..=1500.0, 380.0, ACCENT_GOLD, 54.0, " ms");
                    rotary_knob(&mut c[1], "FDBK", &mut self.params.delay.feedback, 0.0..=0.88, 0.3, ACCENT_GOLD, 54.0, "");
                    rotary_knob(&mut c[2], "TONE", &mut self.params.delay.tone, 0.0..=1.0, 0.55, ACCENT_GOLD, 54.0, "");
                    rotary_knob(&mut c[3], "MIX", &mut self.params.delay.mix, 0.0..=1.0, 0.25, ACCENT_GOLD, 54.0, "");
                });
                ui.add_space(6.0);
                ui.checkbox(&mut self.params.delay.ping_pong, "Ping-Pong Stereo Bounce");
            });

            // Stereo Phaser
            pedal_frame(&mut cols[1], "PHASE 90X", "4-STAGE STEREO PHASER", ACCENT_CRIMSON, &mut self.params.phaser.enabled, |ui| {
                ui.columns(4, |c| {
                    rotary_knob(&mut c[0], "RATE", &mut self.params.phaser.rate_hz, 0.1..=5.0, 0.5, ACCENT_CRIMSON, 54.0, " Hz");
                    rotary_knob(&mut c[1], "DEPTH", &mut self.params.phaser.depth, 0.0..=1.0, 0.5, ACCENT_CRIMSON, 54.0, "");
                    rotary_knob(&mut c[2], "RES", &mut self.params.phaser.feedback, 0.0..=0.85, 0.35, ACCENT_CRIMSON, 54.0, "");
                    rotary_knob(&mut c[3], "MIX", &mut self.params.phaser.mix, 0.0..=1.0, 0.3, ACCENT_CRIMSON, 54.0, "");
                });
            });

            cols[1].add_space(12.0);

            // Stereo Reverb
            pedal_frame(&mut cols[1], "HALL REVERB", "STEREO AMBIENCE", ACCENT_VIOLET, &mut self.params.reverb.enabled, |ui| {
                ui.columns(3, |c| {
                    rotary_knob(&mut c[0], "DECAY", &mut self.params.reverb.decay, 0.0..=1.0, 0.5, ACCENT_VIOLET, 58.0, "");
                    rotary_knob(&mut c[1], "DAMP", &mut self.params.reverb.damping, 0.0..=1.0, 0.45, ACCENT_VIOLET, 58.0, "");
                    rotary_knob(&mut c[2], "MIX", &mut self.params.reverb.mix, 0.0..=1.0, 0.24, ACCENT_VIOLET, 58.0, "");
                });
            });
        });

        ui.add_space(12.0);

        // Rhythmic Slicer / Tremolo (16th-note BPM synced, signature Muse synth-chopper)
        pedal_frame(
            ui,
            "SYNTH SLICER / TREMOLO",
            "16TH-NOTE BPM CHOPPER (MAP OF THE PROBLEMATIQUE)",
            ACCENT_EMERALD,
            &mut self.params.slicer.enabled,
            |ui| {
                ui.columns(3, |c| {
                    rotary_knob(
                        &mut c[0],
                        "TEMPO",
                        &mut self.params.slicer.bpm,
                        60.0..=220.0,
                        125.0,
                        ACCENT_EMERALD,
                        60.0,
                        " BPM",
                    );
                    rotary_knob(
                        &mut c[1],
                        "DEPTH",
                        &mut self.params.slicer.depth,
                        0.0..=1.0,
                        0.85,
                        ACCENT_EMERALD,
                        60.0,
                        "",
                    );
                    rotary_knob(
                        &mut c[2],
                        "SHAPE",
                        &mut self.params.slicer.shape,
                        0.0..=1.0,
                        0.85,
                        ACCENT_GOLD,
                        60.0,
                        "",
                    );
                });
            },
        );
    }

    fn render_tuner_window(&mut self, ctx: &egui::Context, meters: MeterSnapshot) {
        let mut open = self.show_tuner;
        egui::Window::new("Chromatic Tuner")
            .open(&mut open)
            .resizable(false)
            .default_width(360.0)
            .show(ctx, |ui| {
                let t = meters.tuner;
                let in_tune = t.detected && t.cents.abs() <= 3.5;

                ui.vertical_centered(|ui| {
                    let note_str = if t.detected {
                        format!("{}{}", t.note_name, t.octave)
                    } else {
                        "--".into()
                    };
                    let note_color = if in_tune {
                        ACCENT_EMERALD
                    } else if t.detected {
                        ACCENT_GOLD
                    } else {
                        TEXT_MUTED
                    };

                    ui.label(RichText::new(note_str).size(56.0).strong().color(note_color));
                    let freq_str = if t.detected {
                        format!("{:.1} Hz  ({:+.1} cents)", t.frequency_hz, t.cents)
                    } else {
                        "Play a note...".into()
                    };
                    ui.label(RichText::new(freq_str).size(13.0).color(TEXT_MUTED));
                });

                ui.add_space(12.0);

                // Precision Cents Bar (-50 to +50)
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, 6.0, Color32::from_rgb(10, 12, 16));
                painter.rect_stroke(rect, 6.0, Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);

                // Center target line
                let cx = rect.center().x;
                painter.line_segment(
                    [pos2(cx, rect.top() + 3.0), pos2(cx, rect.bottom() - 3.0)],
                    Stroke::new(2.0_f32, ACCENT_EMERALD),
                );

                if t.detected {
                    let norm = (t.cents / 50.0).clamp(-1.0, 1.0);
                    let needle_x = cx + norm * (rect.width() * 0.45);
                    let needle_color = if in_tune { ACCENT_EMERALD } else { ACCENT_CRIMSON };
                    painter.rect_filled(
                        egui::Rect::from_center_size(pos2(needle_x, rect.center().y), vec2(10.0, 24.0)),
                        3.0,
                        needle_color,
                    );
                }

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.params.tuner_mute, "Mute Output while tuning");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.params.tuner_ref_hz)
                                .range(415.0..=465.0)
                                .speed(0.5)
                                .prefix("A4 = ")
                                .suffix(" Hz"),
                        );
                    });
                });
            });
        self.show_tuner = open;
    }

    fn render_audio_settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_audio_settings;
        egui::Window::new("Audio Interface & Latency Settings")
            .open(&mut open)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Behringer UM2 Tip:")
                            .strong()
                            .color(ACCENT_GOLD),
                    );
                    ui.label(
                        RichText::new("Select 'USB Audio CODEC' + Channel 2 (Inst Hi-Z), 48000 Hz, 128 samples.")
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                });

                ui.separator();

                egui::Grid::new("audio_settings_grid")
                    .num_columns(2)
                    .spacing([14.0, 10.0])
                    .show(ui, |ui| {
                        // Input Device
                        ui.label(format!("Input Device ({}):", self.devices.inputs.len()));
                        let in_label = self
                            .draft_audio_config
                            .input_device
                            .as_deref()
                            .unwrap_or("System Default");
                        egui::ComboBox::from_id_salt("in_dev_cb")
                            .width(290.0)
                            .selected_text(in_label)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(self.draft_audio_config.input_device.is_none(), "System Default")
                                    .clicked()
                                {
                                    self.draft_audio_config.input_device = None;
                                }
                                for dev in &self.devices.inputs {
                                    let sel = self.draft_audio_config.input_device.as_deref() == Some(dev.name.as_str());
                                    let display = if dev.is_default {
                                        format!("{} ({} ch) [Default]", dev.name, dev.channels)
                                    } else {
                                        format!("{} ({} ch)", dev.name, dev.channels)
                                    };
                                    if ui.selectable_label(sel, display).clicked() {
                                        self.draft_audio_config.input_device = Some(dev.name.clone());
                                    }
                                }
                            });
                        ui.end_row();

                        // Input Channel
                        ui.label("Input Channel:");
                        egui::ComboBox::from_id_salt("in_ch_cb")
                            .width(290.0)
                            .selected_text(self.draft_audio_config.input_channel.label())
                            .show_ui(ui, |ui| {
                                for mode in InputChannelMode::ALL {
                                    if ui
                                        .selectable_label(self.draft_audio_config.input_channel == mode, mode.label())
                                        .clicked()
                                    {
                                        self.draft_audio_config.input_channel = mode;
                                    }
                                }
                            });
                        ui.end_row();

                        // Output Device
                        ui.label(format!("Output Device ({}):", self.devices.outputs.len()));
                        let out_label = self
                            .draft_audio_config
                            .output_device
                            .as_deref()
                            .unwrap_or("System Default");
                        egui::ComboBox::from_id_salt("out_dev_cb")
                            .width(290.0)
                            .selected_text(out_label)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(self.draft_audio_config.output_device.is_none(), "System Default")
                                    .clicked()
                                {
                                    self.draft_audio_config.output_device = None;
                                }
                                for dev in &self.devices.outputs {
                                    let sel = self.draft_audio_config.output_device.as_deref() == Some(dev.name.as_str());
                                    let display = if dev.is_default {
                                        format!("{} ({} ch) [Default]", dev.name, dev.channels)
                                    } else {
                                        format!("{} ({} ch)", dev.name, dev.channels)
                                    };
                                    if ui.selectable_label(sel, display).clicked() {
                                        self.draft_audio_config.output_device = Some(dev.name.clone());
                                    }
                                }
                            });
                        ui.end_row();

                        // Output Channel
                        ui.label("Output Channel:");
                        egui::ComboBox::from_id_salt("out_ch_cb")
                            .width(290.0)
                            .selected_text(self.draft_audio_config.output_channel.label())
                            .show_ui(ui, |ui| {
                                for mode in OutputChannelMode::ALL {
                                    if ui
                                        .selectable_label(self.draft_audio_config.output_channel == mode, mode.label())
                                        .clicked()
                                    {
                                        self.draft_audio_config.output_channel = mode;
                                    }
                                }
                            });
                        ui.end_row();

                        // Sample Rate
                        ui.label("Sample Rate:");
                        egui::ComboBox::from_id_salt("sr_cb")
                            .width(270.0)
                            .selected_text(format!("{} Hz", self.draft_audio_config.sample_rate))
                            .show_ui(ui, |ui| {
                                for sr in [44_100, 48_000, 88_200, 96_000] {
                                    if ui
                                        .selectable_label(self.draft_audio_config.sample_rate == sr, format!("{sr} Hz"))
                                        .clicked()
                                    {
                                        self.draft_audio_config.sample_rate = sr;
                                    }
                                }
                            });
                        ui.end_row();

                        // Buffer Size
                        ui.label("Buffer Size:");
                        egui::ComboBox::from_id_salt("buf_cb")
                            .width(270.0)
                            .selected_text(format!("{} samples", self.draft_audio_config.buffer_size))
                            .show_ui(ui, |ui| {
                                for buf in [64, 128, 256, 512, 1024] {
                                    let est = (buf as f32 * 2.0) / (self.draft_audio_config.sample_rate as f32) * 1000.0;
                                    if ui
                                        .selectable_label(
                                            self.draft_audio_config.buffer_size == buf,
                                            format!("{buf} samples (~{est:.1} ms)"),
                                        )
                                        .clicked()
                                    {
                                        self.draft_audio_config.buffer_size = buf;
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label("Estimated Latency:");
                        ui.label(
                            RichText::new(format!(
                                "~{:.2} ms round-trip",
                                self.draft_audio_config.estimated_latency_ms()
                            ))
                            .strong()
                            .color(ACCENT_EMERALD),
                        );
                        ui.end_row();
                    });

                if let Some(ref err) = self.audio_error {
                    ui.add_space(6.0);
                    ui.label(RichText::new(err).color(ACCENT_CRIMSON));
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("↻ Refresh Devices").clicked() {
                        self.devices = list_audio_devices();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let apply_btn = egui::Button::new(
                            RichText::new("Apply & Restart Engine").strong().color(Color32::BLACK),
                        )
                        .fill(ACCENT_GOLD);
                        if ui.add(apply_btn).clicked() {
                            match self.engine.apply_config(self.draft_audio_config.clone()) {
                                Ok(()) => self.audio_error = None,
                                Err(e) => self.audio_error = Some(e.to_string()),
                            }
                        }
                    });
                });
            });
        self.show_audio_settings = open;
    }

    fn render_status_bar(&self, ui: &mut Ui, meters: MeterSnapshot) {
        ui.horizontal(|ui| {
            let dot_color = if self.engine.is_running() {
                ACCENT_EMERALD
            } else {
                ACCENT_CRIMSON
            };
            let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 4.0, dot_color);

            ui.label(
                RichText::new(self.engine.status_message())
                    .size(11.0)
                    .color(TEXT_MUTED),
            );

            if let Some(ref msg) = self.preset_status {
                ui.separator();
                ui.label(RichText::new(msg).size(11.0).color(ACCENT_GOLD));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if meters.tuner.detected {
                    let col = if meters.tuner.cents.abs() <= 3.5 {
                        ACCENT_EMERALD
                    } else {
                        ACCENT_CYAN
                    };
                    ui.label(
                        RichText::new(format!(
                            "Tuner: {}{} ({:+.0}c)",
                            meters.tuner.note_name, meters.tuner.octave, meters.tuner.cents
                        ))
                        .size(11.0)
                        .strong()
                        .color(col),
                    );
                } else {
                    ui.label(
                        RichText::new("Double-click knob to reset • Shift+drag for fine control")
                            .size(10.5)
                            .color(TEXT_MUTED),
                    );
                }
            });
        });
    }
}

fn pedal_frame(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    accent: Color32,
    enabled: &mut bool,
    body: impl FnOnce(&mut Ui),
) {
    let border = if *enabled {
        accent.linear_multiply(0.75)
    } else {
        BORDER_SUBTLE
    };

    Frame::new()
        .fill(PANEL_BG)
        .stroke(Stroke::new(1.5_f32, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(15.0)
                            .strong()
                            .color(if *enabled { accent } else { TEXT_MUTED }),
                    );
                    ui.label(RichText::new(subtitle).size(9.5).color(TEXT_MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    led_toggle(ui, enabled, accent, if *enabled { "ON" } else { "BYPASS" });
                });
            });
            ui.separator();
            ui.add_space(8.0);
            body(ui);
        });
}
