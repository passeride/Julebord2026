mod dishes;
mod portraits;
use axum::{
    extract::{Form, Path, Query, Request, State}, http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next}, response::{Html, IntoResponse, Redirect, Response},
    routing::get, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Datelike, NaiveDate};
use minijinja::{context, Environment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{sqlite::SqliteConnectOptions, FromRow, SqlitePool};
use std::{collections::{HashMap, HashSet}, env, str::FromStr, sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use uuid::Uuid;

#[derive(Clone)]
struct App {
    db: SqlitePool,
    templates: Arc<Environment<'static>>,
    origin: String,
    maps_key: Option<String>,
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
struct Event { address: String, id: i64, title: String, date: String, program: String, questions: String }
#[derive(Serialize, FromRow)]
struct Invite {
    token: String, event_id: i64, guest: String, availability: Option<String>,
    food: String, answers: String, answered_date: Option<String>, contribution: Option<String>,
    custom_dish: Option<String>, custom_key: Option<String>,
}
#[derive(Deserialize)]
struct NewEvent { #[serde(default)] address: String, title: String, date: String, program: String, questions: String, csrf: String }
#[derive(Deserialize)]
struct NewInvite { guest: String, csrf: String }

#[derive(Deserialize)]
struct AddressForm { csrf: String, address: String }

fn address(value: &str) -> Result<&str> {
    let value = value.trim();
    if value.chars().count() > 300 { return Err(BAD); }
    Ok(value)
}

fn calendar(value: &str) -> Result<minijinja::Value> {
    const MONTHS: [&str; 12] = ["januar", "februar", "mars", "april", "mai", "juni",
        "juli", "august", "september", "oktober", "november", "desember"];
    const DAYS: [&str; 7] = ["mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag"];
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(internal)?;
    let first = date.with_day(1).ok_or(BAD)?;
    let offset = first.weekday().num_days_from_monday() as usize;
    let mut cells = vec![None; offset];
    cells.extend((1..=31).take_while(|&day| first.with_day(day).is_some()).map(Some));
    cells.resize(cells.len().next_multiple_of(7), None);
    let weeks: Vec<_> = cells.chunks(7).collect();
    let month = format!("{} {}", MONTHS[date.month0() as usize], date.year());
    let day = date.day();
    let label = format!("{} {}. {month}", DAYS[date.weekday().num_days_from_monday() as usize], day);
    Ok(context!(month, day, label, weeks))
}

fn satellite_url(address: &str, key: Option<&str>) -> Option<String> {
    let key = key.filter(|_| !address.is_empty())?;
    let mut url = url::Url::parse("https://maps.googleapis.com/maps/api/staticmap").ok()?;
    url.query_pairs_mut().extend_pairs([("center", address), ("markers", address), ("zoom", "16"),
        ("size", "640x300"), ("scale", "2"), ("maptype", "satellite"), ("key", key)]);
    Some(url.into())
}

async fn update_address(State(app): State<App>, Path(id): Path<i64>, Form(f): Form<AddressForm>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    let result = sqlx::query("UPDATE events SET address=? WHERE id=?")
        .bind(address(&f.address)?).bind(id).execute(&app.db).await.map_err(internal)?;
    if result.rows_affected() == 0 { return Err(MISSING); }
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

impl App {
    fn invite_cookie_name(&self) -> &'static str {
        if self.origin.starts_with("https://") { "__Host-julebord-invite" } else { "julebord-invite" }
    }

    fn invite_cookie(&self, token: Option<&str>, mut response: Response) -> Result<Response> {
        let (value, age) = match token {
            Some(token) if valid_invite_token(token) => (token, 30 * 24 * 60 * 60),
            Some(_) => return Ok(response),
            None => ("", 0),
        };
        let secure = if self.origin.starts_with("https://") { "; Secure" } else { "" };
        let cookie = format!("{}={value}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{secure}", self.invite_cookie_name());
        response.headers_mut().append(header::SET_COOKIE, HeaderValue::from_str(&cookie).map_err(internal)?);
        Ok(response)
    }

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

#[derive(Deserialize)]
struct DishFilter { country: Option<String> }

async fn dish_library(State(app): State<App>, Query(filter): Query<DishFilter>) -> Result<Html<String>> {
    let catalogue = dishes::Catalogue::read().map_err(internal)?;
    let selected = filter.country.as_deref().filter(|value| !value.is_empty());
    let categories: Vec<_> = dishes::CATEGORIES.into_iter().map(|(id, label, icon)| {
        let dishes: Vec<_> = catalogue.in_category(id).filter(|dish| selected.is_none_or(|code| dish.country_code == code)).collect();
        context!(id, label, icon, dishes)
    }).collect();
    app.render("dish-library.html", context!(categories, countries => catalogue.countries(), selected))
}

fn event_values(f: &NewEvent) -> Result<(String, String)> {
    let date = NaiveDate::parse_from_str(&f.date, "%Y-%m-%d").map_err(|_| BAD)?;
    let questions: Vec<_> = f.questions.lines().map(str::trim).filter(|s| !s.is_empty()).collect();
    if f.title.trim().is_empty() || f.title.len()>200 || f.program.trim().is_empty()
        || f.program.len()>8000 || questions.len()>5 || questions.iter().any(|q| q.len()>500) {
        return Err(BAD);
    }
    Ok((date.to_string(), questions.join("\n")))
}

async fn edit_event(State(app): State<App>, Path(id): Path<i64>, Form(f): Form<NewEvent>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    let (date, questions) = event_values(&f)?;
    let updated = sqlx::query("UPDATE events SET title=?, date=?, program=?, address=?, questions=?
        WHERE id=? AND (questions=? OR NOT EXISTS
        (SELECT 1 FROM invites WHERE event_id=events.id AND availability IS NOT NULL))")
        .bind(f.title.trim()).bind(date).bind(f.program.trim()).bind(address(&f.address)?)
        .bind(&questions).bind(id).bind(&questions).execute(&app.db).await.map_err(internal)?;
    if updated.rows_affected() == 0 {
        app.event(id).await?;
        return Err((StatusCode::CONFLICT, "Det er kommet svar. Behold de opprinnelige tilleggsspørsmålene."));
    }
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

#[derive(Deserialize)]
struct DeleteForm { csrf: String, confirm: Option<String> }

impl DeleteForm {
    fn validate(&self, app: &App) -> Result<()> {
        app.check_csrf(&self.csrf)?;
        if self.confirm.as_deref() != Some("ja") { return Err(BAD); }
        Ok(())
    }
}

async fn delete_event(State(app): State<App>, Path(id): Path<i64>, Form(f): Form<DeleteForm>) -> Result<Redirect> {
    f.validate(&app)?;
    let mut tx = app.db.begin().await.map_err(internal)?;
    sqlx::query("DELETE FROM invites WHERE event_id=?").bind(id).execute(&mut *tx).await.map_err(internal)?;
    let deleted = sqlx::query("DELETE FROM events WHERE id=?").bind(id).execute(&mut *tx).await.map_err(internal)?;
    if deleted.rows_affected() == 0 { return Err(MISSING); }
    tx.commit().await.map_err(internal)?;
    Ok(Redirect::to("/admin"))
}

async fn rename_guest(State(app): State<App>, Path((id, token)): Path<(i64,String)>, Form(f): Form<NewInvite>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    if f.guest.trim().is_empty() || f.guest.len()>200 { return Err(BAD); }
    let changed = sqlx::query("UPDATE invites SET guest=? WHERE event_id=? AND token=?")
        .bind(f.guest.trim()).bind(id).bind(token).execute(&app.db).await.map_err(internal)?;
    if changed.rows_affected() == 0 { return Err(MISSING); }
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

async fn delete_guest(State(app): State<App>, Path((id, token)): Path<(i64,String)>, Form(f): Form<DeleteForm>) -> Result<Redirect> {
    f.validate(&app)?;
    let deleted = sqlx::query("DELETE FROM invites WHERE event_id=? AND token=?").bind(id).bind(token)
        .execute(&app.db).await.map_err(internal)?;
    if deleted.rows_affected() == 0 { return Err(MISSING); }
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

async fn new_event(State(app): State<App>, Form(f): Form<NewEvent>) -> Result<Redirect> {
    app.check_csrf(&f.csrf)?;
    let (date, questions) = event_values(&f)?;
    let id = sqlx::query("INSERT INTO events(title,date,program,questions,address) VALUES(?,?,?,?,?)")
        .bind(f.title.trim()).bind(date).bind(f.program.trim()).bind(questions).bind(address(&f.address)?)
        .execute(&app.db).await.map_err(internal)?.last_insert_rowid();
    Ok(Redirect::to(&format!("/admin/arrangement/{id}")))
}

#[derive(FromRow)]
struct MealChoice {
    token: String,
    contribution: String,
    custom_dish: Option<String>,
    custom_key: Option<String>,
}

async fn confirmed_meals(app: &App, event: &Event) -> Result<Vec<MealChoice>> {
    sqlx::query_as("SELECT token, contribution, custom_dish, custom_key FROM invites
        WHERE event_id=? AND answered_date=? AND availability='Ja' AND contribution IS NOT NULL AND contribution<>'nei'
        ORDER BY guest, token")
        .bind(event.id).bind(&event.date).fetch_all(&app.db).await.map_err(internal)
}

fn meal_overview(catalogue: &dishes::Catalogue, choices: &[MealChoice]) -> Vec<minijinja::Value> {
    dishes::CATEGORIES.into_iter().chain([("other", "Annet", "🍴")]).map(|(id, label, icon)| {
        let label = if id == "small" { "Småretter og tilbehør" } else { label };
        let names: Vec<_> = choices.iter().filter_map(|choice| {
            let dish = catalogue.saved(Some(&choice.contribution));
            let category = dish.map_or("other", |dish| dish.category.as_str());
            if category != id { return None; }
            Some(choice.custom_dish.as_deref().or_else(|| dish.map(|dish| dish.name.as_str()))
                .unwrap_or("Rett ikke lenger i oppskriftslisten"))
        }).collect();
        context!(label, icon, names)
    }).collect()
}

async fn menu(app: &App, catalogue: &dishes::Catalogue, event: &Event, token: &str) -> Result<(Vec<minijinja::Value>, bool)> {
    let saved = confirmed_meals(app, event).await?;
    let taken: HashSet<_> = saved.iter().filter(|meal| meal.token != token && meal.custom_dish.is_none())
        .map(|meal| catalogue.claim_key(&meal.contribution)).collect();
    let custom_names: HashSet<_> = saved.iter().filter(|meal| meal.token != token)
        .filter_map(|meal| meal.custom_key.as_deref()).collect();
    let own = saved.iter().find(|meal| meal.token == token).map(|meal| meal.contribution.as_str());
    let mut available = false;
    let groups = dishes::CATEGORIES.into_iter().map(|(id, label, icon)| {
        let count = saved.iter().filter_map(|meal| catalogue.saved(Some(&meal.contribution)))
            .filter(|dish| dish.category == id).count();
        let options: Vec<_> = catalogue.draw_options(token, id, own).into_iter()
            .filter(|dish| Some(dish.id.as_str()) == own || (!taken.contains(catalogue.claim_key(&dish.id))
                && !custom_names.contains(dishes::name_key(&dish.name).as_str())))
            .collect();
        available |= !options.is_empty();
        context!(id, label, icon, count, draw => options.first(), options)
    }).collect();
    Ok((groups, available))
}

async fn manage(State(app): State<App>, Path(id): Path<i64>) -> Result<Html<String>> {
    let catalogue = dishes::Catalogue::read().map_err(internal)?;
    let event = app.event(id).await?;
    let invites: Vec<Invite> = sqlx::query_as("SELECT * FROM invites WHERE event_id=? ORDER BY guest, rowid")
        .bind(id).fetch_all(&app.db).await.map_err(internal)?;
    let answered = invites.iter().filter(|i| i.availability.is_some()).count();
    let (menu, _) = menu(&app, &catalogue, &event, "").await?;
    let current_claim = |invite: &Invite| {
        invite.answered_date.as_deref() == Some(event.date.as_str())
            && invite.availability.as_deref() == Some("Ja")
    };
    let mut dish_counts = HashMap::new();
    for invite in invites.iter().filter(|invite| current_claim(invite)) {
        if let Some(id) = invite.contribution.as_deref().filter(|id| *id != "nei") {
            *dish_counts.entry(invite.custom_key.as_deref().unwrap_or_else(|| catalogue.claim_key(id)).to_owned()).or_insert(0) += 1;
        }
    }
    let mut rows = Vec::new();
    for invite in invites {
        let answers: Vec<String> = serde_json::from_str(&invite.answers).map_err(internal)?;
        let duplicate_dish = current_claim(&invite)
            && invite.contribution.as_deref().is_some_and(|id| dish_counts.get(invite.custom_key.as_deref().unwrap_or_else(|| catalogue.claim_key(id))).is_some_and(|count| *count > 1));
        rows.push(context!(duplicate_dish, url => format!("{}/i/{}", app.origin, invite.token), dish => catalogue.saved(invite.contribution.as_deref()), invite, answers));
    }
    app.render("manage.html", context!(event, answered, menu, questions => event.questions.lines().collect::<Vec<_>>(), rows, csrf => app.csrf))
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

fn valid_invite_token(token: &str) -> bool {
    token.len() == 32 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

async fn home(State(app): State<App>, headers: HeaderMap) -> Result<Response> {
    let cookie_name = app.invite_cookie_name();
    let remembered = headers.get_all(header::COOKIE).iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == cookie_name).then_some(value));

    if let Some(token) = remembered {
        if valid_invite_token(token) {
            match app.invitation(token).await {
                Ok(invite) => {
                    let event = app.event(invite.event_id).await?;
                    let answered = invite.availability.is_some()
                        && invite.answered_date.as_deref() == Some(event.date.as_str());
                    let destination = if answered { format!("/i/{token}/program") } else { format!("/i/{token}") };
                    return Ok(Redirect::to(&destination).into_response());
                }
                Err(error) if error == MISSING => {}
                Err(error) => return Err(error),
            }
        }
        let landing = app.render("home.html", context!())?.into_response();
        return app.invite_cookie(None, landing);
    }

    Ok(app.render("home.html", context!())?.into_response())
}

async fn guest(State(app): State<App>, Path(token): Path<String>) -> Result<Response> {
    let catalogue = dishes::Catalogue::read().map_err(internal)?;
    let invite = app.invitation(&token).await?;
    let event = app.event(invite.event_id).await?;
    let answers: Vec<String> = serde_json::from_str(&invite.answers).map_err(internal)?;
    let questions: Vec<_> = event.questions.lines().collect();
    let (menu, has_dishes) = menu(&app, &catalogue, &event, &token).await?;
    let page = app.render("guest.html", context!(event, invite, questions, answers, menu, saved_dish => catalogue.saved(invite.contribution.as_deref()), calendar => calendar(&event.date)?, has_dishes,
        map_search => format!("https://www.openstreetmap.org/search?{}",
            url::form_urlencoded::Serializer::new(String::new()).append_pair("query", &event.address).finish()),
        satellite => satellite_url(&event.address, app.maps_key.as_deref())))?;
    app.invite_cookie(Some(&token), page.into_response())
}

async fn respond(State(app): State<App>, Path(token): Path<String>, Form(f): Form<HashMap<String,String>>) -> Result<Response> {
    let catalogue = dishes::Catalogue::read().map_err(internal)?;
    let invite = app.invitation(&token).await?;
    let event = app.event(invite.event_id).await?;
    let choice = f.get("availability").map(String::as_str).ok_or(BAD)?;
    let food = f.get("food").map_or("", |v| v.trim());
    let answers: Vec<_> = event.questions.lines().enumerate()
        .map(|(i, _)| f.get(&format!("q{i}")).map_or("", |s| s.trim())).collect();
    if !matches!(choice, "Ja" | "Nei" | "Usikker") || food.len()>4000 || answers.iter().any(|a| a.len()>4000) {
        return Err(BAD);
    }
    let requested_custom = f.get("custom_dish").map(|value| value.trim());
    if requested_custom.is_some_and(|value| value.is_empty() || value.chars().count() > 100 || value.chars().any(char::is_control)) {
        return Err((StatusCode::BAD_REQUEST, "Skriv navnet på retten du vil ta med (inntil 100 tegn)."));
    }
    let mut custom = None;
    let contribution = match (choice, f.get("bring").map(String::as_str)) {
        ("Ja", Some("ja")) => {
            let category = f.get("category").map(String::as_str).ok_or(BAD)?;
            let previous = invite.contribution.as_deref();
            let drawn_id = f.get(&format!("draw_{category}"));
            if requested_custom.is_some() && drawn_id.is_none() { return Err(BAD); }
            let dish = match drawn_id {
                Some(id) => catalogue.chosen(category, previous, id).ok_or((
                    StatusCode::CONFLICT, "Retten er ikke lenger tilgjengelig. Last inn invitasjonen på nytt for å trekke igjen.",
                ))?,
                None => catalogue.draw_options(&token, category, previous).into_iter().next().ok_or(BAD)?,
            };
            custom = requested_custom;
            Some(dish.id.as_str())
        },
        ("Ja", Some("nei")) => Some("nei"),
        ("Ja", None) if !f.contains_key("story") => {
            custom = invite.custom_dish.as_deref();
            invite.contribution.as_deref()
        },
        ("Ja", _) => return Err(BAD),
        _ => None,
    };
    let displayed_date = f.get("event_date").unwrap_or(&event.date);
    let displayed_questions = f.get("event_questions").unwrap_or(&event.questions).replace("\r\n", "\n");
    let custom_key = custom.map(dishes::name_key);
    let ids = match (&custom_key, contribution.filter(|id| *id != "nei")) {
        (Some(key), _) => catalogue.ids_named(key),
        (None, Some(id)) => catalogue.equivalent_ids(id),
        _ => Vec::new(),
    };
    let claim_name = custom_key.clone().or_else(|| catalogue.saved(contribution).map(|dish| dishes::name_key(&dish.name)));
    // SQLite serializes this conditional write. The check and claim cannot race.
    let updated = sqlx::query(include_str!("save-response.sql"))
        .bind(choice).bind(food).bind(serde_json::to_string(&answers).map_err(internal)?)
        .bind(displayed_date).bind(contribution).bind(custom).bind(custom_key.as_deref()).bind(&token)
        .bind(&displayed_questions).bind(serde_json::to_string(&ids).map_err(internal)?).bind(claim_name.as_deref())
        .execute(&app.db).await.map_err(internal)?;
    if updated.rows_affected() == 0 {
        let latest = app.event(event.id).await?;
        if (claim_name.is_some() || !ids.is_empty()) && &latest.date == displayed_date && latest.questions == displayed_questions {
            return Ok((StatusCode::CONFLICT, app.render("dish-taken.html", context!(token))?).into_response());
        }
        return Err((StatusCode::CONFLICT, "Invitasjonen er endret. Åpne lenken på nytt for å svare."));
    }
    Ok(Redirect::to(&format!("/i/{token}/program")).into_response())
}

async fn program(State(app): State<App>, Path(token): Path<String>) -> Result<Response> {
    let catalogue = dishes::Catalogue::read().map_err(internal)?;
    let invite = app.invitation(&token).await?;
    if invite.availability.is_none() { return Ok(Redirect::to(&format!("/i/{token}")).into_response()); }
    let event = app.event(invite.event_id).await?;
    let meal_groups = meal_overview(&catalogue, &confirmed_meals(&app, &event).await?);
    let page = app.render("program.html", context!(event, invite, meal_groups, portraits => portraits::gallery(&app, &token, event.id).await?,
        dish => catalogue.saved(invite.contribution.as_deref())))?;
    app.invite_cookie(Some(&token), page.into_response())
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
    let mut migration = db.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::raw_sql(include_str!("schema.sql")).execute(&mut *migration).await?;
    let has_address: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pragma_table_info('events') WHERE name='address')")
        .fetch_one(&mut *migration).await?;
    if !has_address {
        sqlx::query("ALTER TABLE events ADD COLUMN address TEXT NOT NULL DEFAULT ''")
            .execute(&mut *migration).await?;
    }
    let has_answered_date: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pragma_table_info('invites') WHERE name='answered_date')")
        .fetch_one(&mut *migration).await?;
    if !has_answered_date {
        sqlx::query("ALTER TABLE invites ADD COLUMN answered_date TEXT").execute(&mut *migration).await?;
        sqlx::query("UPDATE invites SET answered_date=(SELECT date FROM events WHERE id=event_id) WHERE availability IS NOT NULL")
            .execute(&mut *migration).await?;
    }
    let has_contribution: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pragma_table_info('invites') WHERE name='contribution')")
        .fetch_one(&mut *migration).await?;
    if !has_contribution {
        sqlx::query("ALTER TABLE invites ADD COLUMN contribution TEXT").execute(&mut *migration).await?;
    }
    let has_custom_dish: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pragma_table_info('invites') WHERE name='custom_dish')")
        .fetch_one(&mut *migration).await?;
    if !has_custom_dish {
        sqlx::query("ALTER TABLE invites ADD COLUMN custom_dish TEXT").execute(&mut *migration).await?;
        sqlx::query("ALTER TABLE invites ADD COLUMN custom_key TEXT").execute(&mut *migration).await?;
    }
    migration.commit().await?;
    let mut templates = Environment::new();
    macro_rules! template { ($name:literal) => { templates.add_template($name, include_str!(concat!("../templates/", $name)))? }; }
    template!("base.html"); template!("home.html"); template!("admin.html"); template!("manage.html");
    template!("event-fields.html"); template!("guest.html"); template!("dish-card.html"); template!("dish-taken.html"); template!("dish-library.html"); template!("program.html");
    let app = App { db, templates: Arc::new(templates), origin: public.origin().ascii_serialization(),
        maps_key: env::var("MAPS_STATIC_API_KEY").ok().filter(|s| !s.is_empty()),
        auth_hash: Sha256::digest(format!("admin:{password}")).into(), csrf: Uuid::new_v4().to_string() };
    let admin = Router::new().route("/admin", get(dashboard).post(new_event))
        .route("/admin/retter", get(dish_library))
        .route("/admin/arrangement/{id}", get(manage).post(new_invite))
        .route("/admin/arrangement/{id}/adresse", axum::routing::post(update_address))
        .route("/admin/arrangement/{id}/rediger", axum::routing::post(edit_event))
        .route("/admin/arrangement/{id}/slett", axum::routing::post(delete_event))
        .route("/admin/arrangement/{id}/gjest/{token}/rediger", axum::routing::post(rename_guest))
        .route("/admin/arrangement/{id}/gjest/{token}/slett", axum::routing::post(delete_guest))
        .route_layer(middleware::from_fn_with_state(app.clone(), authorize));
    let router = admin.route("/", get(home))
        .route("/i/{token}", get(guest).post(respond)).route("/i/{token}/program", get(program))
        .route("/i/{token}/portrett", axum::routing::post(portraits::save).delete(portraits::remove))
        .route("/i/{token}/portrett/{id}", get(portraits::photo))
        .route("/retter.webp", get(|| async {
            ([(header::CONTENT_TYPE, "image/webp")], &include_bytes!("../assets/dishes.webp")[..])
        }))
        .route("/vinter.webp", get(|| async {
            ([(header::CONTENT_TYPE, "image/webp")],
                &include_bytes!("../assets/winter.webp")[..])
        }))
        .route("/vinter.js", get(|| async { ([(header::CONTENT_TYPE,"text/javascript")], include_str!("../assets/winter.js")) }))
        .route("/portrett.js", get(|| async { ([(header::CONTENT_TYPE,"text/javascript")], include_str!("../assets/portrait.js")) }))
        .route("/globus.js", get(|| async { ([(header::CONTENT_TYPE,"text/javascript")], include_str!("../assets/globe.js")) }))
        .route("/land.json", get(|| async { ([(header::CONTENT_TYPE,"application/json")], include_str!("../assets/land.json")) }))
        .route("/stil.css", get(|| async { ([(header::CONTENT_TYPE,"text/css")], include_str!("../assets/style.css")) }))
        .route("/skjema.js", get(|| async { ([(header::CONTENT_TYPE,"text/javascript")], include_str!("../assets/form.js")) }))
        .layer(middleware::map_response(|mut r: Response| async move {
            r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            r.headers_mut().insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
            r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'self'; img-src 'self' blob: https://maps.googleapis.com; frame-src https://www.openstreetmap.org; connect-src 'self' https://api.kartverket.no; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"));
            r
        })).with_state(app);
    axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8080").await?, router).await?;
    Ok(())
}
