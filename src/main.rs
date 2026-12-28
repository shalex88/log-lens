#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;

const APP_NAME: &str = "LogLens";

fn main() -> eframe::Result {
    eframe::run_native(
        APP_NAME,
        eframe::NativeOptions {
            #[cfg(target_os = "linux")]
            event_loop_builder: Some(Box::new(|builder| {
                use winit::platform::x11::EventLoopBuilderExtX11;

                // Winit 0.30 only forwards file drops on X11. Prefer XWayland
                // when available and let winit select the backend otherwise.
                if std::env::var_os("DISPLAY").is_some()
                    && (std::env::var_os("WAYLAND_DISPLAY").is_some()
                        || std::env::var_os("WAYLAND_SOCKET").is_some())
                    && x11rb::connect(None).is_ok()
                {
                    builder.with_x11();
                }
            })),
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1160., 740.])
                .with_min_inner_size([860., 460.]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut viewer = app::Viewer::new(&cc.egui_ctx);
            for theme in [eframe::egui::Theme::Dark, eframe::egui::Theme::Light] {
                cc.egui_ctx.style_mut_of(theme, |style| {
                    style.spacing.item_spacing = eframe::egui::vec2(8., 6.);
                    style.spacing.button_padding = eframe::egui::vec2(9., 5.);
                });
            }
            if let Some(path) = std::env::args_os().nth(1) {
                viewer.open(path.into());
            }
            Ok(Box::new(viewer))
        }),
    )
}
