use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct Rate {
    pub name: String,
    pub input: f64,
    pub cached: f64,
    pub output: f64,
}
#[derive(Clone, Debug)]
pub struct Usage {
    pub daily: f64,
    pub input: f64,
    pub output: f64,
    pub hit: f64,
    pub budget: f64,
    pub rates: Vec<Rate>,
}
impl Default for Usage {
    fn default() -> Self {
        Self::parse(include_str!("../examples/plan.json")).unwrap()
    }
}
fn number(v: &Value, name: &str) -> Result<f64, String> {
    v[name]
        .as_f64()
        .filter(|n| (0.0..=1e9).contains(n))
        .ok_or_else(|| format!("Expected {name} between 0 and 1 billion"))
}
impl Usage {
    pub fn parse(s: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let hit = number(&v, "cache_percent")?;
        if hit > 100. {
            return Err("Cache share exceeds 100%".into());
        }
        let mut rates = Vec::new();
        for r in v["rates"].as_array().ok_or("Expected rates array")? {
            let name = r["name"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or("Missing rate name")?
                .into();
            rates.push(Rate {
                name,
                input: number(r, "input")?,
                cached: number(r, "cached")?,
                output: number(r, "output")?,
            })
        }
        if !(1..=12).contains(&rates.len()) {
            return Err("Provide 1 to 12 rate cards".into());
        }
        Ok(Self {
            daily: number(&v, "daily")?,
            input: number(&v, "input")?,
            output: number(&v, "output")?,
            budget: number(&v, "budget")?,
            hit,
            rates,
        })
    }
    pub fn costs(&self, r: &Rate) -> [f64; 3] {
        let factor = self.daily * 30. / 1e6;
        let share = self.hit / 100.;
        [
            factor * self.input * (1. - share) * r.input,
            factor * self.input * share * r.cached,
            factor * self.output * r.output,
        ]
    }
    pub fn total(&self, r: &Rate) -> f64 {
        self.costs(r).iter().sum()
    }
    pub fn best(&self) -> &Rate {
        self.rates
            .iter()
            .min_by(|a, b| self.total(a).total_cmp(&self.total(b)))
            .unwrap()
    }
    pub fn report(&self) -> String {
        let rates:Vec<_>=self.rates.iter().map(|r|json!({"name":r.name,"input":r.input,"cached":r.cached,"output":r.output,"monthly_usd":self.total(r),"within_budget":self.total(r)<=self.budget})).collect();
        serde_json::to_string_pretty(&json!({"daily":self.daily,"input":self.input,"output":self.output,"cache_percent":self.hit,"budget":self.budget,"rates":rates})).unwrap()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cold_and_warm() {
        let mut u = Usage {
            daily: 1000.,
            input: 1000.,
            output: 0.,
            hit: 0.,
            ..Default::default()
        };
        let r = &u.rates[0];
        assert_eq!(u.total(r), 30. * r.input);
        u.hit = 100.;
        assert_eq!(u.total(r), 30. * r.cached)
    }
    #[test]
    fn reload() {
        let u = Usage::default();
        assert_eq!(Usage::parse(&u.report()).unwrap().report(), u.report());
    }
    #[test]
    fn invalid() {
        assert!(Usage::parse("{}").is_err());
        assert!(Usage::parse(
            &Usage::default()
                .report()
                .replace("\"daily\": 8000", "\"daily\": -1")
        )
        .is_err())
    }
    #[test]
    fn idle() {
        let u = Usage {
            daily: 0.,
            ..Default::default()
        };
        assert_eq!(u.total(u.best()), 0.)
    }
}
pub mod compare;
