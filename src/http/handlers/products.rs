use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::Product;

#[laravel::input(fills = Product)]
#[validate(anyone)]
pub struct StoreProduct {
    #[validate(required, max_length(64), unique(Product::sku))]
    pub sku: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, min_value(0))]
    pub price: Decimal,
}

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query().order_by(Product::id.desc()).get().await?;

    Ok(inertia::render("Products/Index", props! { products }))
}

pub async fn store(Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    create!(Product { ..input }).await?;

    Ok(redirect!(index))
}
