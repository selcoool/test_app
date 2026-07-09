use chrono::{Utc, Duration};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Serialize, Deserialize};

// const SECRET: &[u8] = b"secret";

use std::env;

fn secret() -> String {

    env::var("JWT_SECRET")
        .expect("JWT_SECRET not found")
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub user_id: i32,
    pub role: String,
    pub exp: usize,
}

pub fn create_token(id: i32, role: &str) -> String {
    let claims = Claims {
        user_id: id,
        role: role.to_string(),
        exp: (Utc::now() + Duration::hours(1)).timestamp() as usize,
    };

    // encode(
    //     &Header::default(),
    //     &claims,
    //     &EncodingKey::from_secret(SECRET),
    // )
    // .unwrap()


    encode(
    &Header::default(),
    &claims,
    &EncodingKey::from_secret(secret().as_bytes()),
)
.unwrap()
}

pub fn verify_token(token: &str) -> Option<Claims> {
    // decode::<Claims>(
    //     token,
    //     &DecodingKey::from_secret(SECRET),
    //     &Validation::default(),
    // )
    // .ok()
    // .map(|d| d.claims)


     decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret().as_bytes()),
        &Validation::default(),
    )
    .ok()
    .map(|d| d.claims)
}
