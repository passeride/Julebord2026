use axum::{
    extract::{Form, Path, Request, State}, http::{header, HeaderValue, StatusCode},
    middleware::{self, Next}, response::{Html, IntoResponse, Redirect, Response},
    routing::get, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::NaiveDate;
use minijinja::{context, Environment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{sqlite::SqliteConnectOptions, FromRow, SqlitePool};
use std::{collections::HashMap, env, str::FromStr, sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use uuid::Uuid;

#[derive(Clone)]
struct App {
    db: SqlitePool,
    templates: Arc<Environment<'static>>,
    origin: String,
    auth_hash: [u8; 32],
    csrf: String,
}

type Error = (StatusCode, &'static str);
type Result<T> = std::result::Result<T, Error>;
const BAD: Error = (StatusCode::BAD_REQUEST, "Kontroller feltene og prøv igjen.");
const MISSING: Error = (StatusCode::NOT_FOUND, "Fant ikke invitasjonen eller arrangementet.");

fn internal(e: impl std::fmt::Display) -> Error {
    eprintln!("Intern feil: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, "Noe gikk galt. Prøv igjen.")
}

#[derive(Serialize, FromRow)]
struct Event { id: i64, title: String, date: String, program: String, questions: String }
#[derive(Serialize, FromRow)]
struct Invite {
    token: String, event_id: i64, guest: String, availability: Option<String>,
    food: String, answers: String,
}
#[derive(Deserialize)]
struct NewEvent { title: String, date: String, program: String, questions: String, csrf: String }
#[derive(Deserialize)]
struct NewInvite { guest: String, csrf: String }

impl App {
    fn render(&self, name: &str, data: minijinja::Value) -> Result<Html<String>> {
        let template = self.templates.get_template(name).map_err(internal)?;
        Ok(Html(template.render(data).map_err(internal)?))
    }
    fn check_csrf(&self, value: &str) -> Result<()> {
        if value == self.csrf { Ok(()) } else { Err((StatusCode::FORBIDDEN, "Last siden på nytt.")) }
    }
    async fn event(&self, id: i64) -> Result<Event> {
        sqlx::query_as("SELECT * FROM events WHERE id=?").bind(id)
            .fetch_optional(&self.db).await.map_err(internal)?.ok_or(MISSING)
    }
    async fn invitation(&self, token: &str) -> Result<Invite> {
        sqlx::query_as("SELECT * FROM invites WHERE token=?").bind(token)
            .fetch_optional(&self.db).await.map_err(internal)?.ok_or(MISSING)
    }
}

async fn authorize(State(app): State<App>, req: Request, next: Next) -> Response {
    let valid = req.headers().get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok()).and_then(|s| s.strip_prefix("Basic "))
        .and_then(|s| STANDARD.decode(s).ok())
        .is_some_and(|bytes| bool::from(Sha256::digest(bytes)[..].ct_eq(&app.auth_hash)));
    if valid { return next.run(req).await; }
    (StatusCode::UNAUTHORIZED, [(header::WWW_AUTHENTICATE, "Basic realm=\"Julebord\"")],
        "Logg inn for å åpne vertskapets sider.").into_response()
}

async fn dashboard(State(app): State<App>) -> Result<Html<String>> {
    let events: Vec<Event> = sqlx::query_as("SELECT * FROM events ORDER BY date DESC, id DESC")
        .fetch_all(&app.db).await.map_err(internal)?;
    app.render("admin.html", context!(events, csrf => app.csrf))
}

async fn new_event(State(app): State<App>, Form(f): Form<NewEvent>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    let date = NaiveDate::parse_from_str(&f.date, "%Y-%m-%d").map_err(|_| BAD)?;
    let questions: Vec<_> = f.questions.lines().map(str::trim).filter(|s| !s.is_empty()).collect();
    if f.title.trim().is_empty() || f.title.len()>200 || f.program.trim().is_empty()
        || f.program.len()>8000 || questions.len()>5 || questions.iter().any(|q| q.len()>500) {
        return Err(BAD);
    }
    let id = sqlx::query("INSERT INTO events(title,date,program,questions) VALUES(?,?,?,?)")
        .bind(f.title.trim()).bind(date.to_string()).bind(f.program.trim()).bind(questions.join("\n"))
        .execute(&app.db).await.map_err(internal)?.last_insert_rowid();
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

async fn manage(State(app): State<App>, Path(id): Path<i64>) -> Result<Html<String>> {
    let event = app.event(id).await?;
    let invites: Vec<Invite> = sqlx::query_as("SELECT * FROM invites WHERE event_id=? ORDER BY guest, rowid")
        .bind(id).fetch_all(&app.db).await.map_err(internal)?;
    let mut rows = Vec::new();
    for invite in invites {
        let answers: Vec<String> = serde_json::from_str(&invite.answers).map_err(internal)?;
        rows.push(context!(url => format!("{}/i/{}", app.origin, invite.token), invite, answers));
    }
    app.render("manage.html", context!(event, questions => event.questions.lines().collect::<Vec<_>>(), rows, csrf => app.csrf))
}

async fn new_invite(State(app): State<App>, Path(id): Path<i64>, Form(f): Form<NewInvite>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    if f.guest.trim().is_empty() || f.guest.len()>200 { return Err(BAD); }
    app.event(id).await?;
    sqlx::query("INSERT INTO invites(token,event_id,guest) VALUES(?,?,?)")
        .bind(Uuid::new_v4().simple().to_string()).bind(id).bind(f.guest.trim())
        .execute(&app.db).await.map_err(internal)?;
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

async fn guest(State(app): State<App>, Path(token): Path<String>) -> Result<Html<String>> {
    let invite = app.invitation(&token).await?;
    let event = app.event(invite.event_id).await?;
    let answers: Vec<String> = serde_json::from_str(&invite.answers).map_err(internal)?;
    let questions: Vec<_> = event.questions.lines().collect();
    app.render("guest.html", context!(event, invite, questions, answers))
}

async fn respond(State(app): State<App>, Path(token): Path<String>, Form(f): Form<HashMap<String,String>>) -> Result<Redirect> {
    let invite = app.invitation(&token).await?;
    let event = app.event(invite.event_id).await?;
    let choice = f.get("availability").map(String::as_str).ok_or(BAD)?;
    let food = f.get("food").map_or("", |v| v.trim());
    let answers: Vec<_> = event.questions.lines().enumerate()
        .map(|(i, _)| f.get(&format!("q{i}")).map_or("", |s| s.trim())).collect();
    if !matches!(choice, "Ja" | "Nei" | "Usikker") || food.len()>4000 || answers.iter().any(|a| a.len()>4000) {
        return Err(BAD);
    }
    sqlx::query("UPDATE invites SET availability=?,food=?,answers=? WHERE token=?")
        .bind(choice).bind(food).bind(serde_json::to_string(&answers).map_err(internal)?).bind(&token)
        .execute(&app.db).await.map_err(internal)?;
    Ok(Redirect::to(&format!("/i/{token}/program")))
}

async fn program(State(app): State<App>, Path(token): Path<String>) -> Result<Response> {
    let invite = app.invitation(&token).await?;
    if invite.availability.is_none() { return Ok(Redirect::to(&format!("/i/{token}")).into_response()); }
    let event = app.event(invite.event_id).await?;
    Ok(app.render("program.html", context!(event, invite))?.into_response())
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let password = env::var("ADMIN_PASSWORD")?;
    if password.len()<16 { return Err("ADMIN_PASSWORD må ha minst 16 tegn".into()); }
    let public = url::Url::parse(&env::var("PUBLIC_URL")?)?;
    if !matches!(public.scheme(), "https" | "http") || !public.has_host() || public.path()!="/"
        || public.query().is_some() || public.fragment().is_some() || !public.username().is_empty() || public.password().is_some() {
        return Err("PUBLIC_URL må være en HTTP(S)-adresse uten sti".into());
    }
    let options = SqliteConnectOptions::from_str("sqlite:///data/julebord.sqlite")?
        .create_if_missing(true).foreign_keys(true).busy_timeout(Duration::from_secs(5));
    let db = SqlitePool::connect_with(options).await?;
    sqlx::raw_sql(include_str!("schema.sql")).execute(&db).await?;
    let mut templates = Environment::new();
    macro_rules! template { ($name:literal) => { templates.add_template($name, include_str!(concat!("../templates/", $name)))? }; }
    template!("base.html"); template!("admin.html"); template!("manage.html");
    template!("guest.html"); template!("program.html");
    let app = App { db, templates: Arc::new(templates), origin: public.origin().ascii_serialization(),
        auth_hash: Sha256::digest(format!("admin:{password}")).into(), csrf: Uuid::new_v4().to_string() };
    let admin = Router::new().route("/admin", get(dashboard).post(new_event))
        .route("/admin/arrangement/{id}", get(manage).post(new_invite))
        .route_layer(middleware::from_fn_with_state(app.clone(), authorize));
    let router = admin.route("/", get(|| async { Redirect::to("/admin") }))
        .route("/i/{token}", get(guest).post(respond)).route("/i/{token}/program", get(program))
        .route("/stil.css", get(|| async { ([(header::CONTENT_TYPE,"text/css")], include_str!("../assets/style.css")) }))
        .route("/skjema.js", get(|| async { ([(header::CONTENT_TYPE,"text/javascript")], include_str!("../assets/form.js")) }))
        .layer(middleware::map_response(|mut r: Response| async move {
            r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            r.headers_mut().insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
            r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"));
            r
        })).with_state(app);
    axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8080").await?, router).await?;
    Ok(())
}
