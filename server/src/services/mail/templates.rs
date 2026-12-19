use askama::Template;
use serde::Serialize;

use crate::models::color::hex_for;
use crate::models::settings::ServerSettings;

const WARNING_BAR_COLOR: &str = "#dc2626";
const FULL_PERCENT: u8 = 100;

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct RenderedMail {
    pub subject: String,
    pub text: String,
    pub html: String,
}

pub struct Branding {
    pub site_name: String,
    pub accent: &'static str,
}

impl Branding {
    pub fn from_settings(settings: &ServerSettings) -> Self {
        Self {
            site_name: settings.site_name.clone(),
            accent: hex_for(&settings.brand_color),
        }
    }

    fn footer(&self) -> String {
        format!("Sent by {}. This is an automatic email, replies are not read.", self.site_name)
    }
}

#[derive(Template)]
#[template(path = "email/password_reset.html")]
struct PasswordResetEmail<'a> {
    subject: &'a str,
    preheader: &'a str,
    site_name: &'a str,
    accent: &'a str,
    footer: &'a str,
    intro: &'a str,
    action_url: &'a str,
}

#[derive(Template)]
#[template(path = "email/invite.html")]
struct InviteEmail<'a> {
    subject: &'a str,
    preheader: &'a str,
    site_name: &'a str,
    accent: &'a str,
    footer: &'a str,
    heading: &'a str,
    intro: &'a str,
    expiry_note: &'a str,
    action_url: &'a str,
}

#[derive(Template)]
#[template(path = "email/quota_warning.html")]
struct QuotaWarningEmail<'a> {
    subject: &'a str,
    preheader: &'a str,
    site_name: &'a str,
    accent: &'a str,
    footer: &'a str,
    heading: &'a str,
    intro: &'a str,
    usage_line: &'a str,
    used_percent: u8,
    bar_color: &'a str,
    action_url: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "email/notification.html")]
struct NotificationEmail<'a> {
    subject: &'a str,
    preheader: &'a str,
    site_name: &'a str,
    accent: &'a str,
    footer: &'a str,
    heading: &'a str,
    body: &'a str,
    action_url: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "email/test.html")]
struct TestEmail<'a> {
    subject: &'a str,
    preheader: &'a str,
    site_name: &'a str,
    accent: &'a str,
    footer: &'a str,
    intro: &'a str,
}

fn text_version(lines: &[&str], action: Option<(&str, &str)>, footer: &str) -> String {
    let mut text = lines.iter().filter(|line| !line.is_empty()).copied().collect::<Vec<_>>().join("\n\n");
    if let Some((label, url)) = action {
        text.push_str(&format!("\n\n{label}:\n{url}"));
    }
    text.push_str(&format!("\n\n-- \n{footer}\n"));
    text
}

pub fn password_reset(branding: &Branding, email: &str, action_url: &str) -> anyhow::Result<RenderedMail> {
    let subject = format!("Reset your {} password", branding.site_name);
    let intro = format!("Someone asked to reset the password for {email} on {}.", branding.site_name);
    let note = "This link works once and expires in one hour. If you did not ask for it, ignore this email.";
    let footer = branding.footer();
    let html = PasswordResetEmail {
        subject: &subject,
        preheader: "Use this link to choose a new password",
        site_name: &branding.site_name,
        accent: branding.accent,
        footer: &footer,
        intro: &intro,
        action_url,
    }
    .render()?;
    let text = text_version(&["Reset your password", &intro, note], Some(("Choose a new password", action_url)), &footer);
    Ok(RenderedMail { subject, text, html })
}

pub fn invite(branding: &Branding, inviter: &str, action_url: &str, valid_days: i64) -> anyhow::Result<RenderedMail> {
    let subject = format!("{inviter} invited you to {}", branding.site_name);
    let heading = format!("You are invited to {}", branding.site_name);
    let intro = format!("{inviter} invited you to create an account on {}.", branding.site_name);
    let expiry_note = format!("This invite works once and expires in {valid_days} days.");
    let footer = branding.footer();
    let html = InviteEmail {
        subject: &subject,
        preheader: &intro,
        site_name: &branding.site_name,
        accent: branding.accent,
        footer: &footer,
        heading: &heading,
        intro: &intro,
        expiry_note: &expiry_note,
        action_url,
    }
    .render()?;
    let text = text_version(&[&heading, &intro, &expiry_note], Some(("Create your account", action_url)), &footer);
    Ok(RenderedMail { subject, text, html })
}

