use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use time::OffsetDateTime;
use time::format_description::well_known::{Rfc2822, Rfc3339};

use crate::models::node::Node;
use crate::webdav::xml::{DAV_NAMESPACE, PropertyName, escape, property_element};

pub const DAV_PREFIX: &str = "/dav";
const SEGMENT_CHARACTERS: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');
const XML_HEADER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n";
pub const LOCK_TIMEOUT_SECONDS: u32 = 3600;

pub struct Resource {
    pub href: String,
    pub display_name: String,
    pub is_collection: bool,
    pub size_bytes: i64,
    pub mime: Option<String>,
    pub etag: Option<String>,
    pub created_at: i64,
    pub modified_at: i64,
}

pub fn href_for(segments: &[String], is_collection: bool) -> String {
    let mut href = String::from(DAV_PREFIX);
    for segment in segments {
        href.push('/');
        href.extend(utf8_percent_encode(segment, SEGMENT_CHARACTERS));
    }
    if is_collection || segments.is_empty() {
        href.push('/');
    }
    href
}

impl Resource {
    pub fn root(now: i64) -> Self {
        Self {
            href: href_for(&[], true),
            display_name: String::new(),
            is_collection: true,
            size_bytes: 0,
            mime: None,
            etag: None,
            created_at: now,
            modified_at: now,
        }
    }

    pub fn for_node(parent_segments: &[String], node: &Node) -> Self {
        let mut segments = parent_segments.to_vec();
        segments.push(node.name.clone());
        Self {
            href: href_for(&segments, node.is_folder()),
            display_name: node.name.clone(),
            is_collection: node.is_folder(),
            size_bytes: node.size_bytes,
            mime: node.mime.clone(),
            etag: node.current_version_id.clone(),
            created_at: node.created_at,
            modified_at: node.updated_at,
        }
    }
}

fn http_date(unix_seconds: i64) -> String {
    OffsetDateTime::from_unix_timestamp(unix_seconds)
        .ok()
        .and_then(|date| date.format(&Rfc2822).ok())
        .map(|date| date.replace("+0000", "GMT"))
        .unwrap_or_default()
}

fn iso_date(unix_seconds: i64) -> String {
    OffsetDateTime::from_unix_timestamp(unix_seconds)
        .ok()
        .and_then(|date| date.format(&Rfc3339).ok())
        .unwrap_or_default()
}

fn resource_xml(resource: &Resource) -> String {
    let mut properties = format!(
        "<D:displayname>{}</D:displayname><D:getlastmodified>{}</D:getlastmodified><D:creationdate>{}</D:creationdate>\
         <D:supportedlock><D:lockentry><D:lockscope><D:exclusive/></D:lockscope><D:locktype><D:write/></D:locktype></D:lockentry></D:supportedlock>",
        escape(&resource.display_name),
        http_date(resource.modified_at),
        iso_date(resource.created_at),
    );
    if resource.is_collection {
        properties.push_str("<D:resourcetype><D:collection/></D:resourcetype>");
    } else {
        properties.push_str(&format!(
            "<D:resourcetype/><D:getcontentlength>{}</D:getcontentlength><D:getcontenttype>{}</D:getcontenttype>",
            resource.size_bytes.max(0),
            escape(resource.mime.as_deref().unwrap_or("application/octet-stream")),
        ));
    }
    if let Some(etag) = &resource.etag {
        properties.push_str(&format!("<D:getetag>\"{}\"</D:getetag>", escape(etag)));
    }
    format!(
        "<D:response><D:href>{}</D:href><D:propstat><D:prop>{properties}</D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>",
        escape(&resource.href)
    )
}

pub fn multistatus(resources: &[Resource]) -> String {
    let mut body = format!("{XML_HEADER}<D:multistatus xmlns:D=\"{DAV_NAMESPACE}\">");
    for resource in resources {
        body.push_str(&resource_xml(resource));
    }
    body.push_str("</D:multistatus>");
    body
}

pub fn proppatch(href: &str, properties: &[PropertyName]) -> String {
    let elements: String = properties.iter().map(property_element).collect();
    format!(
        "{XML_HEADER}<D:multistatus xmlns:D=\"{DAV_NAMESPACE}\"><D:response><D:href>{}</D:href>\
         <D:propstat><D:prop>{elements}</D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response></D:multistatus>",
        escape(href)
    )
}

pub fn lock_discovery(href: &str, token: &str) -> String {
    format!(
        "{XML_HEADER}<D:prop xmlns:D=\"{DAV_NAMESPACE}\"><D:lockdiscovery><D:activelock>\
         <D:locktype><D:write/></D:locktype><D:lockscope><D:exclusive/></D:lockscope><D:depth>infinity</D:depth>\
         <D:timeout>Second-{LOCK_TIMEOUT_SECONDS}</D:timeout><D:locktoken><D:href>{}</D:href></D:locktoken>\
         <D:lockroot><D:href>{}</D:href></D:lockroot></D:activelock></D:lockdiscovery></D:prop>",
        escape(token),
        escape(href)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hrefs_are_encoded_per_segment() {
        let segments = vec!["My Docs".to_string(), "r\u{e9}sum\u{e9} #1.txt".to_string()];
        assert_eq!(href_for(&segments, false), "/dav/My%20Docs/r%C3%A9sum%C3%A9%20%231.txt");
        assert_eq!(href_for(&segments[..1], true), "/dav/My%20Docs/");
        assert_eq!(href_for(&[], true), "/dav/");
    }

    #[test]
    fn dates_use_http_format() {
        assert_eq!(http_date(0), "Thu, 01 Jan 1970 00:00:00 GMT");
        assert_eq!(iso_date(0), "1970-01-01T00:00:00Z");
    }
}
