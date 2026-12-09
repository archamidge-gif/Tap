```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

#[derive(Default)]
pub struct TapCounterApp {
    count: u32,
}

impl eframe::App for TapCounterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(64.0);
                ui.heading("Tap Counter");
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new(format!("Taps: {}", self.count))
                        .size(36.0)
                        .strong(),
                );
                ui.add_space(28.0);

                let tap_button = egui::Button::new(
                    egui::RichText::new("Tap Me").size(24.0),
                )
                .min_size(egui::vec2(200.0, 64.0));

                if ui.add(tap_button).clicked() {
                    self.count += 1;
                }

                ui.add_space(16.0);
                if ui.button("Reset").clicked() {
                    self.count = 0;
                }
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: eframe::egui_winit::winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Tap Counter",
        options,
        Box::new(|_cc| Ok(Box::new(TapCounterApp::default()))),
    );
}

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Tap Counter",
        options,
        Box::new(|_cc| Ok(Box::new(TapCounterApp::default()))),
    )
}

#[cfg(target_os = "android")]
fn main() {}
```