pub fn quota_warning(
    branding: &Branding,
    level: i64,
    used_text: &str,
    quota_text: &str,
    used_percent: u8,
    action_url: Option<&str>,
) -> anyhow::Result<RenderedMail> {
    let subject = format!("You have used {level}% of your storage on {}", branding.site_name);
    let heading = format!("Your storage is {level}% full");
    let intro = format!("You are using {used_text} of your {quota_text} on {}.", branding.site_name);
    let usage_line = format!("{used_text} of {quota_text}");
    let footer = branding.footer();
    let used_percent = used_percent.min(FULL_PERCENT);
    let bar_color = if level >= 95 { WARNING_BAR_COLOR } else { branding.accent };
    let html = QuotaWarningEmail {
        subject: &subject,
        preheader: &intro,
        site_name: &branding.site_name,
        accent: branding.accent,
        footer: &footer,
        heading: &heading,
        intro: &intro,
        usage_line: &usage_line,
        used_percent,
        bar_color,
        action_url,
    }
    .render()?;
    let advice = "When your storage is full you cannot upload more. Emptying the trash or removing old versions frees space.";
    let text = text_version(&[&heading, &intro, advice], action_url.map(|url| ("See what uses space", url)), &footer);
    Ok(RenderedMail { subject, text, html })
}

pub fn notification(branding: &Branding, title: &str, body: &str, action_url: Option<&str>) -> anyhow::Result<RenderedMail> {
    let footer = format!("{} You can turn these emails off in your settings.", branding.footer());
    let html = NotificationEmail {
        subject: title,
        preheader: if body.is_empty() { title } else { body },
        site_name: &branding.site_name,
        accent: branding.accent,
        footer: &footer,
        heading: title,
        body,
        action_url,
    }
    .render()?;
    let text = text_version(&[title, body], action_url.map(|url| ("Open", url)), &footer);
    Ok(RenderedMail {
        subject: title.to_string(),
        text,
        html,
    })
}

pub fn test_message(branding: &Branding, sender_name: &str) -> anyhow::Result<RenderedMail> {
    let subject = format!("Test email from {}", branding.site_name);
    let intro = format!(
        "{sender_name} sent this test from the admin panel. If you can read it, {} can send emails.",
        branding.site_name
    );
    let footer = branding.footer();
    let html = TestEmail {
        subject: &subject,
        preheader: "Email sending works",
        site_name: &branding.site_name,
        accent: branding.accent,
        footer: &footer,
        intro: &intro,
    }
    .render()?;
    let text = text_version(&["Email works", &intro], None, &footer);
    Ok(RenderedMail { subject, text, html })
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MailPreview {
    pub kind: &'static str,
    pub label: &'static str,
    pub mail: RenderedMail,
}

pub fn previews(branding: &Branding, admin_name: &str, public_url: &str) -> anyhow::Result<Vec<MailPreview>> {
    let base = public_url.trim_end_matches('/');
    Ok(vec![
        MailPreview {
            kind: "password_reset",
            label: "Password reset",
            mail: password_reset(branding, "ann@example.com", &format!("{base}/reset-password#sample"))?,
        },
        MailPreview {
            kind: "invite",
            label: "Invite",
            mail: invite(branding, admin_name, &format!("{base}/invite#sample"), 7)?,
        },
        MailPreview {
            kind: "quota_warning",
            label: "Quota warning",
            mail: quota_warning(branding, 80, "8.1 GB", "10 GB", 81, Some(&format!("{base}/settings?section=storage")))?,
        },
        MailPreview {
            kind: "notification",
            label: "Notification",
            mail: notification(
                branding,
                &format!("{admin_name} shared \"Holiday photos\" with you"),
                "",
                Some(&format!("{base}/shared")),
            )?,
        },
        MailPreview {
            kind: "test",
            label: "Test email",
            mail: test_message(branding, admin_name)?,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn branding() -> Branding {
        Branding {
            site_name: "Family <Drive>".to_string(),
            accent: "#0d9488",
        }
    }

    #[test]
    fn templates_escape_values_and_use_the_brand_color() {
        let mail = password_reset(&branding(), "a&b@example.com", "https://drive.example/reset#token").unwrap();
        assert!(!mail.html.contains("Family <Drive>"));
        assert!(mail.html.contains("Family &#60;Drive&#62;"));
        assert!(!mail.html.contains("a&b@example.com"));
        assert!(mail.html.contains("a&#38;b@example.com"));
        assert!(mail.html.contains("#0d9488"));
        assert!(mail.text.contains("a&b@example.com"));
        assert!(mail.text.contains("https://drive.example/reset#token"));
    }

    #[test]
    fn every_preview_renders() {
        let previews = previews(&branding(), "Ann", "https://drive.example").unwrap();
        assert_eq!(previews.len(), 5);
        assert!(previews.iter().all(|preview| preview.mail.html.contains("<!DOCTYPE html>")));
    }
}
