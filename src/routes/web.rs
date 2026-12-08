use laravel::prelude::*;

use crate::http::handlers::{products, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/products", products::index);
    route.post("/products", products::store);

    route.fallback(async || laravel::abort(404));
}
