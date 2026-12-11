#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
/*
    Genetic Algorithm for solving the Carpenter's problem.
    A carpenter can make tables and bookshelfs. A table pays $180 and a bookshelf pays $200. The carpenter has 80 hours of 
    labor and 200 units of wood available. A table requires 5 hours of labor and 10 units of wood, while a bookshelf requires 
    4 hours of labor and 20 units of wood. The goal is to maximize the profit by determining how many tables (x) and 
    bookshelfs (y) to produce.

    Maximize f(x, y) = 180x + 200y with constraints:
    5x + 4y < 80
    10x + 20y < 200

    Original code from Mistral, https://chat.mistral.ai/chat/4cb5b425-43f1-4e56-a366-943a69c2455c
    Idea from https://www.youtube.com/watch?v=K7TL5NMlKIk&list=PLtrqu4mH-3g3bgfgr8glPYh2ucbtFAURF&index=1&t=348s
*/

const ACCENT_COLOR: egui::Color32 = egui::Color32::from_rgb(170, 150, 60);

use eframe::{ 
    App, 
    Frame, 
    egui
};

use egui_plot:: {
    HoverPosition,
    Legend,
    Line,
    Points,
    Plot,
    PlotPoints
};

mod widgets;
use widgets::themer::Themer;
use widgets::factor::Factor;

mod engine;
use engine::Engine;
use engine::Money;

#[derive(serde::Deserialize, serde::Serialize)]
struct Application 
{
    themer: Themer,
    max_hours: u32,
    max_wood: u32,
    table_price: u32,
    table_wood: u32,
    table_hours: u32,
    shelf_price: u32,
    shelf_hours: u32,
    shelf_wood: u32,

    // #[serde(skip, default = "Engine::new")] engine: Engine,
    #[serde(skip)] engine: Engine,
    #[serde(skip)] table_count: u32,
    #[serde(skip)] shelf_count: u32,
    #[serde(skip)] fitness: u32,
}

impl Default for Application 
{
    fn default() -> Self {
        Self {
            themer: Themer::new(ACCENT_COLOR),
            max_hours: 80,
            max_wood: 200,
            table_price: 180,
            table_hours: 5,
            shelf_price: 200,
            shelf_hours: 4,
            table_wood: 10,
            shelf_wood: 20,

            engine: Engine::default(),
            table_count: 0,
            shelf_count: 0,
            fitness: 0
        }
    }
}

impl Application
{
    fn new (context: &eframe::CreationContext<'_>) -> Self {
        let mut view: Application = if let Some(ps) = context.storage { 
            eframe::get_value(ps, eframe::APP_KEY).unwrap_or_default() 
        } else { 
            Application::default() 
        };
        view.reset();
        view.themer.set_fonts(&context.egui_ctx, include_bytes!("../assets/Inter-Regular.ttf"));
        view.themer.set_style(&context.egui_ctx);
        view
    }

    fn reset (&mut self) {
        self.engine = Engine::default()
            .with_1st_equation(self.table_hours, self.shelf_hours, self.max_hours)
            .with_2nd_equation(self.table_wood,  self.shelf_wood,  self.max_wood)
            .with_goal_factors(self.table_price, self.shelf_price);
    }

    fn ui_description (&self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(
                "Solving Carpenter's problem with a Genetic Algorithm."
            ).heading());
            ui.label(egui::RichText::new(
                "A carpenter can make tables and bookshelfs. A table pays $180 and a bookshelf pays $200. The carpenter has 80 hours of \
                labor and 200 units of wood available. A table requires 5 hours of labor and 10 units of wood while a bookshelf requires \
                4 hours of labor and 20 units of wood. The goal is to maximize the profit by determining how many tables (x) and \
                bookshelfs (y) to produce. This boils down to optimizing:"
            ).size(12.0));
            ui.add_space(8.0);
            ui.label(egui::RichText::new(
                format!("f(x, y) = {}x + {}y with constraints {}x + {}y < {} and {}x + {}y < {}.", 
                    self.table_price, 
                    self.shelf_price, 
                    self.table_hours, 
                    self.shelf_hours, 
                    self.max_hours, 
                    self.table_wood, 
                    self.shelf_wood, 
                    self.max_wood
                )
            ).size(16.0));
            ui.add_space(8.0);
            if self.fitness == 0 {
                ui.label(egui::RichText::new("Run simulation below to find a solution.")
                    .color(egui::Color32::LIGHT_RED));
            } else {
                ui.label(egui::RichText::new(format!("Best solution found is {} tables and {} bookshelves, total earnings of {}", 
                    self.table_count, 
                    self.shelf_count, 
                    self.fitness.as_dollars()
                )).color(egui::Color32::LIGHT_GREEN));
            }
        });
    }

    #[allow(clippy::cast_lossless, clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn ui_solutions (&self, ui: &mut egui::Ui) {
        Plot::new("Solutions")
            .legend(Legend::default())
            .show_crosshair(false)
            .label_formatter(|position| {
                match position {
                    HoverPosition::NearDataPoint { plot_name: name, position, .. } => {
                        if *name == "Solutions" {
                            Some(format!("{:.0} tables\n{:.0} bookshelves\n{} profit", 
                                position.x, 
                                position.y, 
                                (self.table_price*(position.x as u32)+self.shelf_price*(position.y as u32)).as_dollars())
                            )
                        } else {
                            None
                        }
                    }
                    HoverPosition::Elsewhere { position: _ } => {
                        None
                    }
                }
            })
            .show(ui, |ui| {
                ui.line(
                    Line::new(
                        format!("{}x + {}y < {}", self.table_hours, self.shelf_hours, self.max_hours), 
                        PlotPoints::new(self.engine.boundary_1st())
                    )
                    .fill(0.0)
                    .fill_alpha(0.15)
                    .color(egui::Color32::GRAY)
                );
                ui.line(
                    Line::new(
                        format!("{}x + {}y < {}", self.table_wood, self.shelf_wood, self.max_wood), 
                        PlotPoints::new(self.engine.boundary_2nd())
                    )
                    .fill(0.0)
                    .fill_alpha(0.15)
                    .color(egui::Color32::LIGHT_GRAY)
                );
                ui.points(
                    Points::new(
                        "Solutions", 
                        self.engine.get_solutions()
                            .iter()
                            .map(|s| {
                                [s.x as f64, s.y as f64]
                            }).collect::<PlotPoints>()
                    )
                    .radius(5.0)
                    .color(egui::Color32::GREEN)
                );
            });
    }
    
}

