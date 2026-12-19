use std::collections::HashMap;

pub const DAV_NAMESPACE: &str = "DAV:";

pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyName {
    pub namespace: String,
    pub local_name: String,
}

struct Tag<'a> {
    name: &'a str,
    attributes: &'a str,
    is_closing: bool,
    is_self_closing: bool,
}

fn tags(xml: &str) -> Vec<Tag<'_>> {
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        let Some(length) = rest[start..].find('>') else {
            break;
        };
        let inner = &rest[start + 1..start + length];
        rest = &rest[start + length + 1..];
        if inner.starts_with('?') || inner.starts_with('!') {
            continue;
        }
        let is_closing = inner.starts_with('/');
        let is_self_closing = inner.ends_with('/');
        let body = inner.trim_start_matches('/').trim_end_matches('/');
        let (name, attributes) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
        found.push(Tag {
            name,
            attributes,
            is_closing,
            is_self_closing,
        });
    }
    found
}

fn namespace_declarations(found: &[Tag<'_>]) -> HashMap<String, String> {
    let mut declarations = HashMap::new();
    for tag in found {
        let mut rest = tag.attributes;
        while let Some(position) = rest.find("xmlns") {
            rest = &rest[position + "xmlns".len()..];
            let Some(prefix_end) = rest.find('=') else {
                break;
            };
            let prefix = rest[..prefix_end].trim().trim_start_matches(':').to_string();
            let after_equals = rest[prefix_end + 1..].trim_start();
            let Some(quote) = after_equals.chars().next().filter(|character| *character == '"' || *character == '\'') else {
                continue;
            };
            let value_and_rest = &after_equals[1..];
            let Some(value_end) = value_and_rest.find(quote) else {
                break;
            };
            declarations.entry(prefix).or_insert_with(|| value_and_rest[..value_end].to_string());
            rest = &value_and_rest[value_end..];
        }
    }
    declarations
}

fn local_part(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

pub fn requested_properties(xml: &str) -> Vec<PropertyName> {
    let found = tags(xml);
    let declarations = namespace_declarations(&found);
    let mut properties = Vec::new();
    let mut prop_depth = 0usize;
    let mut depth_inside_prop = 0usize;
    for tag in &found {
        let is_prop = local_part(tag.name) == "prop";
        if is_prop && !tag.is_self_closing {
            if tag.is_closing {
                prop_depth = prop_depth.saturating_sub(1);
            } else {
                prop_depth += 1;
                depth_inside_prop = 0;
            }
            continue;
        }
        if prop_depth == 0 {
            continue;
        }
        if tag.is_closing {
            depth_inside_prop = depth_inside_prop.saturating_sub(1);
            continue;
        }
        if depth_inside_prop == 0 {
            let prefix = tag.name.split_once(':').map(|(prefix, _)| prefix).unwrap_or("");
            properties.push(PropertyName {
                namespace: declarations.get(prefix).cloned().unwrap_or_default(),
                local_name: local_part(tag.name).to_string(),
            });
        }
        if !tag.is_self_closing {
            depth_inside_prop += 1;
        }
    }
    properties
}

pub fn property_element(property: &PropertyName) -> String {
    format!(
        "<{} xmlns=\"{}\"/>",
        escape(&property.local_name),
        escape(&property.namespace)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped() {
        assert_eq!(escape("a < b & \"c\""), "a &lt; b &amp; &quot;c&quot;");
    }

    #[test]
    fn proppatch_properties_are_found_with_namespaces() {
        let body = r#"<?xml version="1.0"?>
<D:propertyupdate xmlns:D="DAV:" xmlns:Z="urn:schemas-microsoft-com:">
  <D:set><D:prop>
    <Z:Win32LastModifiedTime>Mon, 01 Jan 2024 00:00:00 GMT</Z:Win32LastModifiedTime>
    <Z:Win32FileAttributes>00000020</Z:Win32FileAttributes>
  </D:prop></D:set>
</D:propertyupdate>"#;
        let properties = requested_properties(body);
        assert_eq!(properties.len(), 2);
        assert_eq!(properties[0].namespace, "urn:schemas-microsoft-com:");
        assert_eq!(properties[0].local_name, "Win32LastModifiedTime");
        assert_eq!(properties[1].local_name, "Win32FileAttributes");
    }
}
