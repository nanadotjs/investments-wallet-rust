use askama::Template;
use axum::{
    Form, Router,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::Deserialize;

use crate::{
    app::AppState,
    auth::user::{UnauthenticatedUser, User},
    error::AppError,
    repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/logout", get(logout))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

async fn login(
    repository: Repository,
    jar: CookieJar,
    Form(request): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = match unauth_user.authenticate(&repository).await {
        Ok(user) => user,
        Err(AppError::UserDoesNotExist) => unauth_user.register(&repository).await?,
        Err(other_err) => return Err(other_err),
    };

    let token = user.auth_token()?;
    let cookie = Cookie::build(("token", token)).http_only(true);

    Ok((jar.add(cookie), Redirect::to("/")))
}

async fn logout(jar: CookieJar) -> impl IntoResponse {
    (jar.remove(Cookie::from("token")), Redirect::to("/login"))
}

/// Linha da tabela do dashboard, com valores já formatados para exibição.
struct AssetRow {
    id: i64,
    name: String,
    unit_value: String,
    quantity: String,
    subtotal: String,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage {
    username: String,
    assets: Vec<AssetRow>,
    asset_count: usize,
    total: String,
}

/// Formata um valor monetário no padrão 1.234,56 (pt-BR).
fn format_money(value: f64) -> String {
    let formatted = format!("{value:.2}");
    let (integer, decimals) = formatted.split_once('.').unwrap_or((&formatted, "00"));

    let negative = integer.starts_with('-');
    let digits = integer.trim_start_matches('-');

    let mut grouped = String::new();
    let bytes = digits.as_bytes();
    for (idx, byte) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(*byte as char);
    }

    let sign = if negative { "-" } else { "" };
    format!("{sign}{grouped},{decimals}")
}

/// Formata a quantidade removendo casas decimais desnecessárias.
fn format_quantity(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

async fn index(maybe_user: Option<User>, repository: Repository) -> Result<Response, AppError> {
    let Some(user) = maybe_user else {
        return Ok(Redirect::to("/login").into_response());
    };

    let assets = repository.list_assets().await?;
    let total: f64 = assets.iter().map(|asset| asset.subtotal()).sum();

    let rows = assets
        .iter()
        .map(|asset| AssetRow {
            id: asset.id,
            name: asset.name.clone(),
            unit_value: format_money(asset.unit_value),
            quantity: format_quantity(asset.quantity),
            subtotal: format_money(asset.subtotal()),
        })
        .collect::<Vec<_>>();

    let page = DashboardPage {
        username: user.username().clone(),
        asset_count: rows.len(),
        assets: rows,
        total: format_money(total),
    };

    Ok(Html(page.render()?).into_response())
}
