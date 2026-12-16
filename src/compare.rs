use super::*;
fn div(x: f64, y: f64) -> f64 {
    if y == 0. {
        f64::NAN
    } else {
        x / y
    }
}
pub const GROUPS: [&str; 3] = ["Mix", "Budget", "Scenarios"];
pub type Dataset = Usage;
pub fn names(data: &Dataset) -> Vec<String> {
    data.rates.iter().map(|r| r.name.clone()).collect()
}
fn metrics(data: &Dataset, i: usize) -> Vec<(&'static str, &'static str, f64)> {
    let r = &data.rates[i];
    let [fresh, cached, output] = data.costs(r);
    let prompt = fresh + cached;
    let total = prompt + output;
    let factor = data.daily * 30. / 1e6;
    let price = r.input + (r.cached - r.input) * data.hit / 100.;
    let cold = factor * data.input * r.input;
    let hot = factor * data.input * r.cached;
    let budget = data.budget;
    let unit = (data.input * price + data.output * r.output) / 1e6;
    let gap = budget - total;
    let best = data.total(data.best());
    let pct = |x, y| 100. * div(x, y);

    vec![
        ("Mix", "Effective prompt USD per M", (price)),
        (
            "Mix",
            "Blended USD per M",
            (div(unit * 1e6, data.input + data.output)),
        ),
        ("Mix", "Prompt share %", (pct(prompt, total))),
        ("Mix", "Cache share of prompt bill %", (pct(cached, prompt))),
        ("Mix", "Output to prompt cost ratio", (div(output, prompt))),
        (
            "Mix",
            "Cost per output M incl prompt",
            (div(unit * 1e6, data.output)),
        ),
        (
            "Mix",
            "Monthly cached tokens M",
            (factor * data.input * data.hit / 100.),
        ),
        (
            "Mix",
            "Monthly uncached tokens M",
            (factor * data.input * (1. - data.hit / 100.)),
        ),
        ("Mix", "Monthly output tokens M", (factor * data.output)),
        (
            "Mix",
            "Output spend parity tokens per call",
            (div(data.input * price, r.output)),
        ),
        (
            "Budget",
            "Days until budget runs out",
            (div(budget, total / 30.)),
        ),
        (
            "Budget",
            "Required discount %",
            (pct((-gap).max(0.), total)),
        ),
        ("Budget", "Traffic growth headroom %", (pct(gap, total))),
        (
            "Budget",
            "Max output tokens per call",
            (div(budget - prompt, factor * r.output).max(0.).floor()),
        ),
        (
            "Budget",
            "Max prompt tokens per call",
            (div(budget - output, factor * price).max(0.).floor()),
        ),
        (
            "Budget",
            "Max output USD per M",
            (div(budget - prompt, factor * data.output)),
        ),
        (
            "Budget",
            "Max blended prompt USD per M",
            (div(budget - output, factor * data.input)),
        ),
        (
            "Budget",
            "Budget per request USD",
            (div(budget, 30. * data.daily)),
        ),
        ("Budget", "Monthly premium vs cheapest USD", (total - best)),
        (
            "Budget",
            "Break-even cache hit %",
            (pct(cold + output - budget, cold - hot)),
        ),
        ("Scenarios", "Full cache monthly USD", (hot + output)),
        (
            "Scenarios",
            "Remaining cache opportunity USD",
            (prompt - hot),
        ),
        (
            "Scenarios",
            "Cache outage surcharge %",
            (pct(cold - prompt, total)),
        ),
        (
            "Scenarios",
            "Cost per extra output token USD monthly",
            (factor * r.output),
        ),
        (
            "Scenarios",
            "Cost per extra prompt token USD monthly",
            (factor * price),
        ),
        ("Scenarios", "Trim output by 20% USD saved", (output * 0.2)),
        (
            "Scenarios",
            "Half-price uncached batch USD total",
            (cold * 0.5 + output * 0.5),
        ),
        (
            "Scenarios",
            "Retry until success at 10% failure USD",
            (total / 0.9),
        ),
        (
            "Scenarios",
            "Two-turn replay USD incl first call",
            (total * 2. + factor * (data.input + data.output) * r.input),
        ),
        (
            "Scenarios",
            "10% fallback to cheapest USD",
            (total * 0.9 + best * 0.1),
        ),
    ]
}
pub fn compare(data: &Dataset, left: usize, right: usize) -> Result<Vec<Row>, String> {
    let len = data.rates.len();
    if left >= len || right >= len {
        return Err("Entry index out of bounds".into());
    }
    Ok(metrics(data, left)
        .into_iter()
        .zip(metrics(data, right))
        .map(|((group, title, a), (_, _, b))| Row { group, title, a, b })
        .collect())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub group: &'static str,
    pub title: &'static str,
    pub a: f64,
    pub b: f64,
}
impl Row {
    pub fn delta(&self) -> f64 {
        self.b - self.a
    }
    pub fn relative(&self) -> f64 {
        self.delta() * 100. / self.a.abs()
    }
    pub fn valid(&self) -> bool {
        self.a.is_finite() && self.b.is_finite()
    }
}
pub fn display(x: f64) -> String {
    if !x.is_finite() {
        return "N/A".into();
    }
    if x == 0. {
        return "0".into();
    }
    if x.abs() < 0.0001 || x.abs() >= 1e8 {
        return format!("{x:.4e}");
    }
    format!("{x:.5}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}
#[derive(Default, Clone)]
pub struct View {
    pub left: usize,
    pub right: usize,
    pub query: String,
    pub omit: String,
    pub group: String,
    pub mode: usize,
    pub order: usize,
    pub threshold: f64,
    pub limit: usize,
    pub stars: Vec<String>,
    pub only: bool,
}
impl View {
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.left, &mut self.right)
    }
    pub fn star(&mut self, title: &str) {
        if self.stars.iter().any(|s| s == title) {
            self.stars.retain(|s| s != title)
        } else {
            self.stars.push(title.into())
        }
    }
    pub fn reset(&mut self) {
        *self = Self {
            left: self.left,
            right: self.right,
            stars: std::mem::take(&mut self.stars),
            ..Default::default()
        }
    }
    pub fn select(&self, mut rows: Vec<Row>) -> Vec<Row> {
        let q = self.query.to_lowercase();
        let omit = self.omit.to_lowercase();
        rows.retain(|r| {
            let label = r.title.to_lowercase();
            (self.group.is_empty() || self.group == r.group)
                && q.split_whitespace().all(|s| label.contains(s))
                && !omit.split_whitespace().any(|s| label.contains(s))
                && (!self.only || self.stars.iter().any(|s| s == r.title))
                && (self.threshold <= 0.
                    || r.relative().abs() >= self.threshold && r.relative().is_finite())
                && match self.mode {
                    1 => r.valid() && r.delta() != 0.,
                    2 => r.valid() && r.delta() > 0.,
                    3 => r.valid() && r.delta() < 0.,
                    4 => !r.valid(),
                    _ => true,
                }
        });
        match self.order {
            1 => rows.sort_by_key(|r| r.title),
            2 => rows.sort_by(|a, b| {
                let magnitude = |r: &Row| {
                    if r.relative().is_finite() {
                        r.relative().abs()
                    } else {
                        -1.
                    }
                };
                magnitude(b).total_cmp(&magnitude(a))
            }),
            _ => (),
        }
        if self.limit > 0 {
            rows.truncate(self.limit)
        }
        rows
    }
}
pub fn report_rows(rows: &[Row], left: &str, right: &str, markdown: bool) -> String {
    let clean = |s: &str| {
        let flat = s.replace(['\r', '\n', '\t'], " ");
        if markdown {
            flat.replace('\\', "\\\\")
                .replace('|', "\\|")
                .replace('<', "&lt;")
        } else {
            let prefix = if flat.trim_start().starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{prefix}{}\"", flat.replace('"', "\"\""))
        }
    };
    let a = clean(left);
    let b = clean(right);
    let mut out = if markdown {
        format!(
            "| Group | Metric | {a} | {b} | B - A | Change % |\n|---|---|---:|---:|---:|---:|\n"
        )
    } else {
        format!("Group,Metric,{a},{b},B - A,Change %\n")
    };
    for r in rows {
        let values = [
            clean(r.group),
            clean(r.title),
            display(r.a),
            display(r.b),
            display(r.delta()),
            display(r.relative()),
        ];
        if markdown {
            out.push_str(&format!("| {} |\n", values.join(" | ")))
        } else {
            out.push_str(&values.join(","));
            out.push('\n')
        }
    }
    out
}

