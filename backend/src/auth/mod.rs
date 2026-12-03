use serde::{Deserialize, Serialize};

use crate::db::users::Model;

pub mod authenticate;
pub mod jwt;
pub mod oauth;

#[derive(Deserialize, Serialize)]
pub struct UserProfile {
    name: String,
    given_name: String,
    email: String,
    profile_picture: String,
}

impl UserProfile {
    pub fn from_model(user_model: Model) -> Self {
        UserProfile {
            name: user_model.name,
            given_name: user_model.given_name,
            email: user_model.email,
            profile_picture: user_model.profile_picture_path,
        }
    }

    pub fn new(name: String, given_name: String, email: String, profile_picture: String) -> Self {
        UserProfile {
            name,
            given_name,
            email,
            profile_picture,
        }
    }
}