impl App for Application 
{
    fn save (&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui (&mut self, ui: &mut egui::Ui, _frame: &mut Frame) {
        if false {
            self.engine = Engine::default()
                .with_1st_equation(self.table_hours, self.shelf_hours, self.max_hours)
                .with_2nd_equation(self.table_wood,  self.shelf_wood,  self.max_wood)
                .with_goal_factors(self.table_price, self.shelf_price);
        }
        egui::Panel::top("Description").frame(self.themer.theming_frame()).resizable(false).show(ui, |ui| {
            self.ui_description(ui);
        });
        egui::Panel::bottom("Settings").frame(self.themer.theming_frame()).resizable(false).show(ui, |ui| {
            self.themer.show(ui);
        });
        egui::CentralPanel::default().frame(self.themer.central_frame()).show(ui, |ui| {
            let height = ui.available_height();
            let style  = ui.style_mut();
            style.spacing.item_spacing = egui::Vec2::new(8.0, 8.0);
            style.spacing.text_edit_width = 50.0;
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(height);
                    ui.vertical(|ui| {
                        ui.set_width(200.0);
                        if ui.add(Factor::new(&mut self.table_hours, 1..=10, "Hours to make a table")).changed() { 
                            self.reset();
                        }
                        if ui.add(Factor::new(&mut self.shelf_hours, 1..=10, "Hours to make a bookshelf")).changed() { 
                            self.reset();
                        }
                        if ui.add(Factor::new(&mut self.max_hours, 1..=250, "Maximum hours of labour")).changed() { 
                            self.reset();
                        }
                        ui.separator();
                        if ui.add(Factor::new(&mut self.table_wood, 1..=50, "Wood needed for a table")).changed() { 
                            self.reset();
                        }
                        if ui.add(Factor::new(&mut self.shelf_wood, 1..=50, "Wood needed for a bookshelf")).changed() { 
                            self.reset();
                        }
                        if ui.add(Factor::new(&mut self.max_wood, 1..=400, "Units of wood available")).changed() { 
                            self.reset();
                        }
                        ui.separator();
                        if ui.add(Factor::new(&mut self.table_price, 1..=500, "Price of a table")).changed() {
                            self.reset();
                        }
                        if ui.add(Factor::new(&mut self.shelf_price, 1..=500, "Price of a bookshelf")).changed() {
                            self.reset();
                        }
                        if ui.link("Reset values").clicked() {
                            *self = Self::default();
                        }
                        ui.add_space(24.0);
                        if ui.button("Run simulation").clicked() {
                            // Create a new engine on each run so that we can save results continously (if we want to).
                            self.engine = Engine::default()
                                .with_1st_equation(self.table_hours, self.shelf_hours, self.max_hours)
                                .with_2nd_equation(self.table_wood,  self.shelf_wood,  self.max_wood)
                                .with_goal_factors(self.table_price, self.shelf_price);
                            (self.table_count, self.shelf_count, self.fitness) = self.engine.run();
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        self.ui_solutions(ui);
                    });
                });
            });
        });
    }
    
}

fn main() -> eframe::Result {
    eframe::run_native(
        "carpenters-problem", 
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_title("Carpenter's Problem")
                .with_inner_size([1200.0, 920.0]),
            ..Default::default()
        },
        Box::new(|context| {
            Ok(Box::new(Application::new(context)))
        })
    )
}
