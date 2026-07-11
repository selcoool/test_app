use sqlx::MySqlPool;

use crate::models::product::Product;

pub async fn find_all_products(
    db: &MySqlPool,
) -> Result<Vec<Product>, sqlx::Error> {

    sqlx::query_as::<_, Product>(
        "SELECT * FROM products"
    )
    .fetch_all(db)
    .await
}


pub async fn find_product_by_id(
    db: &MySqlPool,
    id: &str,
) -> Result<Option<Product>, sqlx::Error> {

    sqlx::query_as::<_, Product>(
        "
        SELECT
            id,
            product_name,
            product_price,
            image_price
        FROM products
        WHERE id = ?
        "
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn insert_product(
    db: &MySqlPool,
    product: &Product,
) -> Result<(), sqlx::Error> {

    sqlx::query(
        "INSERT INTO products(
            id,
            product_name,
            product_price
         )
         VALUES(?,?,?)"
    )
    .bind(&product.id)
    .bind(&product.product_name)
    .bind(product.product_price)
    .execute(db)
    .await?;

    Ok(())
}