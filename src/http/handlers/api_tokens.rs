use laravel::hash;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::guards::{TOKEN_TTL_SECONDS, issue_token};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
}

pub async fn store(Valid(credentials): Valid<Credentials>) -> laravel::Result<Json<Value>> {
    let user = User::first_where(User::email.eq(&credentials.email)).await?;

    let Some(user) = user else {
        return Err(laravel::abort(401));
    };

    if !hash::check(&credentials.password, &user.password).await {
        return Err(laravel::abort(401));
    }

    Ok(Json(json!({
        "token": issue_token(user.id)?,
        "token_type": "Bearer",
        "expires_in": TOKEN_TTL_SECONDS,
    })))
}
