use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};

const CACHE_LIFETIME: Duration = Duration::from_secs(60 * 60);
const FETCH_TIMEOUT: Duration = Duration::from_secs(10);
const DISCOVERY_PATH: &str = "/hosting/discovery";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorAction {
    pub extension: String,
    pub name: String,
    pub url_template: String,
}

struct CachedDiscovery {
    server_url: String,
    fetched_at: Instant,
    actions: Arc<Vec<EditorAction>>,
}

static CACHE: LazyLock<Mutex<Option<CachedDiscovery>>> = LazyLock::new(|| Mutex::new(None));

fn attribute(attributes: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = attributes.find(&needle)? + needle.len();
    let end = attributes[start..].find('"')? + start;
    Some(
        attributes[start..end]
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
    )
}

pub fn parse(xml: &str) -> Vec<EditorAction> {
    let mut actions = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<action ") {
        let after = &rest[start + "<action ".len()..];
        let Some(end) = after.find('>') else {
            break;
        };
        let attributes = &after[..end];
        rest = &after[end..];
        if let (Some(extension), Some(name), Some(url_template)) =
            (attribute(attributes, "ext"), attribute(attributes, "name"), attribute(attributes, "urlsrc"))
        {
            if !extension.is_empty() {
                actions.push(EditorAction {
                    extension: extension.to_lowercase(),
                    name,
                    url_template,
                });
            }
        }
    }
    actions
}

pub async fn fetch(server_url: &str) -> anyhow::Result<Vec<EditorAction>> {
    let address = format!("{}{DISCOVERY_PATH}", server_url.trim_end_matches('/'));
    let client = reqwest::Client::builder().timeout(FETCH_TIMEOUT).build()?;
    let response = client.get(&address).send().await.with_context(|| format!("could not reach {address}"))?;
    if !response.status().is_success() {
        bail!("{address} answered {}", response.status());
    }
    let actions = parse(&response.text().await?);
    if actions.is_empty() {
        bail!("{address} lists no editors");
    }
    Ok(actions)
}

pub async fn actions(server_url: &str) -> anyhow::Result<Arc<Vec<EditorAction>>> {
    if let Some(cached) = CACHE.lock().expect("discovery lock poisoned").as_ref() {
        if cached.server_url == server_url && cached.fetched_at.elapsed() < CACHE_LIFETIME {
            return Ok(Arc::clone(&cached.actions));
        }
    }
    let actions = Arc::new(fetch(server_url).await?);
    *CACHE.lock().expect("discovery lock poisoned") = Some(CachedDiscovery {
        server_url: server_url.to_string(),
        fetched_at: Instant::now(),
        actions: Arc::clone(&actions),
    });
    Ok(actions)
}

pub fn pick<'a>(actions: &'a [EditorAction], extension: &str, wants_edit: bool) -> Option<&'a EditorAction> {
    let extension = extension.to_lowercase();
    let for_extension = || actions.iter().filter(|action| action.extension == extension);
    let preferred = if wants_edit { "edit" } else { "view" };
    for_extension()
        .find(|action| action.name == preferred)
        .or_else(|| for_extension().find(|action| action.name == "view"))
        .or_else(|| for_extension().find(|action| action.name == "edit"))
}

fn strip_placeholders(template: &str) -> String {
    let mut output = String::with_capacity(template.len());
    let mut depth = 0usize;
    for character in template.chars() {
        match character {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            other if depth == 0 => output.push(other),
            _ => {}
        }
    }
    output
}

pub fn editor_url(action: &EditorAction, wopi_source: &str) -> String {
    let base = strip_placeholders(&action.url_template);
    let separator = if base.ends_with('?') || base.ends_with('&') {
        ""
    } else if base.contains('?') {
        "&"
    } else {
        "?"
    };
    let encoded: String = percent_encoding::utf8_percent_encode(wopi_source, percent_encoding::NON_ALPHANUMERIC).to_string();
    format!("{base}{separator}WOPISrc={encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<wopi-discovery><net-zone name="external-http">
<app name="writer"><action default="true" ext="docx" name="edit" urlsrc="https://office.example.com/browser/abc/cool.html?"/>
<action ext="docx" name="view" urlsrc="https://office.example.com/browser/abc/cool.html?&lt;ui=UI_LLCC&amp;&gt;"/></app>
<app name="Capabilities"><action ext="" name="getinfo" urlsrc="https://office.example.com/hosting/capabilities"/></app>
</net-zone></wopi-discovery>"#;

    #[test]
    fn actions_are_read_from_discovery() {
        let actions = parse(SAMPLE);
        assert_eq!(actions.len(), 2);
        assert_eq!(pick(&actions, "DOCX", true).unwrap().name, "edit");
        assert_eq!(pick(&actions, "docx", false).unwrap().name, "view");
        assert!(pick(&actions, "pdf", true).is_none());
    }

    #[test]
    fn placeholders_in_discovery_are_removed() {
        let actions = parse(SAMPLE);
        let view = pick(&actions, "docx", false).unwrap();
        assert_eq!(editor_url(view, "x"), "https://office.example.com/browser/abc/cool.html?WOPISrc=x");
    }

    #[test]
    fn editor_urls_carry_the_file_address() {
        let action = EditorAction {
            extension: "docx".to_string(),
            name: "edit".to_string(),
            url_template: "https://office.example.com/cool.html?<ui=UI_LLCC&>".to_string(),
        };
        assert_eq!(
            editor_url(&action, "https://drive.example.com/wopi/files/f1"),
            "https://office.example.com/cool.html?WOPISrc=https%3A%2F%2Fdrive%2Eexample%2Ecom%2Fwopi%2Ffiles%2Ff1"
        );
    }
}
