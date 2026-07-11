// CREATE TABLE products (
//     id VARCHAR(36) PRIMARY KEY,
//     product_name VARCHAR(255) NOT NULL,
//     product_price DOUBLE NOT NULL
// );


use serde::{
    Deserialize,
    Serialize,
};

#[derive(
    Debug,
    Serialize,
    Deserialize,
    sqlx::FromRow,
)]

pub struct Product {

    pub id: String,

    pub product_name: String,

    pub product_price: f64,
    pub image_price: Option<String>,

   
}

#[derive(Debug, Deserialize,Serialize)]

pub struct CreateProduct {

    pub product_name: String,

    pub product_price: f64,
    pub image_price: Option<String>,


}