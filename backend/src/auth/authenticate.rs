use std::sync::Arc;

use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use axum_extra::extract::CookieJar;
use sea_orm::EntityTrait;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    RouterState,
    auth::jwt::JWT,
    db::users::{self, Entity},
    error::CodeError,
};

pub async fn logic(state: Arc<RouterState>, jar: CookieJar) -> Result<Uuid, CodeError> {
    let cookie = if let Some(c) = jar.get("js_id") {
        c
    } else {
        return Err(CodeError::Unauthorised);
    };

    let (jwt, signature) = JWT::decode(cookie.value().to_string())?;
    if jwt.verify_signature(signature, &state.jwt_secret) == false {
        return Err(CodeError::Unauthorised);
    }

    if OffsetDateTime::now_utc() >= jwt.get_expiry() {
        return Err(CodeError::Unauthorised);
    }

    Ok(jwt.get_user_id())
}

pub struct Auth(pub users::Model);

impl<S> FromRequestParts<S> for Auth
where
    Arc<RouterState>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = CodeError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let router_state = Arc::from_ref(state);
        let jar = CookieJar::from_request_parts(parts, state).await?;

        let user_id = logic(router_state.clone(), jar).await?;
        let user = Entity::find_by_id(user_id)
            .one(&router_state.db)
            .await?
            .ok_or_else(|| CodeError::NotFound)?;

        Ok(Auth(user))
    }
}
home