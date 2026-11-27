mod generate;

use std::sync::mpsc;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "ULTRAKILL RNG Map Generator",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<UltrakillRngUI>::default())
        }),
    )
}

#[derive(Default, Debug)]
pub struct UltrakillRngUI {
    weights: [u32; 6],
    min_height: i32,
    max_height: i32,
    file_path: Option<String>,
    receiver: Option<mpsc::Receiver<Option<std::path::PathBuf>>>,
}

impl eframe::App for UltrakillRngUI {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        eframe::egui::CentralPanel::default().show(ui, |ui| {
            if let Some(recv) = &self.receiver
                && let Ok(result) = recv.try_recv()
            {
                self.receiver = None;

                if let Some(path) = result {
                    self.file_path = Some(path.display().to_string());
                }
            }

            ui.heading("ULTRAKILL RNG Map Generator");

            ui.horizontal(|ui| {
                ui.label("Minimum height");
                ui.add(eframe::egui::DragValue::new(&mut self.min_height));
            });

            ui.horizontal(|ui| {
                ui.label("Maximum height");
                ui.add(eframe::egui::DragValue::new(&mut self.max_height));
            });

            ui.label(eframe::egui::RichText::new("Prefab Weights").size(16.0));

            ui.horizontal(|ui| {
                ui.label("None");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[0]));
            });

            ui.horizontal(|ui| {
                ui.label("Melee Enemy");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[1]));
            });

            ui.horizontal(|ui| {
                ui.label("Ranged Enemy");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[2]));
            });

            ui.horizontal(|ui| {
                ui.label("Hideous Mass");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[5]));
            });

            ui.horizontal(|ui| {
                ui.label("Jump Pad");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[3]));
            });

            ui.horizontal(|ui| {
                ui.label("Stairs");
                ui.add(eframe::egui::DragValue::new(&mut self.weights[4]));
            });

            ui.horizontal(|ui| {
                let select_file_button = ui.add_enabled(
                    !self.receiver.is_some(),
                    eframe::egui::Button::new("Select File..."),
                );

                let generate_button = ui.add_enabled(
                    self.file_path.is_some() && !self.receiver.is_some(),
                    eframe::egui::Button::new("Generate!"),
                );

                if select_file_button.clicked() {
                    let (sender, receiver) = mpsc::channel();
                    self.receiver = Some(receiver);

                    let stupid = ui.ctx().clone();

                    std::thread::spawn(move || {
                        let path = rfd::FileDialog::new()
                            .set_file_name("rng.cgp")
                            .add_filter("ULTRAKILL Cybergrind Pattern", &["cgp"])
                            .save_file();
                        let _ = sender.send(path);
                        stupid.request_repaint();
                    });
                }

                if generate_button.clicked() {
                    let content =
                        generate::generate(self.weights, self.min_height, self.max_height)
                            .expect("Oops. Couldn't do the thing.");

                    if let Some(path) = self.file_path.clone() {
                        std::fs::write(path, content).expect("Oopsie. Couldn't write the file.");
                    }
                }
            });

            if let Some(path) = &self.file_path {
                ui.label(path);
            }
        });
    }
}
