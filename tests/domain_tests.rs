use job_invite_tool::domain::notifications::EmailTemplate;
use std::collections::HashMap;

#[test]
fn test_email_template_render() {
    let template = EmailTemplate {
        subject: "Hello {{name}}".to_string(),
        body_html: "<p>Welcome to {{company}}!</p>".to_string(),
        attachments: vec![],
    };

    let mut params = HashMap::new();
    params.insert("name", "John");
    params.insert("company", "RustCorp");

    let message = template.render(&params);

    assert_eq!(message.subject, "Hello John");
    assert_eq!(message.body, "<p>Welcome to RustCorp!</p>");
}
