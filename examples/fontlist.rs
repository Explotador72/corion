// Which families does the engine's font database actually know?
fn main() {
    let engine = corion::text::TextEngine::new();
    let families: Vec<String> = engine.families();
    for needle in ["palatino", "iowan", "georgia", "times", "inter", "segoe", "cascadia", "consolas"] {
        let mut found: Vec<String> = families
            .iter()
            .filter(|name| name.to_lowercase().contains(needle))
            .cloned()
            .collect();
        found.sort();
        found.dedup();
        println!("{needle:10} -> {:?}", found);
    }
}