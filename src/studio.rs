fn banner(ui: &mut Ui, page: &mut usize) {
    ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(vec2(29., 31.), Sense::hover());
        let p = ui.painter();
        for j in 0..3 {
            let start = logo.min + vec2(3. + 8. * j as f32, 21.);
            p.line_segment([start, start + vec2(6., -13.)], Stroke::new(4_f32, ACC));
        }
        ui.label(RichText::new(NAME).size(20.).strong());
        ui.add_space(24.);
        for (i, label) in TABS.iter().chain(["Compare"].iter()).enumerate() {
            let selected = i == *page;
            if ui
                .add(
                    Button::new(
                        RichText::new(*label)
                            .color(if selected { ACC } else { SOFT })
                            .strong(),
                    )
                    .fill(if selected {
                        ACC.gamma_multiply(0.14)
                    } else {
                        BG
                    })
                    .corner_radius(10)
                    .min_size(vec2(101., 32.)),
                )
                .clicked()
            {
                *page = i
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            sub(ui, "v0.2.2");
            ui.colored_label(ACC, "LOCAL");
        });
    });
    ui.add_space(4.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 103.), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 15, PANEL);
    for k in 0..42 {
        let f = k as f32 / 42.;
        let points = (0..=100)
            .map(|j| {
                let x = j as f32 / 100.;
                pos2(
                    r.right() - (1. - x) * r.width() * 0.52,
                    r.center().y
                        + (x * 7. + PHASE * 6. + f * 2.).sin() * 27.
                        + (f - 0.5) * 45.
                        + (x * 16. + f).sin() * 6.,
                )
            })
            .collect::<Vec<_>>();
        p.add(Shape::line(
            points,
            Stroke::new(1_f32, ACC.gamma_multiply(0.08 + 0.55 * f * f)),
        ));
    }
    for i in 0..100 {
        let x = r.right() - r.width() * 0.52 + i as f32;
        p.rect_filled(
            Rect::from_min_size(pos2(x, r.top()), vec2(1.2, r.height())),
            0,
            PANEL.gamma_multiply(1. - i as f32 / 100.),
        );
    }
    text(&p, r.min + vec2(24., 25.), TAG, 12., ACC);
    text(
        &p,
        r.min + vec2(24., 63.),
        if *page == 3 {
            "Compare side by side"
        } else {
            INTRO
        },
        25.,
        WHITE,
    );
}
const PHASE: f32 = 0.81;
const TAG: &str = "INFERENCE    /    FINANCE STUDIO";
const INTRO: &str = "Find the cost of your next million tokens.";
const TABS: [&str; 3] = ["Planner", "Forecast", "Rate studio"];
#[derive(Default)]
struct Tools {
    view: compare::View,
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
fn board(ui: &mut Ui, data: &compare::Dataset, view: &mut compare::View, status: &mut String) {
    use compare::{display, report_rows, GROUPS};
    let names = compare::names(data);
    if names.is_empty() {
        ui.label("No entries");
        return;
    }
    view.left = view.left.min(names.len() - 1);
    view.right = view.right.min(names.len() - 1);
    let accent_b = Color32::from_rgb(157, 166, 255);
    let caption = |i: usize| format!("{}   {}", i + 1, names[i]);
    ui.horizontal(|ui| {
        for i in 0..2 {
            if i == 1 && button(ui, "Swap", false) {
                view.swap()
            }
            let index = if i == 0 {
                &mut view.left
            } else {
                &mut view.right
            };
            ui.colored_label(
                if i == 0 { ACC } else { accent_b },
                if i == 0 { "A" } else { "B" },
            );
            ComboBox::from_id_salt(("compare", i))
                .width(240.)
                .selected_text(caption(*index))
                .show_index(ui, index, names.len(), caption);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, "Clear filters", false) {
                view.reset()
            }
        });
    });
    let Ok(rows) = compare::compare(data, view.left, view.right) else {
        return;
    };
    ui.columns(3, |cols| {
        for (j, g) in GROUPS.iter().enumerate() {
            let active = view.group == *g;
            let ui = &mut cols[j];
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 74.), Sense::click());
            if resp.clicked() {
                view.group = if active { String::new() } else { g.to_string() }
            }
            let p = ui.painter_at(rect);
            p.rect_filled(
                rect,
                12,
                if resp.hovered() || active {
                    Color32::from_rgb(43, 43, 57)
                } else {
                    PANEL
                },
            );
            if active {
                p.rect_stroke(rect, 12, Stroke::new(1_f32, ACC), StrokeKind::Inside);
            }
            let section = &rows[j * 10..j * 10 + 10];
            let changed = section.iter().filter(|r| r.valid() && r.a != r.b).count();
            text(&p, rect.min + vec2(16., 24.), g, 17., WHITE);
            text(
                &p,
                rect.min + vec2(16., 50.),
                format!("{changed} of 10 differ"),
                13.,
                SOFT,
            );
            for (k, r) in section.iter().enumerate() {
                let y = if r.relative().is_finite() {
                    r.relative().clamp(-100., 100.) as f32 * 0.22
                } else {
                    0.
                };
                let pos = pos2(rect.right() - 92. + k as f32 * 8., rect.center().y);
                p.line_segment(
                    [pos, pos - vec2(0., if y == 0. { 2. } else { y })],
                    Stroke::new(
                        4_f32,
                        if y > 0. {
                            accent_b
                        } else if y < 0. {
                            ACC
                        } else {
                            SOFT
                        },
                    ),
                );
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.add(
            TextEdit::singleline(&mut view.query)
                .hint_text("Find metrics")
                .desired_width(130.),
        );
        ui.add(
            TextEdit::singleline(&mut view.omit)
                .hint_text("Exclude")
                .desired_width(100.),
        );
        ComboBox::from_id_salt("mode")
            .width(105.)
            .show_index(ui, &mut view.mode, 5, |i| {
                [
                    "All values",
                    "Changed",
                    "Increased",
                    "Decreased",
                    "Undefined",
                ][i]
            });
        ComboBox::from_id_salt("order")
            .width(110.)
            .show_index(ui, &mut view.order, 3, |i| {
                ["By group", "A to Z", "Largest %"][i]
            });
        ui.checkbox(&mut view.only, "Starred");
        ui.add(
            DragValue::new(&mut view.threshold)
                .range(0.0..=1e9)
                .prefix("Min ")
                .suffix("%"),
        );
        ui.add(DragValue::new(&mut view.limit).range(0..=30).prefix("Top "))
            .on_hover_text("0 shows all rows");
    });
    let rows = view.select(rows);
    ui.horizontal(|ui| {
        sub(ui, &format!("{} METRICS", rows.len()));
        let a = &names[view.left];
        let b = &names[view.right];
        if button(ui, "CSV", false) {
            save("comparison.csv", &report_rows(&rows, a, b, false), status)
        }
        if button(ui, "Markdown", false) {
            save("comparison.md", &report_rows(&rows, a, b, true), status)
        }
        if button(ui, "Copy table", true) {
            ui.ctx().copy_text(report_rows(&rows, a, b, true));
            *status = "Markdown table copied".into();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label("B minus A    /    relative to |A|");
        });
    });
    if rows.is_empty() {
        ui.label("No matches. Clear filters to show the full comparison.");
    }
    for r in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 9, PANEL);
        let pos = |x: f32| pos2(rect.left() + rect.width() * x, rect.center().y);
        let star = ui.interact(
            Rect::from_center_size(pos(0.024), Vec2::splat(30.)),
            Id::new(("star", r.title)),
            Sense::click(),
        );
        if star.clicked() {
            view.star(r.title)
        }
        p.text(
            pos(0.024),
            Align2::CENTER_CENTER,
            if view.stars.iter().any(|s| s == r.title) {
                "★"
            } else {
                "☆"
            },
            FontId::proportional(19.),
            if star.hovered() { WHITE } else { ACC },
        );
        text(&p, pos(0.05), r.title, 14., WHITE);
        let max = r.a.abs().max(r.b.abs()).max(f64::MIN_POSITIVE);
        for (i, v, c) in [(0, r.a, ACC), (1, r.b, accent_b)] {
            let sign = if i == 0 { -1. } else { 1. };
            let origin = pos(0.605) + vec2(3. * sign, 0.);
            if v.is_finite() {
                p.rect_filled(
                    Rect::from_two_pos(
                        origin - vec2(0., 3.),
                        origin + vec2(sign * rect.width() * 0.092 * (v.abs() / max) as f32, 3.),
                    ),
                    3,
                    c,
                );
            }
            p.text(
                pos(0.605 + sign * 0.105),
                if i == 0 {
                    Align2::RIGHT_CENTER
                } else {
                    Align2::LEFT_CENTER
                },
                display(v),
                FontId::monospace(13.),
                c,
            );
        }
        p.text(
            pos(0.98),
            Align2::RIGHT_CENTER,
            format!("{}   /   {}%", display(r.delta()), display(r.relative())),
            FontId::monospace(13.),
            WHITE,
        );
    }
}
#[cfg(test)]
mod interaction {
    use super::*;
    #[test]
    fn click_category_and_reset() {
        let ctx = Context::default();
        let mut view = compare::View {
            right: 1,
            ..Default::default()
        };
        let data = Usage::default();

        let frame = |events: Vec<Event>, v: &mut compare::View| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 975.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    board(ui, &data, v, &mut String::new());
                });
            });
        };
        frame(vec![], &mut view);
        let pos = pos2(85., 71.);
        for expected in [compare::GROUPS[0], ""] {
            for pressed in [true, false] {
                frame(
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                    &mut view,
                )
            }
            assert_eq!(view.group, expected);
        }
    }
}
