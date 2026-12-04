use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::JwtGuard;
use crate::http::handlers::{api_tokens, products, sales_summaries};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/login", api_tokens::store);

    route.middleware(Authenticate::via::<JwtGuard>()).group(|route| {
        route.get("/products", products::index);
        route.get("/reports/sales-summary", sales_summaries::show);
    });

    route.fallback(async || laravel::abort(404));
}
