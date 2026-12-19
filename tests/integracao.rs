use ara1967::grafico::grafico_svg;
use ara1967::nucleo::{demo_input, parse_input, plan_sauce, SauceInput};
use ara1967::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

fn input(sauce: &str, volume_ml: f64, richness: &str) -> SauceInput {
    SauceInput { sauce: sauce.into(), volume_ml, richness: richness.into() }
}

fn ingredient(r: &ara1967::nucleo::SauceResult, name: &str) -> f64 {
    r.ingredients.iter().find(|(k, _)| k == name).map(|(_, v)| *v).unwrap()
}

#[test]
fn demo_bechamel() {
    let r = plan_sauce(&demo_input()).unwrap();
    assert_eq!(r.base, "milk");
    assert_eq!(r.roux, "white");
    assert_eq!(ingredient(&r, "milk_ml"), 1000.0);
    assert_eq!(ingredient(&r, "butter_g"), 60.0);
    assert_eq!(ingredient(&r, "flour_g"), 60.0);
    assert_eq!(r.simmer_min, 20.0);
    assert_eq!(r.derivatives, vec!["mornay", "soubise", "nantua"]);
    assert_eq!(r.warnings, vec!["skin"]);
}

#[test]
fn scaling_and_richness() {
    let half = plan_sauce(&input("veloute", 500.0, "classic")).unwrap();
    assert_eq!(ingredient(&half, "stock_ml"), 500.0);
    assert_eq!(ingredient(&half, "butter_g"), 25.0);
    let rich = plan_sauce(&input("hollandaise", 1000.0, "rich")).unwrap();
    assert_eq!(ingredient(&rich, "butter_g"), 630.0); // 450 * 1.4
    assert_eq!(ingredient(&rich, "lemon_ml"), 30.0);  // non-fat unchanged
    assert!(rich.warnings.iter().any(|w| w == "breaks_heat"));
    assert!(rich.warnings.iter().any(|w| w == "serve_warm"));
    let light = plan_sauce(&input("bechamel", 2000.0, "light")).unwrap();
    assert_eq!(ingredient(&light, "butter_g"), 84.0); // 60 * 2 * 0.7
}

#[test]
fn family_tree() {
    for (sauce, base, roux) in [
        ("bechamel", "milk", "white"), ("veloute", "white_stock", "blond"),
        ("espagnole", "brown_stock", "brown"), ("hollandaise", "egg_butter", "none"),
        ("tomate", "tomato", "blond"),
    ] {
        let r = plan_sauce(&input(sauce, 1000.0, "classic")).unwrap();
        assert_eq!(r.base, base);
        assert_eq!(r.roux, roux);
        assert_eq!(r.derivatives.len(), 3);
    }
    let esp = plan_sauce(&input("espagnole", 1000.0, "classic")).unwrap();
    assert_eq!(esp.simmer_min, 240.0);
    assert!(esp.warnings.iter().any(|w| w == "skim"));
}

#[test]
fn validation_and_parse() {
    assert!(plan_sauce(&input("aioli", 1000.0, "classic")).is_err());
    assert!(plan_sauce(&input("bechamel", 0.0, "classic")).is_err());
    assert!(plan_sauce(&input("bechamel", 1000.0, "extra")).is_err());
    let parsed = parse_input(
        "{\"sauce\": \"tomate\", \"volume_ml\": 500, \"richness\": \"classic\"}").unwrap();
    let r = plan_sauce(&parsed).unwrap();
    assert_eq!(ingredient(&r, "tomato_g"), 450.0);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1967"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1967\""), "{}", health);
    let demo = get("/api/demo");
    assert!(demo.contains("\"bechamel\""), "{}", demo);
    let _ = child.kill();
}
