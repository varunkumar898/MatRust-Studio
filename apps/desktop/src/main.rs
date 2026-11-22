//! Entry point for the MATSTUDIO desktop GUI.

use matrust_studio::app::MatStudioApp;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("MATSTUDIO"),
        ..Default::default()
    };

    eframe::run_native(
        "MATSTUDIO",
        native_options,
        Box::new(|cc| {
            #[cfg(debug_assertions)]
            {
                if let Some(gl) = &cc.gl {
                    use eframe::glow::HasContext;
                    let renderer = unsafe { gl.get_parameter_string(eframe::glow::RENDERER) };
                    let version = unsafe { gl.get_parameter_string(eframe::glow::VERSION) };
                    eprintln!("MATSTUDIO GL Renderer: {renderer}, Version: {version}");
                }
                eprintln!(
                    "MATSTUDIO startup: pixels_per_point={}, font_image_size={:?}",
                    cc.egui_ctx.pixels_per_point(),
                    cc.egui_ctx.fonts(|f| f.font_image_size()),
                );
            }
            Ok(Box::new(MatStudioApp::default()))
        }),
    )
}
