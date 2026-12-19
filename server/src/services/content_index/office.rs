use std::io::{Cursor, Read};

use anyhow::Context;
use zip::ZipArchive;

const MAX_XML_BYTES: u64 = 16 * 1024 * 1024;
const MAX_SLIDES: usize = 500;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

fn open(bytes: &[u8]) -> anyhow::Result<Archive<'_>> {
    ZipArchive::new(Cursor::new(bytes)).context("not a valid zip file")
}

fn read_entry(archive: &mut Archive<'_>, name: &str) -> Option<String> {
    let entry = archive.by_name(name).ok()?;
    let mut xml = String::new();
    entry.take(MAX_XML_BYTES).read_to_string(&mut xml).ok()?;
    Some(xml)
}

fn decode_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = entity.strip_prefix('#')?;
            let code = match number.strip_prefix('x').or_else(|| number.strip_prefix('X')) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

fn push_decoded(output: &mut String, text: &str) {
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        output.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find(';').and_then(|end| decode_entity(&after[..end]).map(|character| (end, character))) {
            Some((end, character)) => {
                output.push(character);
                rest = &after[end + 1..];
            }
            None => {
                output.push('&');
                rest = after;
            }
        }
    }
    output.push_str(rest);
}

const SPACE_ELEMENTS: &[&str] = &["w:tab", "text:s", "text:tab", "a:br", "w:br", "text:line-break"];

pub fn xml_text(xml: &str, text_elements: &[&str], break_elements: &[&str]) -> String {
    let mut output = String::new();
    let mut open_text_elements = 0usize;
    let mut rest = xml;

    while let Some(start) = rest.find('<') {
        if text_elements.is_empty() || open_text_elements > 0 {
            push_decoded(&mut output, &rest[..start]);
        }
        let Some(length) = rest[start..].find('>') else {
            break;
        };
        let tag = &rest[start + 1..start + length];
        rest = &rest[start + length + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }

        let is_closing = tag.starts_with('/');
        let is_self_closing = tag.ends_with('/');
        let name = tag
            .trim_start_matches('/')
            .split(|character: char| character.is_whitespace() || character == '/')
            .next()
            .unwrap_or_default();

        if text_elements.contains(&name) && !is_self_closing {
            if is_closing {
                open_text_elements = open_text_elements.saturating_sub(1);
            } else {
                open_text_elements += 1;
            }
        }
        if is_closing && break_elements.contains(&name) {
            output.push('\n');
        } else if !is_closing && SPACE_ELEMENTS.contains(&name) {
            output.push(' ');
        }
    }
    output
}

pub fn word_text(bytes: &[u8]) -> anyhow::Result<String> {
    let mut archive = open(bytes)?;
    let xml = read_entry(&mut archive, "word/document.xml").context("no document body found")?;
    Ok(xml_text(&xml, &["w:t"], &["w:p"]))
}

pub fn spreadsheet_text(bytes: &[u8]) -> anyhow::Result<String> {
    let mut archive = open(bytes)?;
    let xml = read_entry(&mut archive, "xl/sharedStrings.xml").unwrap_or_default();
    Ok(xml_text(&xml, &["t"], &["si"]))
}

fn slide_number(name: &str) -> Option<u32> {
    name.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()
}

pub fn presentation_text(bytes: &[u8]) -> anyhow::Result<String> {
    let mut archive = open(bytes)?;
    let mut slides: Vec<(u32, String)> = archive
        .file_names()
        .filter_map(|name| slide_number(name).map(|number| (number, name.to_string())))
        .collect();
    slides.sort();

    let mut output = String::new();
    for (_, name) in slides.into_iter().take(MAX_SLIDES) {
        if let Some(xml) = read_entry(&mut archive, &name) {
            output.push_str(&xml_text(&xml, &["a:t"], &["a:p"]));
            output.push('\n');
        }
    }
    Ok(output)
}

pub fn open_document_text(bytes: &[u8]) -> anyhow::Result<String> {
    let mut archive = open(bytes)?;
    let xml = read_entry(&mut archive, "content.xml").context("no content found")?;
    Ok(xml_text(&xml, &[], &["text:p", "text:h"]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_text_keeps_only_text_runs() {
        let xml = r#"<?xml version="1.0"?><w:document><w:body><w:p><w:r><w:t>Hello</w:t></w:r><w:r><w:t xml:space="preserve"> world</w:t></w:r></w:p><w:p><w:r><w:instrText>PAGE</w:instrText><w:t>Tom &amp; Jerry</w:t></w:r></w:p></w:body></w:document>"#;
        assert_eq!(xml_text(xml, &["w:t"], &["w:p"]), "Hello world\nTom & Jerry\n");
    }

    #[test]
    fn open_document_text_takes_all_text() {
        let xml = "<office:text><text:h>Title</text:h><text:p>One<text:s/>two &#233;</text:p></office:text>";
        assert_eq!(xml_text(xml, &[], &["text:p", "text:h"]), "Title\nOne two \u{e9}\n");
    }

    #[test]
    fn unknown_entities_are_kept() {
        let mut output = String::new();
        push_decoded(&mut output, "a &bogus; b &lt; c & d");
        assert_eq!(output, "a &bogus; b < c & d");
    }

    #[test]
    fn slides_are_found_by_number() {
        assert_eq!(slide_number("ppt/slides/slide12.xml"), Some(12));
        assert_eq!(slide_number("ppt/slides/_rels/slide1.xml.rels"), None);
    }
}
