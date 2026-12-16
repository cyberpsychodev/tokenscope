fn banner(ui: &mut Ui, page: &mut usize) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 166.), Sense::hover());
    let p = ui.painter_at(r);
    let sun = pos2(r.left() + r.width() * SUN, r.top() + 65.);
    let mut sky = Mesh::default();
    for j in 0..=12 {
        for i in 0..=80 {
            let pos = r.min + vec2(i as f32 * r.width() / 80., j as f32 * r.height() / 12.);
            let glow = (-((pos.x - sun.x) / 260.).powi(2) - ((pos.y - sun.y) / 140.).powi(2)).exp();
            let rgb = |v: u8, b: f32| (b + glow * v as f32 * 0.72) as u8;
            sky.colored_vertex(
                pos,
                Color32::from_rgb(rgb(ACC.r(), 27.), rgb(ACC.g(), 21.), rgb(ACC.b(), 42.)),
            );
            let k = j * 81 + i;
            if i > 0 && j > 0 {
                sky.add_triangle(k - 82, k - 81, k);
                sky.add_triangle(k - 82, k, k - 1);
            }
        }
    }
    p.add(Shape::mesh(sky));
    for i in 0..92 {
        let x = ((i * 317) % 997) as f32 / 997.;
        if x > 0.38 {
            p.circle_filled(
                r.min + vec2(x * r.width(), ((i * i * 13) % 113) as f32),
                if i % 5 == 0 { 1.4 } else { 0.7 },
                Color32::from_white_alpha(155),
            );
        }
    }
    for i in (1..=14).rev() {
        p.circle_filled(sun, 32. + i as f32 * 3., Color32::from_white_alpha(4));
    }
    p.circle_filled(sun, 32., Color32::from_rgb(255, 235, 214));
    p.circle_stroke(sun, 47., Stroke::new(1_f32, Color32::from_white_alpha(100)));
    for layer in 0..4 {
        let l = layer as f32;
        let mut m = Mesh::default();
        for i in 0..=400 {
            let t = i as f32 / 400.;
            let x = r.left() + r.width() * t;
            let f = t * 18. + l * 3. + SUN * 21.;
            let y = r.top()
                + 92.
                + l * 20.
                + (f.sin() * 17.
                    + (f * 2.4).cos() * 8.
                    + (f * 8.).sin() * 3.
                    + (f * 31.).sin() * 1.5)
                    * ((t - 0.32) * 6.).clamp(0., 1.);
            let lit = (1. - (t - SUN).abs() * 2.).max(0.) * (3. - l) / 6.;
            let c = Color32::from_rgb(
                19 + (lit * ACC.r() as f32) as u8,
                16 + (lit * ACC.g() as f32) as u8,
                28 + (lit * ACC.b() as f32) as u8,
            );
            m.colored_vertex(pos2(x, y.min(r.bottom())), c);
            m.colored_vertex(pos2(x, r.bottom()), BG);
            if i > 0 {
                let k = i * 2;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
        p.add(Shape::mesh(m));
    }
    let origin = r.min + vec2(87., 0.);
    text(&p, origin + vec2(0., 28.), TAG, 13., ACC);
    text(&p, origin + vec2(0., 67.), NAME, 38., WHITE);
    text(&p, origin + vec2(0., 102.), INTRO, 15., WHITE);
    p.rect_filled(
        Rect::from_min_size(r.min + vec2(15., 12.), vec2(50., 142.)),
        24,
        Color32::from_black_alpha(85),
    );
    for (i, label) in TABS.iter().enumerate() {
        let c = r.min + vec2(40., 37. + 46. * i as f32);
        let resp = ui
            .interact(
                Rect::from_center_size(c, Vec2::splat(39.)),
                Id::new(("rail", i)),
                Sense::click(),
            )
            .on_hover_text(*label);
        if resp.clicked() {
            *page = i
        }
        let active = *page == i;
        if active || resp.hovered() {
            p.circle_filled(c, 18., if active { ACC } else { PANEL });
        }
        let color = if active { BG } else { WHITE };
        for j in 0..3 {
            let a = c + vec2(-7., j as f32 * 5. - 5.);
            match i {
                0 => {
                    p.line_segment(
                        [a, a + vec2(14. - j as f32 * 2., 0.)],
                        Stroke::new(2_f32, color),
                    );
                }
                1 => {
                    p.rect_filled(
                        Rect::from_min_size(
                            c + vec2(j as f32 * 6. - 7., -2. - j as f32 * 3.),
                            vec2(3., 9. + j as f32 * 3.),
                        ),
                        1,
                        color,
                    );
                }
                _ => {
                    p.line_segment([a, a + vec2(14., 0.)], Stroke::new(1_f32, color));
                    p.circle_filled(a + vec2(if j == 1 { 10. } else { 4. }, 0.), 2.5, color);
                }
            }
        }
        let width = 139.;
        let rect = Rect::from_min_size(
            origin + vec2(i as f32 * (width + 8.), 123.),
            vec2(width, 31.),
        );
        if ui
            .put(
                rect,
                Button::new(
                    RichText::new(*label)
                        .color(if active { BG } else { WHITE })
                        .strong(),
                )
                .fill(if active {
                    ACC
                } else {
                    Color32::from_rgb(49, 44, 62)
                })
                .corner_radius(16),
            )
            .clicked()
        {
            *page = i
        }
    }
}
const SUN: f32 = 0.81;
const TAG: &str = "INFERENCE    /    FINANCE STUDIO";
const INTRO: &str = "Find the cost of your next million tokens.";
const TABS: [&str; 3] = ["Planner", "Forecast", "Rate studio"];
#[derive(Default)]
struct Tools {
    page: usize,
    growth: f64,
    baseline: Option<Usage>,
    tax: f64,
}
impl App {
    fn tools(&mut self, ui: &mut Ui) {
        let u = &mut self.plan;
        if self.tools.page == 1 {
            heading(ui, "Cost forecast");
            ui.add(
                Slider::new(&mut self.tools.growth, -90.0..=300.)
                    .suffix("%")
                    .text("Traffic change"),
            );
            ui.add(
                Slider::new(&mut self.tools.tax, 0.0..=50.)
                    .suffix("%")
                    .text("Tax / overhead"),
            );
            let factor = (1. + self.tools.growth / 100.) * (1. + self.tools.tax / 100.);
            let mut report=String::from("Rate\tDaily\tMonthly\t360 days\tPer 1k calls\tCache savings\tMax calls/day\tBudget\n");
            let mut cold = u.clone();
            cold.hit = 0.;
            let mut unit = u.clone();
            unit.daily = 1000.;
            for r in &u.rates {
                let monthly = u.total(r) * factor;
                let per_k = unit.total(r) / 30. * (1. + self.tools.tax / 100.);
                let capacity = if per_k > 0. {
                    format!("{:.0}", (u.budget * 1000. / 30. / per_k).floor())
                } else {
                    "Unlimited".into()
                };
                report += &format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    r.name,
                    usd(monthly / 30.),
                    usd(monthly),
                    usd(monthly * 12.),
                    usd(per_k),
                    usd((cold.total(r) - u.total(r)) * factor),
                    capacity,
                    if monthly > u.budget { "Over" } else { "Within" }
                );
            }
            ui.horizontal(|ui| {
                if button(ui, "Export TSV", true) {
                    save("forecast.tsv", &report, &mut self.status)
                }
                if button(ui, "Copy table", false) {
                    ui.ctx().copy_text(report.clone())
                }
            });
            ScrollArea::both().max_height(400.).show(ui, |ui| {
                Grid::new("projection")
                    .striped(true)
                    .spacing([20., 18.])
                    .show(ui, |ui| {
                        for (i, line) in report.lines().enumerate() {
                            for cell in line.split('\t') {
                                ui.colored_label(if i == 0 { ACC } else { WHITE }, cell);
                            }
                            ui.end_row();
                        }
                    });
            });
        } else {
            heading(ui, "Scenario comparison");
            ui.horizontal(|ui| {
                if button(ui, "Snapshot", true) {
                    self.tools.baseline = Some(u.clone())
                }
                if let Some(old) = &self.tools.baseline {
                    if button(ui, "Restore", false) {
                        u.clone_from(old)
                    }
                    ui.label(format!(
                        "Lowest monthly cost change    {}",
                        usd(u.total(u.best()) - old.total(old.best()))
                    ));
                }
            });
            ui.horizontal(|ui| {
                if button(ui, "Add rate", true) && u.rates.len() < 12 {
                    u.rates.push(Rate {
                        name: format!("Rate {}", u.rates.len() + 1),
                        input: 1.,
                        cached: 0.5,
                        output: 2.,
                    })
                }
                if button(ui, "Sort by cost", false) {
                    let p = u.clone();
                    u.rates.sort_by(|a, b| p.total(a).total_cmp(&p.total(b)))
                }
                if button(ui, "Keep affordable", false) {
                    let p = u.clone();
                    if p.total(p.best()) <= p.budget {
                        u.rates.retain(|r| p.total(r) <= p.budget)
                    } else {
                        self.status = "No rate fits this budget".into()
                    }
                }
            });
            sub(ui, "EDIT PRICES IN PLANNER    /    UP TO 12 CARDS");
            ScrollArea::vertical().max_height(370.).show(ui, |ui| {
                for i in 0..u.rates.len() {
                    let mut delete = false;
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            if button(ui, "Duplicate", false) && u.rates.len() < 12 {
                                let mut r = u.rates[i].clone();
                                r.name += " copy";
                                u.rates.push(r)
                            }
                            delete = button(ui, "Remove", false) && u.rates.len() > 1;
                            ui.label(format!(
                                "{}    /    {}",
                                u.rates[i].name,
                                usd(u.total(&u.rates[i]))
                            ));
                        });
                    });
                    if delete {
                        u.rates.remove(i);
                        break;
                    }
                }
            });
        }
    }
}
