use std::{collections::HashMap, sync::Arc};

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::{CookieJar, cookie::{Cookie, SameSite}};
use openid::Token;
use redis::AsyncTypedCommands;
use sea_orm::{ActiveValue::Set, EntityTrait, TryIntoModel};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{RouterState, auth::{UserProfile, jwt::JWT}, db::users, error::CodeError};

pub async fn route(
    State(state): State<Arc<RouterState>>,
    Query(params): Query<HashMap<String, String>>,
    mut jar: CookieJar,
) -> Result<Response, CodeError> {
    let mut redis = state.redis.clone();

    let returned_state = params.get("state").ok_or(CodeError::DecodeError)?;
    let code = params.get("code").ok_or(CodeError::DecodeError)?;

    let user_session = jar.get("session_id").ok_or(CodeError::DecodeError)?.clone();

    let stored_state = redis
        .get(user_session.value())
        .await?
        .ok_or(CodeError::Unauthorised)?;

    if &stored_state != returned_state {
        return Err(CodeError::Unauthorised);
    }

    redis.del(user_session.value()).await?;
    jar = jar.remove(user_session);

    let mut token: Token = state
        .openid_client
        .request_token(code)
        .await
        .map_err(|_| CodeError::DecodeError)?
        .into();

    let id_token = token.id_token.as_mut().ok_or(CodeError::Unauthorised)?;

    state
        .openid_client
        .decode_token(id_token)
        .map_err(|_| CodeError::DecodeError)?;

    state
        .openid_client
        .validate_token(&id_token, None, None)
        .map_err(|_| CodeError::Unauthorised)?;

    let user_info = state.openid_client.request_userinfo(&token).await?;

    let user_model = if let Some(user) = users::Entity::find_by_sub(user_info.sub.clone())
        .one(&state.db)
        .await?
    {
        // update user profile here
        user
    } else {
        if let Some(path) = user_info.profile {
            println!("{}", path.to_string())
        }

        let user = users::ActiveModel {
            id: Set(Uuid::new_v4()),
            sub: Set(user_info.sub.clone()),
            name: Set(user_info.name.clone().unwrap_or(String::new())),
            given_name: Set(user_info.given_name.clone().unwrap_or(String::new())),
            email: Set(user_info.name.unwrap_or(String::new())),
            created_at: Set(OffsetDateTime::now_utc()),
            profile_picture_path: Set(String::new()),
        };
        users::Entity::insert(user.clone()).exec(&state.db).await?;

        user.try_into_model().unwrap() // Every value is set so it will not panic
    };

    let jwt = JWT::now(user_model.id);

    if let Some(cookie) = jar.clone().get("js_id") {
        jar = jar.remove(cookie.to_owned())
    }

    let mut jwt_cookie = Cookie::new("js_id", jwt.encode_and_sign(&state.jwt_secret));
    jwt_cookie.set_http_only(true);
    jwt_cookie.set_secure(true);
    jwt_cookie.set_expires(jwt.get_expiry());
    jwt_cookie.set_same_site(SameSite::Strict);
    jwt_cookie.set_path("/");


    jar = jar.add(jwt_cookie);
    let user_profile = UserProfile::from_model(user_model);

    Ok((StatusCode::OK, jar, Json(user_profile)).into_response())
}
