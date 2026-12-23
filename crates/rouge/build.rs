use std::env::{var, var_os};
use std::fs::{create_dir_all, read_dir, read_to_string, write};
use std::path::{Path, PathBuf};

const REPO_BLOB: &str = "https://github.com/jcarver989/rouge/blob/main";

fn main() {
    println!("cargo::rustc-check-cfg=cfg(devtools)");
    let wanted = var_os("CARGO_FEATURE_DEVTOOLS").is_some();
    let unix = var_os("CARGO_CFG_UNIX").is_some();
    let os = var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if wanted && unix && os != "android" && os != "ios" {
        println!("cargo::rustc-cfg=devtools");
    }
    prepare_docs();
}

fn prepare_docs() {
    let manifest_dir = PathBuf::from(var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let docs_dir = manifest_dir.join("docs");
    let out_dir = PathBuf::from(var("OUT_DIR").expect("OUT_DIR")).join("docs");
    println!("cargo::rerun-if-changed=docs");
    create_dir_all(&out_dir).expect("create OUT_DIR/docs");

    let mut entries: Vec<PathBuf> = read_dir(&docs_dir)
        .expect("read docs directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .collect();
    entries.sort();

    for path in entries {
        let name = path
            .file_name()
            .and_then(|file| file.to_str())
            .expect("utf-8 doc filename");
        println!("cargo::rerun-if-changed=docs/{name}");
        let raw = read_to_string(&path).expect("read markdown doc");
        let rendered = render_for_rustdoc(&raw);
        write(out_dir.join(name), rendered).expect("write processed markdown doc");
    }
}

fn render_for_rustdoc(input: &str) -> String {
    let body = strip_frontmatter(input);
    let mut output = String::with_capacity(body.len());
    let mut fence: Option<(char, usize)> = None;

    for line in body.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some((marker, width)) = fence {
            if is_closing_fence(trimmed, marker, width) {
                fence = None;
            }
            output.push_str(line);
            continue;
        }
        if let Some(opened) = opening_fence(trimmed) {
            fence = Some(opened);
            output.push_str(line);
            continue;
        }
        output.push_str(&rewrite_line(line));
    }

    output
}

fn strip_frontmatter(input: &str) -> &str {
    let Some(rest) = input
        .strip_prefix("---\n")
        .or_else(|| input.strip_prefix("---\r\n"))
    else {
        return input;
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        if line.trim() == "---" {
            return rest[offset..].trim_start_matches(['\r', '\n']);
        }
    }
    input
}

fn opening_fence(trimmed: &str) -> Option<(char, usize)> {
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let width = trimmed.chars().take_while(|&ch| ch == marker).count();
    (width >= 3).then_some((marker, width))
}

fn is_closing_fence(trimmed: &str, marker: char, width: usize) -> bool {
    let count = trimmed.chars().take_while(|&ch| ch == marker).count();
    count >= width && trimmed[count..].trim().is_empty()
}

fn rewrite_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;
    let mut in_code = false;
    let mut code_ticks = 0usize;

    while index < bytes.len() {
        if bytes[index] == b'`' {
            let start = index;
            while index < bytes.len() && bytes[index] == b'`' {
                index += 1;
            }
            let ticks = index - start;
            if !in_code {
                in_code = true;
                code_ticks = ticks;
            } else if ticks == code_ticks {
                in_code = false;
                code_ticks = 0;
            }
            out.push_str(&line[start..index]);
            continue;
        }

        if !in_code
            && bytes[index] == b']'
            && index + 1 < bytes.len()
            && bytes[index + 1] == b'('
            && let Some((target, end)) = parse_link_target(line, index + 2)
        {
            out.push_str("](");
            out.push_str(&rewrite_target(target));
            out.push(')');
            index = end;
            continue;
        }

        let ch = line[index..].chars().next().expect("valid utf-8");
        out.push(ch);
        index += ch.len_utf8();
    }

    out
}

fn parse_link_target(line: &str, start: usize) -> Option<(&str, usize)> {
    let bytes = line.as_bytes();
    let mut depth = 0usize;
    let mut index = start;
    while index < bytes.len() {
        match bytes[index] {
            b'(' => depth += 1,
            b')' => {
                if depth == 0 {
                    return Some((&line[start..index], index + 1));
                }
                depth -= 1;
            }
            b'\n' | b'\r' => return None,
            _ => {}
        }
        index += 1;
    }
    None
}

fn rewrite_target(target: &str) -> String {
    let trimmed = target.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
        || trimmed.starts_with("crate::")
    {
        return target.to_owned();
    }

    let (path, fragment) = match trimmed.split_once('#') {
        Some((p, frag)) => (p, Some(frag)),
        None => (trimmed, None),
    };

    let rewritten = if let Some(rest) = path.strip_prefix("../../../") {
        format!("{REPO_BLOB}/{rest}")
    } else if let Some(rest) = path.strip_prefix("../../") {
        format!("{REPO_BLOB}/crates/{rest}")
    } else if let Some(rest) = path.strip_prefix("../") {
        format!("{REPO_BLOB}/crates/rouge/{rest}")
    } else if !path.contains('/')
        && Path::new(path).extension().and_then(|ext| ext.to_str()) == Some("md")
    {
        let stem = path.strip_suffix(".md").expect("md suffix");
        match stem {
            "overview" => "crate".to_owned(),
            "index" => "crate::guide".to_owned(),
            slug => format!("crate::guide::{}", slug.replace('-', "_")),
        }
    } else {
        return target.to_owned();
    };

    match fragment {
        Some(frag) => format!("{rewritten}#{frag}"),
        None => rewritten,
    }
}
