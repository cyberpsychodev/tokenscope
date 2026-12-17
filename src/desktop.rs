#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use tokenscope::*;
const NAME: &str = "TokenScope";
const ACC: Color32 = Color32::from_rgb(101, 239, 187);
const BARS: [f32; 4] = [11., 23., 16., 31.];
const COLORS: [Color32; 3] = [
    ACC,
    Color32::from_rgb(89, 158, 249),
    Color32::from_rgb(185, 146, 255),
];
#[derive(Default)]
struct App {
    tools: Tools,
    plan: Usage,
    status: String,
}
fn usd(x: f64) -> String {
    if x > 9999999. {
        format!("$ {:.2}M", x / 1e6)
    } else {
        format!("$ {x:.2}")
    }
}
fn param(ui: &mut Ui, label: &str, v: &mut f64) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let speed = (*v / 80.).max(1.);
            ui.add(DragValue::new(v).range(0.0..=1e9).speed(speed));
        });
    });
}
impl App {
    fn load(&mut self, p: &Path) {
        match read(p).and_then(|s| Usage::parse(&s)) {
            Ok(plan) => {
                self.plan = plan;
                self.tools.view.reset();
                self.tools.view.left = 0;
                self.tools.view.right = 1;
                self.status = "Rate cards loaded".into()
            }
            Err(e) => self.status = e,
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            brand(ui, " /  LLM COST PLANNER");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Save plan", true) {
                    save("plan.json", &self.plan.report(), &mut self.status)
                }
                if button(ui, "Load", false) {
                    #[cfg(test)]
                    let picked = Some(std::path::PathBuf::from("examples/plan.json"));
                    #[cfg(not(test))]
                    let picked = rfd::FileDialog::new().pick_file();
                    if let Some(p) = picked {
                        self.load(&p)
                    }
                }
                if button(ui, "Reset", false) {
                    *self = Self::default();
                    self.tools.view.right = 1;
                }
            });
        });
        ui.add_space(16.);
        let u = &mut self.plan;
        let best = u.best();
        let min = u.total(best);
        metrics(
            ui,
            [
                ("LOWEST  /  30 DAYS", usd(min)),
                ("REQUESTS  /  MONTH", format!("{:.0}", u.daily * 30.)),
                ("BUDGET LEFT", usd(u.budget - min)),
            ],
        );
        ui.add_space(8.);
        ui.horizontal_top(|ui| {
            column(ui, |ui| {
                ui.set_width(263.);
                ui.set_min_height(342.);
                heading(ui, "Workload");
                ui.add_space(8.);
                param(ui, "Daily requests", &mut u.daily);
                param(ui, "Input tokens / call", &mut u.input);
                param(ui, "Output tokens / call", &mut u.output);
                param(ui, "Budget in USD", &mut u.budget);
                ui.separator();
                ui.label("Cached input share");
                ui.spacing_mut().slider_width = 180.;
                ui.add(Slider::new(&mut u.hit, 0.0..=100.).suffix("%"));
                ui.add_space(12.);
                sub(ui, "LOWEST COST");
                ui.colored_label(ACC, RichText::new(&u.best().name).size(21.));
                ui.label(format!("{} per day", usd(u.total(u.best()) / 30.)));
            });
            column(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(342.);
                ui.horizontal(|ui| {
                    heading(ui, "Monthly estimate");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        for (i, t) in ["Input", "Cached", "Output"].iter().enumerate() {
                            ui.colored_label(COLORS[i], *t);
                        }
                    });
                });
                ui.add_space(12.);
                let max = u.rates.iter().map(|r| u.total(r)).fold(0.000001, f64::max);
                ScrollArea::vertical()
                    .id_salt("plot")
                    .max_height(286.)
                    .show(ui, |ui| {
                        for rate in &u.rates {
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width() - 8., 65.),
                                Sense::hover(),
                            );
                            let p = ui.painter();
                            text(p, rect.min + vec2(0., 12.), &rate.name, 16., WHITE);
                            p.text(
                                rect.right_top() + vec2(0., 12.),
                                Align2::RIGHT_CENTER,
                                usd(u.total(rate)),
                                FontId::monospace(15.),
                                if u.total(rate) > u.budget {
                                    Color32::LIGHT_RED
                                } else {
                                    ACC
                                },
                            );
                            let mut pos = rect.min + vec2(0., 32.);
                            p.rect_filled(Rect::from_min_size(pos, vec2(rect.width(), 15.)), 3, BG);
                            for (i, n) in u.costs(rate).iter().enumerate() {
                                let w = rect.width() * (*n / max) as f32;
                                if w > 0. {
                                    p.rect_filled(
                                        Rect::from_min_size(pos, vec2(w, 15.)),
                                        2,
                                        COLORS[i],
                                    );
                                }
                                pos.x += w;
                            }
                        }
                    });
            });
        });
        ui.add_space(6.);
        ui.horizontal(|ui| {
            heading(ui, "Rate cards");
            sub(ui, "USD / 1M TOKENS    ·    EXAMPLE RATES ARE EDITABLE")
        });
        ScrollArea::vertical()
            .id_salt("rates")
            .max_height(130.)
            .show(ui, |ui| {
                for (i, r) in u.rates.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(TextEdit::singleline(&mut r.name).desired_width(185.));
                            for (s, v) in [
                                ("Input", &mut r.input),
                                ("Cached", &mut r.cached),
                                ("Output", &mut r.output),
                            ] {
                                ui.label(s);
                                ui.add(
                                    DragValue::new(v)
                                        .range(0.0..=1e9)
                                        .speed(0.01)
                                        .min_decimals(3),
                                );
                            }
                        });
                    });
                }
            });
    }
}
use eframe::egui::*;
use std::path::Path;

