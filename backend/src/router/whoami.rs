use axum::{
    Json,
    response::{IntoResponse, Response},
};

use crate::auth::{UserProfile, authenticate::Auth};

pub async fn route(Auth(user): Auth) -> Response {
    Json(UserProfile::from_model(user)).into_response()
}
