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

   
}

// #[derive(Debug, Deserialize)]

// pub struct CreateProduct {

//     pub product_name: String,

//     pub product_price: f64,


// }