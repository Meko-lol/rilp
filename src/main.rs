use eframe::egui;

#[derive(Default)]
struct RilpApp {
    clicks: u32,
}
impl eframe::App for RilpApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("ripl");
            if ui.button("Click me!").clicked() {
                self.clicks += 1;
            }

            ui.label(format!("Clicked {} times", self.clicks));
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "ripl",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(RilpApp::default()))),
    )
}
