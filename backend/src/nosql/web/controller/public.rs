use askama::Template;
use axum::{
    Form, Router,
    extract::Query,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    routing::{get, post},
};
use axum_messages::{Message, Messages};
use serde::Deserialize;
use sqlx::Pool as sqlxPool;
use sqlx::{AnyPool, SqlitePool};

use super::super::super::{
    users::{AuthSession, Credentials},
    web::App,
};

pub fn router() -> Router<App> {
    Router::new().route("/", get(|| async { Redirect::permanent("/dashboard") }))
}
