use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::{CookieJar, cookie::{Cookie, SameSite}};
use openid::Options;
use rand::{RngExt, SeedableRng, distr::Alphanumeric, rngs::StdRng};
use redis::AsyncTypedCommands;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{RouterState, error::CodeError};

pub async fn route(
    State(state): State<Arc<RouterState>>,
    jar: CookieJar,
) -> Result<Response, CodeError> {
    let jar = jar.remove(Cookie::from("js_id"));

    let user_id = Uuid::new_v4().to_string();

    let mut rng = StdRng::try_from_rng(&mut rand::rng())?;
    let random_state: String = (0..32).map(|_| rng.sample(Alphanumeric) as char).collect();

    let mut user_session = Cookie::new("session_id", user_id.clone());
    user_session.set_http_only(true);
    user_session.set_secure(true);
    user_session.set_expires(OffsetDateTime::now_utc() + Duration::seconds(10));
    user_session.set_same_site(SameSite::Strict);
    user_session.set_path("/");

    state
        .redis
        .clone()
        .set_ex(user_id, &random_state, 10)
        .await?;

    let auth_url = state.openid_client.auth_url(&Options {
        scope: Some("openid profile email".to_string()),
        state: Some(random_state),
        ..Default::default()
    });

    Ok((
        StatusCode::FOUND,
        jar.add(user_session),
        Redirect::to(auth_url.as_str()),
    )
        .into_response())
}
