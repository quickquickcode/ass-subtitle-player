use anyhow::{anyhow, Result};
use regex::Regex;

use crate::model::{Dialogue, Subtitle, Token, TokenKind};

pub fn parse_ass(content: &str) -> Result<Subtitle> {
    let mut in_events = false;
    let mut format_fields: Vec<String> = Vec::new();
    let mut dialogues: Vec<Dialogue> = Vec::new();

    let time_re = Regex::new(r"^(?P<h>\d+):(?P<m>\d{2}):(?P<s>\d{2})\.(?P<cs>\d{2})$").unwrap();
    let override_tag_re = Regex::new(r"\{[^}]*\}").unwrap();

    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches(['\r', '\n']);
        if line.starts_with('[') && line.ends_with(']') {
            in_events = line.eq_ignore_ascii_case("[Events]");
            continue;
        }
        if in_events {
            if line.to_ascii_lowercase().starts_with("format:") {
                // 提取 "format:" 后的字段字符串
                let s = &line[7..];
                format_fields = s
                    .split(',')
                    .map(|f| f.trim().to_string())
                    .collect();
                continue;
            }
            if line.to_ascii_lowercase().starts_with("dialogue:") {
                if format_fields.is_empty() {
                    return Err(anyhow!("Dialogue found before Format line"));
                }
                let payload = &line[9..];
                // Split by first (N-1) commas into owned Strings; rest is Text
                let mut parts: Vec<String> = Vec::new();
                let mut current = String::new();
                let mut comma_count = 0usize;
                let max_commas = format_fields.len().saturating_sub(1);
                for ch in payload.chars() {
                    if ch == ',' && comma_count < max_commas {
                        parts.push(std::mem::take(&mut current));
                        comma_count += 1;
                    } else {
                        current.push(ch);
                    }
                }
                parts.push(current);
                if parts.len() != format_fields.len() {
                    // Malformed line, skip
                    if parts.len() != format_fields.len() {
                        continue; // skip malformed line
                    }
                    build_dialogue(&format_fields, &parts, &time_re, &override_tag_re, &mut dialogues);
                } else {
                    build_dialogue(&format_fields, &parts, &time_re, &override_tag_re, &mut dialogues);
                }
            }
        }
    }

    // sort and index
    dialogues.sort_by_key(|d| d.start_ms);
    let duration_ms = dialogues.iter().map(|d| d.end_ms).max().unwrap_or(0);
    let start_index = dialogues.iter().map(|d| d.start_ms).collect();

    Ok(Subtitle {
        dialogues,
        duration_ms,
        start_index,
    })
}

fn build_dialogue(
    format_fields: &[String],
    parts: &[String],
    time_re: &Regex,
    override_tag_re: &Regex,
    out: &mut Vec<Dialogue>,
) {
    let mut start_ms = 0u32;
    let mut end_ms = 0u32;
    let mut style = String::new();
    let mut name = String::new();
    let mut text_raw = String::new();

    for (i, field) in format_fields.iter().enumerate() {
        let val = parts.get(i).map(|s| s.trim()).unwrap_or("");
        match field.to_ascii_lowercase().as_str() {
            "start" => start_ms = parse_time_ms(val, time_re).unwrap_or(0),
            "end" => end_ms = parse_time_ms(val, time_re).unwrap_or(0),
            "style" => style = val.to_string(),
            "name" | "actor" => name = val.to_string(),
            "text" => text_raw = val.to_string(),
            _ => {}
        }
    }

    if end_ms <= start_ms {
        return;
    }

    // strip override tags {...}
    let mut text = override_tag_re.replace_all(&text_raw, "").to_string();
    // Replace \N or \n with newline
    text = text.replace("\\N", "\n").replace("\\n", "\n");

    let text_lines = tokenize_text(&text);

    out.push(Dialogue {
        start_ms,
        end_ms,
        style,
        name,
        text_raw,
        text_lines,
    })
}

fn parse_time_ms(s: &str, re: &Regex) -> Option<u32> {
    let caps = re.captures(s.trim())?;
    let h: u32 = caps.name("h")?.as_str().parse().ok()?;
    let m: u32 = caps.name("m")?.as_str().parse().ok()?;
    let sec: u32 = caps.name("s")?.as_str().parse().ok()?;
    let cs: u32 = caps.name("cs")?.as_str().parse().ok()?; // centiseconds
    let total_ms = ((h * 3600 + m * 60 + sec) * 1000) + cs * 10;
    Some(total_ms)
}

fn tokenize_text(s: &str) -> Vec<Vec<Token>> {
    let mut lines: Vec<Vec<Token>> = Vec::new();
    let word_re = Regex::new(r"[A-Za-z]+(?:'[A-Za-z]+)?").unwrap();

    for line in s.split('\n') {
        let mut tokens: Vec<Token> = Vec::new();
        let mut i = 0;
        while i < line.len() {
            if let Some(mat) = word_re.find_at(line, i) {
                // preceding segment
                if mat.start() > i {
                    let before = &line[i..mat.start()];
                    push_non_word_tokens(before, &mut tokens);
                }
                tokens.push(Token { kind: TokenKind::Word, text: mat.as_str().to_string() });
                i = mat.end();
            } else {
                let rest = &line[i..];
                push_non_word_tokens(rest, &mut tokens);
                break;
            }
        }
        lines.push(tokens);
    }
    lines
}

fn push_non_word_tokens(s: &str, out: &mut Vec<Token>) {
    for ch in s.chars() {
        if ch.is_whitespace() {
            out.push(Token { kind: TokenKind::Space, text: ch.to_string() });
        } else {
            out.push(Token { kind: TokenKind::Punct, text: ch.to_string() });
        }
    }
}
