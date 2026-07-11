use sqlx::MySqlPool;

use uuid::Uuid;

use crate::models::product::{
    CreateProduct,
    Product,
};

use crate::repositories::product_repository::{
    find_all_products,
    insert_product,
    find_product_by_id
};

pub async fn get_products_service(
    db: &MySqlPool,
) -> Result<Vec<Product>, sqlx::Error> {

    find_all_products(db).await
}




pub async fn get_product_by_id_service(
    db: &MySqlPool,
    id: &str,
) -> Result<Option<Product>, sqlx::Error> {

    find_product_by_id(db, id).await
}


pub async fn create_product_service(
    db: &MySqlPool,
    body: CreateProduct,
) -> Result<Product, sqlx::Error> {

    let product = Product {

        id: Uuid::new_v4().to_string(),
        product_name: body.product_name,

        product_price: body.product_price,
         image_price: Some("uploads/default.png".to_string()),

    };

    insert_product(db, &product).await?;

    Ok(product)
}