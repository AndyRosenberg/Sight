//! Where an anchor lands in a file.
//!
//! An anchor is a path plus a name, and no two languages agree on how to
//! spell the rest. So this looks for the name as a whole word and prefers
//! the line that also carries a declaration keyword for the anchor's kind.
//! It is a guess, and it says so: a wrong guess lands in the right file,
//! which is most of the value.
//!
//! One implementation, because the checker and the code pane have to agree.
//! When they disagreed, `check` passed anchors the pane could not open, and
//! the only way to find out was to click.

/// Words that introduce a declaration of each anchor kind.
fn declares(kind: &str) -> &'static [&'static str] {
    match kind {
        "function" => &[
            "fn", "function", "def", "func", "fun", "sub", "void", "int", "static", "public",
            "private",
        ],
        "method" => &["fn", "function", "def", "func", "fun", "sub"],
        "class" => &[
            "class",
            "struct",
            "interface",
            "object",
            "enum",
            "trait",
            "record",
        ],
        "type" => &[
            "class",
            "struct",
            "interface",
            "enum",
            "trait",
            "type",
            "typedef",
            "record",
            "union",
        ],
        "constant" => &["const", "constexpr", "static", "final", "let"],
        "variable" => &["let", "var", "const", "static", "final"],
        "field" => &["let", "var", "const", "static", "final"],
        "module" => &["mod", "module", "namespace", "package"],
        _ => &[],
    }
}

/// The name an anchor points at, and the kind it claims.
///
/// `function:main` names a kind. `User.save` is a path to a name, and the
/// kind is unknown, so any line will do.
pub fn split(symbol: &str) -> (&str, &str) {
    match symbol.split_once(':') {
        Some((kind, rest)) if !rest.is_empty() => (kind, rest),
        _ => ("decl", symbol),
    }
}

/// The line where a symbol is declared, counting from one.
pub fn find(text: &str, symbol: &str) -> Option<u32> {
    let (kind, name) = split(symbol);
    let leaf = name.rsplit('.').next().unwrap_or(name);
    if leaf.is_empty() {
        return None;
    }
    let keywords = declares(kind);

    let mut loose = None;
    let mut in_comment = None;
    for (i, line) in text.lines().enumerate() {
        if !has_word(line, leaf) {
            continue;
        }
        if keywords.iter().any(|k| introduces(line, k)) {
            return Some(i as u32 + 1);
        }
        // A comment names things; it does not declare them. `on` in
        // "The names on the release page" is the same word as `on:` two
        // lines down, and a reader who clicks the second one lands in the
        // middle of a sentence. Every language here starts a comment with
        // `#` or `//`, so this costs no guessing.
        if comment(line) {
            in_comment.get_or_insert(i as u32 + 1);
            continue;
        }
        loose.get_or_insert(i as u32 + 1);
    }
    loose.or(in_comment)
}

/// Whether the line is a comment, by the two spellings every language in
/// `docs/languages.md` shares.
fn comment(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('#') || t.starts_with("//")
}

/// Whether `word` appears in `line` bounded by something that is not part
/// of an identifier. `save!` and `valid?` are names, so the punctuation
/// travels with them.
fn has_word(line: &str, word: &str) -> bool {
    let mut from = 0;
    while let Some(at) = line[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let before = line[..start].chars().next_back();
        let after = line[end..].chars().next();
        let bound = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        if bound(before) && bound(after) {
            return true;
        }
        from = end;
    }
    false
}

/// Whether `line` carries the keyword as a word followed by space, which is
/// how every language in the list separates a keyword from what it names.
fn introduces(line: &str, keyword: &str) -> bool {
    let mut from = 0;
    while let Some(at) = line[from..].find(keyword) {
        let start = from + at;
        let end = start + keyword.len();
        let before = line[..start].chars().next_back();
        let spaced = line[end..].starts_with(char::is_whitespace);
        let bound = before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        if bound && spaced {
            return true;
        }
        from = end;
    }
    false
}

/// Whether an anchor path leaves the workspace.
///
/// Lexical, not canonical: the answer must not depend on whether the file
/// exists yet, and `check` has to give the same verdict on a machine where
/// the sibling repository is absent. `api::safe_join` still canonicalizes
/// before it reads, because that guard protects the HTTP server.
pub fn escapes(rel: &std::path::Path) -> bool {
    if rel.is_absolute() {
        return true;
    }
    let mut depth = 0i32;
    for part in rel.components() {
        match part {
            std::path::Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return true;
                }
            }
            std::path::Component::Normal(_) => depth += 1,
            std::path::Component::CurDir => {}
            _ => return true,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, symbol: &str) -> Option<u32> {
        find(text, symbol)
    }

    #[test]
    fn a_rust_function() {
        let text = "use std::io;\n\nfn main() {\n}\n";
        assert_eq!(at(text, "function:main"), Some(3));
    }

    #[test]
    fn a_ruby_method_and_a_class_method() {
        let text = "class User\n  def save\n  end\n\n  def self.find(id)\n  end\nend\n";
        assert_eq!(at(text, "method:User.save"), Some(2));
        assert_eq!(at(text, "method:User.find"), Some(5));
    }

    #[test]
    fn a_bang_and_a_question_mark_are_part_of_the_name() {
        let text = "class User\n  def save!\n  end\n\n  def valid?\n  end\nend\n";
        assert_eq!(at(text, "method:save!"), Some(2));
        assert_eq!(at(text, "method:valid?"), Some(5));
        assert_eq!(
            at(text, "method:save"),
            Some(2),
            "the shorter name still finds it"
        );
    }

    #[test]
    fn a_typescript_function_and_a_const() {
        let text = "export function render(x: number) {\n}\n\nexport const LIMIT = 10;\n";
        assert_eq!(at(text, "function:render"), Some(1));
        assert_eq!(at(text, "constant:LIMIT"), Some(4));
    }

    #[test]
    fn a_graphql_mutation_is_a_line_with_the_name() {
        let text = "query Foo {\n  x\n}\n\nmutation Checkpoint {\n  y\n}\n";
        assert_eq!(at(text, "decl:Checkpoint"), Some(5));
    }

    #[test]
    fn a_declaration_beats_a_mention() {
        let text = "// main is called by the loader\nfn main() {}\n";
        assert_eq!(at(text, "function:main"), Some(2));
    }

    #[test]
    fn a_mention_alone_still_lands_somewhere() {
        let text = "// main is called by the loader\n";
        assert_eq!(at(text, "function:main"), Some(1));
    }

    #[test]
    fn a_name_that_is_not_there_is_not_found() {
        assert_eq!(at("fn main() {}\n", "function:other"), None);
    }

    #[test]
    fn a_name_inside_a_longer_identifier_is_not_a_match() {
        assert_eq!(
            at("fn main_loop() {}\nfn domain() {}\n", "function:main"),
            None
        );
    }

    #[test]
    fn a_path_that_climbs_out_of_the_workspace() {
        assert!(!escapes(std::path::Path::new("src/main.rs")));
        assert!(!escapes(std::path::Path::new("./src/main.rs")));
        assert!(!escapes(std::path::Path::new("a/../b.rs")));
        assert!(escapes(std::path::Path::new("../other/app/x.rb")));
        assert!(escapes(std::path::Path::new("src/../../x.rb")));
        assert!(escapes(std::path::Path::new("/etc/passwd")));
    }

    #[test]
    fn an_empty_name_finds_nothing() {
        assert_eq!(at("fn main() {}\n", "function:"), None);
        assert_eq!(at("fn main() {}\n", ""), None);
    }
}
