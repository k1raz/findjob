pub struct JobApplicationParams<'a> {
    pub vacancy_title: &'a str,
    pub my_name: &'a str,
    pub my_linkedin: &'a str,
}

impl<'a> JobApplicationParams<'a> {
    pub fn to_hashmap(&self) -> std::collections::HashMap<&'static str, &'a str> {
        let mut params = std::collections::HashMap::new();
        params.insert("vacancy_title", self.vacancy_title);
        params.insert("my_name", self.my_name);
        params.insert("my_linkedin", self.my_linkedin);
        params
    }
}

use crate::domain::notifications::EmailTemplate;

pub fn job_application_en_template() -> EmailTemplate {
    EmailTemplate {
        subject: "Application for {{vacancy_title}} - {{my_name}}".to_string(),
        body_html: r#"
<!DOCTYPE html>
<html>
<head>
    <style>
        body { font-family: Arial, sans-serif; line-height: 1.6; color: #333; max-width: 650px; }
        .highlight { color: #2c3e50; font-weight: bold; }
    </style>
</head>
<body>
    <p>Dear Hiring Team,</p>
   
    <p>I am writing to express my strong interest in the <strong>{{vacancy_title}}</strong> position. As a Backend Engineer specializing in <strong>Rust</strong> and distributed systems, I have a proven track record of building high-performance, scalable services that handle significant load.</p>

    <p>In my recent roles, I have focused on performance-critical architectures, including:</p>
    <ul>
        <li>Developing services handling up to <span class="highlight">1,500 RPS</span> with p99 latencies under 430ms.</li>
        <li>Architecting event-driven systems using <span class="highlight">Kafka, Redis, and gRPC</span>.</li>
        <li>Optimizing complex data workflows with <span class="highlight">PostgreSQL, Clickhouse, and Axum/Tokio</span>.</li>
        <li>Managing infrastructure with <span class="highlight">Kubernetes</span> and ensuring observability via Prometheus/Grafana.</li>
    </ul>

    <p>I have been following your company for some time and have a strong appreciation for your technical direction and mission. I am confident that my experience in performance optimization and building reliable distributed systems would be a valuable asset to your engineering team.</p>

    <p>I have attached my resume for your consideration. You can find more details about my professional experience on my <a href="{{my_linkedin}}">LinkedIn profile</a>. I would welcome the opportunity to discuss how my background can contribute to your continued success.</p>

    <p>Best regards,<br>
    <strong>{{my_name}}</strong><br>
    <a href="{{my_linkedin}}">LinkedIn</a></p>
</body>
</html>
"#.trim().to_string(),
        attachments: vec!["./resume.pdf".to_string()],
    }
}
