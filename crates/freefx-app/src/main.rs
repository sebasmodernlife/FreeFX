use freefx_gui::FreeFxApp;

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("FreeFX — Guitar Amp & FX Suite")
            .with_inner_size([1180.0, 740.0])
            .with_min_inner_size([960.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "FreeFX",
        native_options,
        Box::new(|cc| Ok(Box::new(FreeFxApp::new(cc)))),
    )
}
