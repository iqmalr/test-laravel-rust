use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Jwt;
use crate::models::User;

pub const TOKEN_TTL_SECONDS: i64 = 86_400;

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: i64,
}

pub fn issue_token(user_id: u64) -> laravel::Result<String> {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: laravel::now().timestamp().as_second() + TOKEN_TTL_SECONDS,
    };

    let config = laravel::config();
    let key = EncodingKey::from_secret(config.section::<Jwt>().secret.as_bytes())
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    encode(&Header::default(), &claims, &key).map_err(|error| laravel::Error::msg(error.to_string()))
}

#[singleton]
pub struct JwtGuard;

impl RequestGuard for JwtGuard {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let config = laravel::config();
        let secret = &config.section::<Jwt>().secret;

        let Ok(key) = DecodingKey::from_secret(secret.as_bytes()) else {
            return Ok(None);
        };

        let Ok(token) = decode::<Claims>(token, &key, &Validation::default()) else {
            return Ok(None);
        };

        let Ok(id) = token.claims.sub.parse::<u64>() else {
            return Ok(None);
        };

        User::first_where(User::id.eq(id)).await
    }
}