const BG: Color32 = Color32::from_rgb(13, 14, 19);
const PANEL: Color32 = Color32::from_rgb(25, 26, 34);
const SOFT: Color32 = Color32::from_rgb(182, 174, 196);
const WHITE: Color32 = Color32::from_rgb(235, 241, 252);

fn button(ui: &mut Ui, name: &str, highlighted: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(name)
                .strong()
                .size(14.)
                .color(if highlighted { BG } else { WHITE }),
        )
        .fill(if highlighted {
            ACC
        } else {
            Color32::from_rgb(48, 44, 59)
        })
        .corner_radius(18)
        .min_size(vec2(94., 34.)),
    )
    .clicked()
}
fn text(p: &Painter, pt: Pos2, s: impl ToString, size: f32, color: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(size),
        color,
    );
}
fn heading(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(19.).color(WHITE).strong());
}
fn sub(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).monospace().color(SOFT));
}
fn brand(ui: &mut Ui, tag: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
    for (i, h) in BARS.iter().enumerate() {
        let x = r.left() + i as f32 * 8.;
        let rect = Rect::from_center_size(pos2(x + 4., r.center().y), vec2(5., *h));
        ui.painter().rect_filled(rect, 3, ACC);
    }

    sub(ui, tag.trim_start_matches(" / "));
}
fn panel() -> Frame {
    Frame::new()
        .inner_margin(18)
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, Color32::from_rgb(47, 48, 60)))
        .corner_radius(16)
}
fn metrics(ui: &mut Ui, data: [(&str, String); 3]) {
    ui.columns(3, |cols| {
        for (i, (title, value)) in data.into_iter().enumerate() {
            let ui = &mut cols[i];
            column(ui, |ui| {
                ui.set_min_width(ui.available_width());
                sub(ui, title);
                ui.add_space(3.);
                ui.label(RichText::new(value).size(29.).strong().color(if i == 0 {
                    ACC
                } else {
                    WHITE
                }));
            });
        }
    });
}
fn save(name: &str, contents: &str, status: &mut String) {
    #[cfg(test)]
    let dest = Some(std::env::temp_dir().join(format!("tokenscope-{}-{name}", std::process::id())));
    #[cfg(not(test))]
    let dest = rfd::FileDialog::new().set_file_name(name).save_file();
    if let Some(path) = dest {
        *status = match std::fs::write(&path, contents) {
            Ok(_) => format!("Saved {}", path.display()),
            Err(e) => e.to_string(),
        };
    }
}
fn read(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut s = String::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(8_388_609)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    if s.len() > 8_388_608 {
        return Err("File exceeds 8 MiB".into());
    }
    Ok(s)
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.screen(ctx)
    }
}
impl App {
    fn screen(&mut self, ctx: &Context) {
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.load(&p)
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(18))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(10., 8.);
                ui.spacing_mut().button_padding = vec2(10., 6.);
                ui.spacing_mut().interact_size.y = 26.;
                banner(ui, &mut self.tools.page);
                ui.add_space(6.);
                ScrollArea::vertical()
                    .id_salt(("workspace", self.tools.page))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if self.tools.page == 3 {
                            board(ui, &self.plan, &mut self.tools.view, &mut self.status)
                        } else if self.tools.page == 0 {
                            self.draw(ui)
                        } else {
                            self.tools(ui)
                        }
                    });
                ui.add_space(6.);
                ui.colored_label(ACC, &self.status);
            });
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1160., 973.])
            .with_min_inner_size([980., 787.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(|cc| {
            let mut v = Visuals::dark();
            v.override_text_color = Some(WHITE);
            v.selection.bg_fill = Color32::from_rgb(64, 61, 86);
            v.widgets.inactive.bg_fill = Color32::from_rgb(39, 40, 52);
            cc.egui_ctx.set_visuals(v);
            let mut a = App::default();
            a.tools.view.right = 1;
            if let Some(p) = std::env::args_os().nth(1) {
                match p.to_str() {
                    Some("--compare") => {
                        a.tools.page = 3;
                        a.tools.view.right = 1;
                    }
                    Some("--analysis") => a.tools.page = 1,
                    Some("--tools") => a.tools.page = 2,
                    _ => a.load(p.as_ref()),
                }
            }
            Ok(Box::new(a))
        }),
    )
}
fn column(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    panel().show(ui, |ui| {
        ui.vertical(body);
    });
}

include!("studio.rs");
#[cfg(test)]
mod journey;
