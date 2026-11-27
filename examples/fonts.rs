// Does the engine resolve a named font family?
use corion::text::{TextEngine, TextStyle};

fn main() {
    let mut engine = TextEngine::new();
    let base = TextStyle::default();
    let probe = |engine: &mut TextEngine, family: Option<String>, weight: u16| {
        let style = TextStyle { family, weight, ..base.clone() };
        let (a, _) = engine.measure("iiiiiiii", &style, 400.0);
        let (b, _) = engine.measure("MMMMMMMM", &style, 400.0);
        (a, b)
    };
    let (a, b) = probe(&mut engine, None, 400);
    println!("default:    iiiiiiii={a} MMMMMMMM={b}");
    let (a, b) = probe(&mut engine, Some("Consolas".into()), 400);
    println!("Consolas:   iiiiiiii={a} MMMMMMMM={b}");
    let (a, b) = probe(&mut engine, Some("Inter".into()), 400);
    println!("Inter:      iiiiiiii={a} MMMMMMMM={b}");
    let (a, b) = probe(&mut engine, Some("Segoe UI".into()), 700);
    println!("Segoe bold: iiiiiiii={a} MMMMMMMM={b}");
}