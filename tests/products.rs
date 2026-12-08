use app::http::handlers::products;
use app::models::Product;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn products_page_renders(app: Application) {
    app.get("/products")
        .await
        .assert_inertia()
        .component("Products/Index")
        .has("products");
}

#[laravel::test]
async fn a_product_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/products")
        .form([("sku", "CAMISETA-001"), ("name", "Camiseta Rust"), ("price", "79.90")])
        .await
        .assert_redirect_to(route!(products::index)?);

    app.assert_database_has(
        "products",
        json!({
            "sku": "CAMISETA-001",
            "name": "Camiseta Rust",
            "is_active": true,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn duplicate_sku_fails_validation(app: Application) -> laravel::Result<()> {
    create!(Product {
        sku: "SKU-UNICO",
        name: "Produto Original",
        price: "10.00".parse::<Decimal>()?,
    })
    .await?;
    
    app.post("/products")
        .form([("sku", "SKU-UNICO"), ("name", "Produto Repetido"), ("price", "20.00")])
        .await
        .assert_invalid(&["sku"]);

    Ok(())
}
