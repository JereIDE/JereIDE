use jereide_data::lookup_language_by_path;
use jereide_settings::{
    syntax_keyword, syntax_keyword2, syntax_number, syntax_string, text_default,
};
use jereide_syntax::SyntaxHighlighter;

fn highlighted_colors(file: &str, text: &str) -> Vec<eframe::egui::Color32> {
    let mut hl = SyntaxHighlighter::new(14.0, Some(file));
    hl.highlight(text)
        .sections
        .iter()
        .map(|s| s.format.color)
        .collect()
}

#[test]
fn every_listed_language_has_a_syntax_file() {
    let cases = [
        ("main.rs", "rs"),
        ("main.py", "py"),
        ("app.js", "js"),
        ("app.jsx", "js"),
        ("app.ts", "ts"),
        ("app.tsx", "ts"),
        ("data.json", "json"),
        ("index.html", "html"),
        ("style.css", "css"),
        ("README.md", "md"),
        ("Cargo.toml", "toml"),
        ("config.yaml", "yaml"),
        ("config.yml", "yaml"),
        ("run.sh", "sh"),
        ("run.zsh", "sh"),
        ("run.bash", "sh"),
        ("Main.java", "java"),
        ("main.c", "c"),
        ("main.h", "c"),
        ("main.cpp", "cpp"),
        ("main.hpp", "cpp"),
        ("main.go", "go"),
        ("main.rb", "rb"),
        ("query.sql", "sql"),
        ("Main.kt", "kt"),
        ("main.swift", "swift"),
        ("main.scala", "scala"),
        ("Program.cs", "cs"),
    ];
    for (path, expected) in cases {
        let info = lookup_language_by_path(Some(path))
            .unwrap_or_else(|| panic!("no language registered for {path}"));
        assert_eq!(
            info.syntax_file.as_deref(),
            Some(expected),
            "wrong syntax file for {path}"
        );
    }
}

#[test]
fn syntax_files_highlight_their_language() {
    let cases = [
        ("js", "// note\nconst x = \"hi\";\n", syntax_keyword()),
        (
            "ts",
            "// note\ninterface A { x: number }\n",
            syntax_keyword(),
        ),
        (
            "css",
            "/* note */\n.a { color: #fff; }\n",
            syntax_keyword2(),
        ),
        (
            "toml",
            "# note\n[table]\nkey = \"value\"\n",
            syntax_keyword(),
        ),
        ("yaml", "# note\nkey: \"value\"\n", syntax_keyword2()),
        ("sh", "# note\necho \"$HOME\"\n", syntax_keyword2()),
        ("java", "// note\npublic class A {}\n", syntax_keyword()),
        (
            "c",
            "#include <stdio.h>\nint main(void) { return 0; }\n",
            syntax_keyword(),
        ),
        (
            "cpp",
            "// note\nstd::string s = \"x\";\n",
            syntax_keyword2(),
        ),
        (
            "go",
            "// note\nfunc main() { var x int }\n",
            syntax_keyword(),
        ),
        ("rb", "# note\ndef foo\n  :bar\nend\n", syntax_keyword()),
        ("sql", "-- note\nSELECT id FROM users;\n", syntax_keyword()),
        (
            "kt",
            "// note\nfun main() { val x = \"hi\" }\n",
            syntax_keyword(),
        ),
        (
            "swift",
            "// note\nfunc main() { let x = \"hi\" }\n",
            syntax_keyword(),
        ),
        (
            "scala",
            "// note\nobject A { val x = \"hi\" }\n",
            syntax_keyword(),
        ),
        (
            "cs",
            "// note\npublic class A { string s = \"hi\"; }\n",
            syntax_keyword(),
        ),
    ];
    for (file, text, expected) in cases {
        let colors = highlighted_colors(file, text);
        assert!(
            colors.iter().any(|&c| c != text_default()),
            "no highlighting produced for {file}: {colors:?}"
        );
        assert!(
            colors.contains(&expected),
            "expected a keyword-colored section for {file}, got {colors:?}"
        );
    }
}

#[test]
fn syntax_highlighter_json() {
    let mut hl = SyntaxHighlighter::new(14.0, Some("json"));
    let job = hl.highlight("{\"key\": 42, \"ok\": true}").clone();
    assert_eq!(job.text, "{\"key\": 42, \"ok\": true}");

    let mut saw_string = false;
    let mut saw_number = false;
    for s in &job.sections {
        if s.format.color == syntax_string() {
            saw_string = true;
        }
        if s.format.color == syntax_number() {
            saw_number = true;
        }
    }
    assert!(saw_string, "expected JSON strings to be highlighted");
    assert!(saw_number, "expected JSON numbers to be highlighted");
}

#[test]
fn syntax_highlighter_empty_text() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    let job = hl.highlight("").clone();
    assert_eq!(job.text, "");
}

#[test]
fn syntax_highlighter_plain_text() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    let job = hl.highlight("hello world").clone();
    assert_eq!(job.text, "hello world");
}

#[test]
fn syntax_highlighter_rust_keyword() {
    let mut hl = SyntaxHighlighter::new(14.0, Some("rs"));
    let job = hl.highlight("fn main() {}").clone();
    assert_eq!(job.text, "fn main() {}");
}

#[test]
fn syntax_highlighter_cache_same_input() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    let job1 = hl.highlight("hello").clone();
    let job2 = hl.highlight("hello").clone();
    assert_eq!(job1.text, job2.text);
}

#[test]
fn syntax_highlighter_cache_invalidated_on_change() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    hl.highlight("hello");
    let job = hl.highlight("world").clone();
    assert_eq!(job.text, "world");
}

#[test]
fn syntax_highlighter_html_tags() {
    let mut hl = SyntaxHighlighter::new(14.0, Some("html"));
    let job = hl.highlight("<div class=\"note\">hi</div>").clone();
    assert_eq!(job.text, "<div class=\"note\">hi</div>");
    assert!(job.sections.len() > 1);
}

#[test]
fn syntax_highlighter_html_comment() {
    let mut hl = SyntaxHighlighter::new(14.0, Some("html"));
    let job = hl.highlight("<!-- a comment --><p>x</p>").clone();
    assert_eq!(job.text, "<!-- a comment --><p>x</p>");
}

#[test]
fn syntax_highlighter_switching_extension() {
    let mut hl = SyntaxHighlighter::new(14.0, Some("rs"));
    let job_rs = hl.highlight("fn main() {}").clone();
    assert_eq!(job_rs.text, "fn main() {}");

    let mut hl2 = SyntaxHighlighter::new(14.0, Some("py"));
    let job_py = hl2.highlight("def main():").clone();
    assert_eq!(job_py.text, "def main():");
}

#[test]
fn syntax_highlighter_multi_line() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    let text = "line1\nline2\nline3";
    let job = hl.highlight(text).clone();
    assert_eq!(job.text, text);
}

#[test]
fn syntax_highlighter_trailing_newline() {
    let mut hl = SyntaxHighlighter::new(14.0, None);
    let text = "line1\nline2\n";
    let job = hl.highlight(text).clone();
    assert_eq!(job.text, text);
}
