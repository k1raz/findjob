# job-invite-tool

Backend-first tool for collecting job vacancies from multiple sources, filtering them by role,
storing results, and exposing them through an HTTP API with a small Dioxus frontend.

## Stack

- Rust 2024
- Actix Web for the API layer
- Tokio for async execution
- PostgreSQL and Redis repositories
- Hyper-based HTTP clients with proxy support
- PyO3 for embedded Python parser execution
- Dioxus frontend

## Architecture Notes

The project keeps parsing logic behind the `VacancyProvider` boundary. Rust-native parsers and
Python-backed parsers expose the same domain-facing contract, so application services do not need
to know whether a source is parsed through Rust HTTP calls or through an embedded Python module.

### Ashby GraphQL Hack

Ashby job boards are queried through their non-public GraphQL endpoint:

`/api/non-user-graphql?op=ApiJobBoardWithTeams`

This is intentionally treated as a feature of the parser layer, not as a temporary workaround.
It avoids browser automation, keeps the parser deterministic, and lets the system fetch structured
job posting data directly from the same API the public job board uses.

The responsibility for this hack is isolated in the Ashby parser client. If Ashby changes the
endpoint, query shape, or response format, the blast radius should stay inside the infrastructure
parser module.

### PyO3 as a Feature

PyO3 is used deliberately to run selected Python parsers inside the Rust application process.
This allows the project to reuse Python scraping/parsing code where Python libraries or existing
scripts are more practical, while still keeping the main application, domain model, API, storage,
and orchestration in Rust.

The Python bridge is isolated in `PythonParser` and still implements the same `VacancyProvider`
interface as native Rust parsers. Python parser output is normalized into the Rust `Vacancy` domain
model before it crosses into application services.

## Boundaries

- Domain types define vacancy/profile/auth concepts.
- Application services coordinate parsing, persistence, and notifications.
- Infrastructure owns HTTP clients, parser implementations, Python execution, storage, and email.
- Presentation owns API handlers, routes, middleware, and OpenAPI exposure.

Parser-specific hacks should stay in infrastructure. Application and domain layers should only
depend on stable interfaces and normalized domain data.