pub fn from_file(
    input: &str,
    left: usize,
    right: usize,
    gate: Option<(usize, f64)>,
) -> Result<String, String> {
    let data = Usage::parse(input)?;
    let rows = compare(&data, left, right)?;
    if let Some((id, max)) = gate {
        let row = rows.get(id.wrapping_sub(1)).ok_or("Metric must be 1..30")?;
        if !row.b.is_finite() || !max.is_finite() || row.b > max {
            return Err(format!(
                "{} = {} exceeds ceiling or is undefined",
                row.title,
                display(row.b)
            ));
        }
    }
    let items = names(&data);
    Ok(report_rows(&rows, &items[left], &items[right], false))
}
pub fn cli() -> Result<bool, String> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--compare")) {
        return Ok(false);
    }
    let usage = "--compare FILE A B [METRIC MAX] (1-based)";
    let file = args.next().ok_or(usage)?;
    let args: Vec<_> = args.map(|s| s.to_string_lossy().into_owned()).collect();
    let idx = |s: &str| {
        s.parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .ok_or(usage)
    };
    let gate = match args.len() {
        2 => None,
        4 => Some((
            args[2].parse().map_err(|_| usage)?,
            args[3].parse().map_err(|_| usage)?,
        )),
        _ => return Err(usage.into()),
    };
    let input = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    print!(
        "{}",
        from_file(&input, idx(&args[0])?, idx(&args[1])?, gate)?
    );
    Ok(true)
}
#[cfg(test)]
mod checks {
    use super::*;
    const INPUT: &str = r#"{"daily":1000,"input":1000,"output":500,"cache_percent":50,"budget":270,"rates":[{"name":"A","input":4,"cached":2,"output":6},{"name":"B","input":6,"cached":2,"output":1}]}"#;
    fn pick(v: &View) -> Vec<&'static str> {
        v.select(vec![
            Row {
                group: "A",
                title: "Wall Speed",
                a: 4.,
                b: 5.,
            },
            Row {
                group: "A",
                title: "Cost",
                a: 1.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Loss",
                a: 2.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Idle",
                a: f64::NAN,
                b: 1.,
            },
        ])
        .iter()
        .map(|r| r.title)
        .collect()
    }
    #[test]
    fn check_1_effective_prompt_usd_per_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[0].a;
        assert!((x - (3_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_2_blended_usd_per_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[1].a;
        assert!((x - (4_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_3_prompt_share() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[2].a;
        assert!((x - (50_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_4_cache_share_of_prompt_bill() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[3].a;
        assert!((x - (33.333333333333_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_5_output_to_prompt_cost_ratio() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[4].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_6_cost_per_output_m_incl_prompt() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[5].a;
        assert!((x - (12_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_7_monthly_cached_tokens_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[6].a;
        assert!((x - (15_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_8_monthly_uncached_tokens_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[7].a;
        assert!((x - (15_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_9_monthly_output_tokens_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[8].a;
        assert!((x - (15_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_10_output_spend_parity_tokens_per_call() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[9].a;
        assert!((x - (500_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_11_days_until_budget_runs_out() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[10].a;
        assert!((x - (45_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_12_required_discount() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[11].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_13_traffic_growth_headroom() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[12].a;
        assert!((x - (50_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_14_max_output_tokens_per_call() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[13].a;
        assert!((x - (1000_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_15_max_prompt_tokens_per_call() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[14].a;
        assert!((x - (2000_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_16_max_output_usd_per_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[15].a;
        assert!((x - (12_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_17_max_blended_prompt_usd_per_m() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[16].a;
        assert!((x - (6_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_18_budget_per_request_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[17].a;
        assert!((x - (0.009_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_19_monthly_premium_vs_cheapest_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[18].a;
        assert!((x - (45_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_20_break_even_cache_hit() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[19].a;
        assert!((x - (-100_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_21_full_cache_monthly_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[20].a;
        assert!((x - (150_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_22_remaining_cache_opportunity_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[21].a;
        assert!((x - (30_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_23_cache_outage_surcharge() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[22].a;
        assert!((x - (16.66666666667_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_24_cost_per_extra_output_token_usd_monthly() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[23].a;
        assert!((x - (0.18_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_25_cost_per_extra_prompt_token_usd_monthly() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[24].a;
        assert!((x - (0.09_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_26_trim_output_by_20_usd_saved() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[25].a;
        assert!((x - (18_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_27_half_price_uncached_batch_usd_total() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[26].a;
        assert!((x - (105_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_28_retry_until_success_at_10_failure_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[27].a;
        assert!((x - (200_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_29_two_turn_replay_usd_incl_first_call() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[28].a;
        assert!((x - (540_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_30_10_fallback_to_cheapest_usd() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        let x = rows[29].a;
        assert!((x - (175.5_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_31_compare_two_entries() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        assert_eq!(rows.len(), 30);
        assert_ne!(rows[0].a.to_bits(), rows[0].b.to_bits());
        Ok(())
    }
    #[test]
    fn check_32_swap_baseline_and_candidate() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.swap();
        assert_eq!((v.left, v.right), (1, 0));
        Ok(())
    }
    #[test]
    fn check_33_multi_word_search() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.query = "WALL speed".into();
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_34_exclude_multiple_keywords() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.omit = "wall loss".into();
        assert_eq!(pick(&v), ["Cost", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_35_category_isolation() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.group = "B".into();
        assert_eq!(pick(&v), ["Loss", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_36_differences_only() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 1;
        assert_eq!(pick(&v), ["Wall Speed", "Loss"]);
        Ok(())
    }
    #[test]
    fn check_37_increase_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 2;
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_38_decrease_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 3;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_39_undefined_input_audit() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 4;
        assert_eq!(pick(&v), ["Idle"]);
        Ok(())
    }
    #[test]
    fn check_40_minimum_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.threshold = 40.;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_41_alphabetic_index() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 1;
        assert_eq!(pick(&v), ["Cost", "Idle", "Loss", "Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_42_rank_by_absolute_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 2;
        assert_eq!(pick(&v)[0], "Loss");
        Ok(())
    }
    #[test]
    fn check_43_top_n_report() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.limit = 2;
        assert_eq!(pick(&v), ["Wall Speed", "Cost"]);
        Ok(())
    }
    #[test]
    fn check_44_metric_bookmarks() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Idle");
        assert_eq!(v.stars.len(), 1);
        v.star("Idle");
        assert!(v.stars.is_empty());
        Ok(())
    }
    #[test]
    fn check_45_focus_on_bookmarked_measures() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.only = true;
        assert_eq!(pick(&v), ["Cost"]);
        Ok(())
    }
    #[test]
    fn check_46_reset_filters_preserving_selection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.mode = 1;
        v.limit = 1;
        v.reset();
        assert_eq!((pick(&v).len(), v.right, v.stars.len()), (4, 1, 1));
        Ok(())
    }
    #[test]
    fn check_47_csv_report_with_escaped_names() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "=x", "a,b", false).contains("\"'=x\",\"a,b\""));
        Ok(())
    }
    #[test]
    fn check_48_markdown_comparison_table() -> Result<(), String> {
        let rows = compare(&Usage::parse(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "a|b", "c", true).contains("a\\|b"));
        Ok(())
    }
    #[test]
    fn check_49_cli_file_comparison() -> Result<(), String> {
        assert_eq!(from_file(INPUT, 0, 1, None)?.lines().count(), 31);
        Ok(())
    }
    #[test]
    fn check_50_ci_absolute_ceiling_by_metric_number() -> Result<(), String> {
        assert!(from_file(INPUT, 0, 1, Some((1, -1.))).is_err());
        assert!(from_file(INPUT, 0, 1, Some((1, 1e9))).is_ok());
        Ok(())
    }
    #[test]
    fn invalid_selection() {
        assert!(compare(&Usage::parse(INPUT).unwrap(), usize::MAX, 0).is_err());
        assert!(from_file("", 0, 1, None).is_err());
    }
}
#[cfg(test)]
#[test]
fn boundary_case() {
    let data = Usage {
        daily: 0.,
        ..Default::default()
    };
    let rows = compare(&data, 0, 0).unwrap();
    assert_eq!(display(rows[10].a), "N/A");
    assert!(!rows[17].a.is_finite());
}
