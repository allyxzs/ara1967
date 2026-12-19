//! French mother sauces notebook: five mothers, derivatives, scaled quantities.
use crate::json::{escape, fmt_num, get_number, get_string};

pub struct Mother {
    pub base: &'static str,
    pub roux: &'static str,
    pub simmer_min: f64,
    /// (ingredient, grams per litre, is_fat)
    pub ingredients: &'static [(&'static str, f64, bool)],
    pub derivatives: &'static [&'static str],
    pub warning: &'static str,
}

pub fn mother(name: &str) -> Option<Mother> {
    Some(match name {
        "bechamel" => Mother {
            base: "milk", roux: "white", simmer_min: 20.0, warning: "skin",
            ingredients: &[("milk_ml", 1000.0, false), ("butter_g", 60.0, true),
                           ("flour_g", 60.0, false), ("nutmeg_g", 1.0, false),
                           ("salt_g", 8.0, false)],
            derivatives: &["mornay", "soubise", "nantua"],
        },
        "veloute" => Mother {
            base: "white_stock", roux: "blond", simmer_min: 45.0, warning: "skin",
            ingredients: &[("stock_ml", 1000.0, false), ("butter_g", 50.0, true),
                           ("flour_g", 50.0, false), ("lemon_ml", 10.0, false),
                           ("salt_g", 8.0, false)],
            derivatives: &["allemande", "supreme", "poulette"],
        },
        "espagnole" => Mother {
            base: "brown_stock", roux: "brown", simmer_min: 240.0, warning: "skim",
            ingredients: &[("stock_ml", 1000.0, false), ("butter_g", 45.0, true),
                           ("flour_g", 45.0, false), ("tomato_paste_g", 30.0, false),
                           ("mirepoix_g", 120.0, false), ("salt_g", 6.0, false)],
            derivatives: &["bordelaise", "chasseur", "diable"],
        },
        "hollandaise" => Mother {
            base: "egg_butter", roux: "none", simmer_min: 10.0, warning: "breaks_heat",
            ingredients: &[("butter_g", 450.0, true), ("egg_yolk_g", 120.0, true),
                           ("lemon_ml", 30.0, false), ("water_ml", 30.0, false),
                           ("salt_g", 5.0, false)],
            derivatives: &["bearnaise", "maltaise", "mousseline"],
        },
        "tomate" => Mother {
            base: "tomato", roux: "blond", simmer_min: 90.0, warning: "acidity",
            ingredients: &[("tomato_g", 900.0, false), ("onion_g", 100.0, false),
                           ("butter_g", 40.0, true), ("flour_g", 30.0, false),
                           ("sugar_g", 10.0, false), ("salt_g", 8.0, false)],
            derivatives: &["provencale", "portugaise", "creole"],
        },
        _ => return None,
    })
}

#[derive(Debug, Clone)]
pub struct SauceInput {
    pub sauce: String,
    pub volume_ml: f64,
    pub richness: String,
}

#[derive(Debug, Clone)]
pub struct SauceResult {
    pub sauce: String,
    pub volume_ml: f64,
    pub base: String,
    pub roux: String,
    pub ingredients: Vec<(String, f64)>,
    pub simmer_min: f64,
    pub derivatives: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> SauceInput {
    SauceInput { sauce: "bechamel".into(), volume_ml: 1000.0, richness: "classic".into() }
}

pub fn parse_input(src: &str) -> Result<SauceInput, String> {
    Ok(SauceInput {
        sauce: get_string(src, "sauce").ok_or("missing sauce")?,
        volume_ml: get_number(src, "volume_ml").ok_or("missing volume_ml")?,
        richness: get_string(src, "richness").ok_or("missing richness")?,
    })
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn plan_sauce(input: &SauceInput) -> Result<SauceResult, String> {
    let spec = mother(&input.sauce)
        .ok_or_else(|| format!("unknown sauce: {}", input.sauce))?;
    if input.volume_ml <= 0.0 || input.volume_ml > 20000.0 {
        return Err("volume_ml must be in (0, 20000]".into());
    }
    let fat_factor = match input.richness.as_str() {
        "light" => 0.7,
        "classic" => 1.0,
        "rich" => 1.4,
        other => return Err(format!("unknown richness: {}", other)),
    };
    let scale = input.volume_ml / 1000.0;
    let ingredients = spec.ingredients.iter().map(|(name, grams, is_fat)| {
        let factor = if *is_fat { fat_factor } else { 1.0 };
        (name.to_string(), round1(grams * scale * factor))
    }).collect();
    let mut warnings = vec![spec.warning.to_string()];
    if input.richness == "rich" && input.sauce == "hollandaise" {
        warnings.push("serve_warm".into());
    }
    Ok(SauceResult {
        sauce: input.sauce.clone(),
        volume_ml: input.volume_ml,
        base: spec.base.into(),
        roux: spec.roux.into(),
        ingredients,
        simmer_min: spec.simmer_min,
        derivatives: spec.derivatives.iter().map(|d| d.to_string()).collect(),
        warnings,
    })
}

fn ingredients_json(r: &SauceResult, pretty: bool) -> String {
    let items: Vec<String> = r.ingredients.iter()
        .map(|(k, v)| format!("\"{}\":{}{}", escape(k), if pretty { " " } else { "" }, fmt_num(*v)))
        .collect();
    if pretty {
        format!("{{\n    {}\n  }}", items.join(",\n    "))
    } else {
        format!("{{{}}}", items.join(","))
    }
}

fn list_json(items: &[String]) -> String {
    items.iter().map(|w| format!("\"{}\"", escape(w))).collect::<Vec<_>>().join(",")
}

pub fn result_json(r: &SauceResult) -> String {
    format!(
        "{{\"sauce\":\"{}\",\"volume_ml\":{},\"base\":\"{}\",\"roux\":\"{}\",\"ingredients\":{},\"simmer_min\":{},\"derivatives\":[{}],\"warnings\":[{}]}}",
        escape(&r.sauce), fmt_num(r.volume_ml), escape(&r.base), escape(&r.roux),
        ingredients_json(r, false), fmt_num(r.simmer_min),
        list_json(&r.derivatives), list_json(&r.warnings))
}

pub fn result_json_pretty(r: &SauceResult) -> String {
    let deriv: Vec<String> = r.derivatives.iter().map(|d| format!("\"{}\"", escape(d))).collect();
    let warn: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"sauce\": \"{}\",\n  \"volume_ml\": {},\n  \"base\": \"{}\",\n  \"roux\": \"{}\",\n  \"ingredients\": {},\n  \"simmer_min\": {},\n  \"derivatives\": [{}],\n  \"warnings\": [{}]\n}}",
        escape(&r.sauce), fmt_num(r.volume_ml), escape(&r.base), escape(&r.roux),
        ingredients_json(r, true), fmt_num(r.simmer_min),
        if deriv.is_empty() { String::new() } else { format!("\n    {}\n  ", deriv.join(",\n    ")) },
        if warn.is_empty() { String::new() } else { format!("\n    {}\n  ", warn.join(",\n    ")) })
}
