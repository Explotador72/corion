# CSS custom properties: --name declarations, var() resolution, inheritance.
from pathlib import Path

style = Path("src/style.rs")
text = style.read_text(encoding="utf-8")

# Field + default.
text = text.replace(
    "    pub table_columns: usize,",
    "    pub table_columns: usize,\n    /// Custom properties, inherited like text colour.\n    pub vars: std::collections::HashMap<String, String>,",
    1,
)
text = text.replace(
    "            table_columns: 0,",
    "            table_columns: 0,\n            vars: std::collections::HashMap::new(),",
    1,
)

# apply(): two passes, variables first.
text = text.replace(
    '''/// Apply declarations on top of an existing style (stylesheets, inline overrides).
pub fn apply(style: &mut Style, declarations: &str) -> Vec<String> {
    let mut unknown = Vec::new();
''',
    '''/// Apply declarations on top of an existing style (stylesheets, inline overrides).
///
/// Custom properties are collected first, so a `var()` in the same block resolves.
pub fn apply(style: &mut Style, declarations: &str) -> Vec<String> {
    let mut unknown = Vec::new();

    for declaration in declarations.split(';') {
        let declaration = declaration.trim();
        if let Some((name, value)) = declaration.split_once(':') {
            let name = name.trim();
            if let Some(variable) = name.strip_prefix("--") {
                style
                    .vars
                    .insert(format!("--{variable}"), value.trim().to_string());
            }
        }
    }
''',
    1,
)

# Resolve var() for every value before matching.
text = text.replace(
    '''        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        match name.as_str() {''',
    '''        let name = name.trim().to_ascii_lowercase();
        let value = resolve_vars(value.trim(), &style.vars);
        let value = value.as_str();
        if name.starts_with("--") {
            continue;
        }
        match name.as_str() {''',
    1,
)

# Inheritance of variables.
text = text.replace(
    '''    pub fn inherit_text_from(&mut self, parent: &Style) {''',
    '''    /// Custom properties inherit: a child sees every `--x` declared above it.
    pub fn inherit_vars_from(&mut self, parent: &Style) {
        for (name, value) in &parent.vars {
            self.vars.entry(name.clone()).or_insert_with(|| value.clone());
        }
    }

    pub fn inherit_text_from(&mut self, parent: &Style) {''',
    1,
)

# overlay(): variables from the rule win.
text = text.replace(
    '''        if from.has_background {''',
    '''        for (name, value) in &from.vars {
            self.vars.insert(name.clone(), value.clone());
        }
        if from.has_background {''',
    1,
)

# The resolver.
text = text.replace(
    "fn align_of(value: &str, fallback: Align) -> Align {",
    '''/// Replace `var(--x)` and `var(--x, fallback)` from the inherited properties.
fn resolve_vars(value: &str, vars: &std::collections::HashMap<String, String>) -> String {
    let mut result = value.to_string();
    let mut guard = 0;
    while let Some(start) = result.find("var(") {
        guard += 1;
        if guard > 20 {
            break;
        }
        let Some(close) = result[start..].find(')').map(|offset| start + offset) else {
            break;
        };
        let inner = result[start + 4..close].to_string();
        let (name, fallback) = match inner.split_once(',') {
            Some((name, fallback)) => (name.trim().to_string(), fallback.trim().to_string()),
            None => (inner.trim().to_string(), String::new()),
        };
        let replacement = vars
            .get(&name)
            .cloned()
            .unwrap_or(fallback);
        result.replace_range(start..=close, &replacement);
    }
    result
}

fn align_of(value: &str, fallback: Align) -> Align {''',
    1,
)

style.write_text(text, encoding="utf-8")

layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
source = source.replace(
    "    effective.inherit_text_from(parent_style);",
    "    effective.inherit_vars_from(parent_style);\n    effective.inherit_text_from(parent_style);",
    1,
)
layout.write_text(source, encoding="utf-8")

print("variables CSS implementadas")
