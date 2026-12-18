use lettre::{Address, message::Mailbox};

use super::{TwoFactorChange, invitation, password_changed, password_reset, two_factor_changed};

fn recipient(name: Option<&str>) -> Mailbox {
    Mailbox::new(
        name.map(str::to_owned),
        "jane@example.com".parse::<Address>().unwrap(),
    )
}

const LINK: &str = "http://app.test/activate#token=abc123";

#[test]
fn invitation_has_html_and_text_with_link_expiry_and_name() {
    let email = invitation(recipient(Some("Jane")), LINK, 72).unwrap();
    assert_eq!(email.subject, "You have been invited to Lava Up");
    for part in [&email.html, &email.text] {
        assert!(part.contains(LINK), "{part}");
        assert!(part.contains("72 hours"), "{part}");
        assert!(part.contains("Hello Jane,"), "{part}");
    }
    assert!(
        email.html.starts_with("<!doctype html>"),
        "MJML rendered to HTML"
    );
    assert!(!email.html.contains("<mj-"), "no MJML tags left");
}

#[test]
fn password_emails_render_without_a_name() {
    let reset = password_reset(recipient(None), LINK, 30).unwrap();
    assert!(reset.text.contains("30 minutes") && reset.html.contains(LINK));
    assert!(reset.text.starts_with("Hello,"));

    let changed = password_changed(recipient(None)).unwrap();
    assert!(changed.html.contains("password was just changed"));
    assert!(changed.text.contains("other sessions were signed out"));
}

#[test]
fn user_supplied_values_are_escaped_in_html() {
    let email = invitation(recipient(Some("<script>alert(1)</script>")), LINK, 72).unwrap();
    assert!(!email.html.contains("<script>"), "{}", email.html);
    assert!(
        email
            .html
            .contains("Hello &#60;script&#62;alert(1)&#60;/script&#62;,")
    );
}

#[test]
fn two_factor_emails_say_what_changed() {
    let reset = two_factor_changed(recipient(Some("Jane")), TwoFactorChange::ResetByAdmin).unwrap();
    assert_eq!(
        reset.subject,
        "Lava Up two-factor authentication reset by an administrator"
    );
    for part in [&reset.html, &reset.text] {
        assert!(part.contains("was reset by an administrator"), "{part}");
    }
    let enabled = two_factor_changed(recipient(None), TwoFactorChange::Enabled).unwrap();
    assert!(enabled.text.contains("was turned on"));
}
