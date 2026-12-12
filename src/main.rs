use eframe::egui;

#[derive(Default)]
struct RilpApp {
    //App variables
    clicks: u32,
}
impl eframe::App for RilpApp {
    //WinowUI
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("rilp");
            if ui.button("Click me!").clicked() {
                self.clicks += 1;
            }

            ui.label(format!("Clicked {} times", self.clicks));
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "rilp",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(RilpApp::default()))),
    )
}
