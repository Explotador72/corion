// How many rules the stylesheet parser keeps, and whether a selector survived.
use corion::stylesheet::Stylesheet;

fn main() {
    let path = std::env::args().nth(1).expect("usage: css <page.html|css>");
    let markup = std::fs::read_to_string(&path).expect("read");
    let css = match (markup.find("<style>"), markup.find("</style>")) {
        (Some(start), Some(end)) => markup[start + 7..end].to_string(),
        _ => markup,
    };
    let sheet = Stylesheet::parse(&css);
    println!("rules kept: {}", sheet.rules.len());
    println!("unsupported: {}", sheet.unsupported.len());
    for needle in [".wrap", ".brand", ".hero", ".layout", "aside"] {
        let found = sheet.rules.iter().filter(|rule| rule.parts.iter().any(|part| part.contains(needle))).count();
        println!("{needle:10} rules={found}");
    }
    for rule in &sheet.rules {
        if rule.parts.iter().any(|part| part == ".wrap") {
            println!(".wrap declarations = {:?}", rule.declarations);
            println!(".wrap width = {:?}", rule.style.width);
        }
        if rule.parts.iter().any(|part| part == ".hero") {
            println!(".hero tracks = {:?}", rule.style.grid_columns);
        }
        if rule.parts.iter().any(|part| part == ":root") {
            println!(":root vars = {:?}", rule.style.vars);
        }
    }
}