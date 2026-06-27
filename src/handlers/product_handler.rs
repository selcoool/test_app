
use actix_multipart::Multipart;

use actix_web::{
    HttpRequest, HttpResponse, Responder, web,
};

use actix_web::web::Payload;

// use bytes::BytesMut;
// use serde_json::json;
use futures_util::StreamExt;




use sqlx::MySqlPool;

// use crate::models::product::CreateProduct;

use crate::services::product_service::{
    // create_product_service,
    get_products_service,
};


// use serde::Deserialize;

// #[derive(Deserialize)]
// pub struct FormData {
//     name_album: String,
//     content_album: String,
// }


use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ProductInput {
    pub product_name: String,
    pub product_price: f64,
    pub product_image: Option<String>,
}


pub async fn get_products(
  pool: web::Data<MySqlPool>
) -> impl Responder {

    match get_products_service(
        pool.get_ref(),
    )
    .await
    {

        Ok(products) => {
            HttpResponse::Ok().json(products)
        }

        Err(err) => {

            HttpResponse::InternalServerError()
                .body(err.to_string())
        }
    }
}


pub async fn put_products(
    req: HttpRequest,
    mut payload: Payload,
) -> impl Responder {

    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    println!("Content-Type = {}", content_type);

    // ================= JSON =================
    if content_type.starts_with("application/json") {

        let mut body = web::BytesMut::new();

        while let Some(chunk) = payload.next().await {
            if let Ok(c) = chunk {
                body.extend_from_slice(&c);
            }
        }

        let v: serde_json::Value =
            serde_json::from_slice(&body).unwrap();

        let result = ProductInput {
            product_name: v["product_name"].as_str().unwrap_or("").to_string(),
            product_price: v["product_price"].as_f64().unwrap_or(0.0),
            product_image: v.get("product_image").and_then(|x| x.as_str()).map(|s| s.to_string()),
        };

        return HttpResponse::Ok().json(result);
    }

    // ================= FORM =================
    if content_type.starts_with("application/x-www-form-urlencoded") {

        let mut body = web::BytesMut::new();

        while let Some(chunk) = payload.next().await {
            if let Ok(c) = chunk {
                body.extend_from_slice(&c);
            }
        }

        let v: serde_json::Value =
            serde_urlencoded::from_bytes(&body).unwrap();

        let result = ProductInput {
            product_name: v["product_name"].as_str().unwrap_or("").to_string(),
            product_price: v["product_price"]
                .as_str()
                .unwrap_or("0")
                .parse::<f64>()
                .unwrap_or(0.0),
            product_image: v.get("product_image").and_then(|x| x.as_str()).map(|s| s.to_string()),
        };

        return HttpResponse::Ok().json(result);
    }

    // ================= MULTIPART =================
    if content_type.starts_with("multipart/form-data") {

        let mut multipart = Multipart::new(req.headers(), payload);

        let mut result = ProductInput {
            product_name: String::new(),
            product_price: 0.0,
            product_image: None,
        };

        while let Some(item) = multipart.next().await {

            let mut field = match item {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("multipart error: {:?}", e);
                    continue;
                }
            };

            let name = field.name().to_string();

            let mut data = Vec::new();

            while let Some(chunk) = field.next().await {
                if let Ok(c) = chunk {
                    data.extend_from_slice(&c);
                }
            }

            let value = String::from_utf8_lossy(&data).to_string();

            match name.as_str() {
                "product_name" => result.product_name = value,
                "product_price" => {
                    result.product_price = value.parse().unwrap_or(0.0);
                }
                "product_image" => {
                    result.product_image = Some(value);
                }
                _ => {}
            }
        }

        return HttpResponse::Ok().json(result);
    }

    HttpResponse::BadRequest().body("Unsupported content type")
}

// pub async fn put_products(
//     req: HttpRequest,
//     _payload: Option<Multipart>,
//     _body: Option<web::Json<serde_json::Value>>,
//     //  form: Option<web::Form<FormData>>, // ✅ FIX: thêm form vào đây
//     _form: Option<web::Form<serde_json::Value>>
// ) -> impl Responder {

//     // let mut name_album = String::new();
//     // let mut content_album = String::new();
//     // let mut images = vec![];

//     let content_type = req
//         .headers()
//         .get("content-type")
//         .and_then(|v| v.to_str().ok())
//         .unwrap_or("");

    
//     // ================= JSON =================
//     if content_type.contains("application/json") {

//          return HttpResponse::Ok().json("application/json");
//         // if let Some(json) = body {
//         //     if let Some(v) = json.get("name_album").and_then(|v| v.as_str()) {
//         //         name_album = v.to_string();
//         //         println!("{:?}", name_album);
//         //     }

//         //     if let Some(v) = json.get("content_album").and_then(|v| v.as_str()) {
//         //         content_album = v.to_string();
//         //         println!("{:?}", content_album);
//         //     }
//         // }
//     }

//     // // ============ FORM (FIXED) ============

//     // if content_type.contains("application/x-www-form-urlencoded") {
//     //     if let Some(f) = form {
//     //         name_album = f.name_album.clone();
//     //         content_album = f.content_album.clone();

//     //         println!("{:?}", name_album);
//     //         println!("{:?}", content_album);
//     //     }

//     //     return HttpResponse::Ok().json(json!({
//     //         "name_album": name_album,
//     //         "content_album": content_album,
//     //     }));
//     // }



//     if content_type.contains("application/x-www-form-urlencoded") {

//         return HttpResponse::Ok().json("application/x-www-form-urlencoded");
//     // if let Some(f) = form {

//     //     name_album = f.get("name_album")
//     //         .and_then(|v| v.as_str())
//     //         .unwrap_or("")
//     //         .to_string();

//     //     content_album = f.get("content_album")
//     //         .and_then(|v| v.as_str())
//     //         .unwrap_or("")
//     //         .to_string();

//     //     println!("{:?}", name_album);
//     //     println!("{:?}", content_album);
//     // }

//     // return HttpResponse::Ok().json(json!({
//     //     "name_album": name_album,
//     //     "content_album": content_album,
//     // }));
//    }
    

//      if content_type.contains("multipart/form-data") {
//          return HttpResponse::Ok().json("multipart/form-data");

//     }


//     // if content_type.contains("multipart/form-data") {
//     //     // return HttpResponse::Ok().json("multipart/form-data");

//     //     if let Some(mut mp) = payload {
//     //         while let Some(item) = mp.next().await {
//     //             let mut field = match item {
//     //                 Ok(f) => f,
//     //                 Err(_) => continue,
//     //             };

//     //             let name = match field.content_disposition().get_name() {
//     //                 Some(n) => n.to_string(),
//     //                 None => continue,
//     //             };

//     //             if name == "name_album" || name == "content_album" {
//     //                 let mut data = Vec::new();

//     //                 while let Some(chunk) = field.next().await {
//     //                     if let Ok(c) = chunk {
//     //                         data.extend_from_slice(&c);
//     //                     }
//     //                 }

//     //                 let value = String::from_utf8_lossy(&data).to_string();

//     //                 if name == "name_album" {
//     //                     name_album = value;
//     //                 } else {
//     //                     content_album = value;
//     //                 }
//     //             }

//     //             if name == "images" {
//     //                 let file_name = format!("{}.jpg", Uuid::new_v4());
//     //                 let path_file = format!("{}{}", UPLOAD_DIR, file_name);

//     //                 if let Ok(mut f) = fs::File::create(&path_file) {
//     //                     while let Some(chunk) = field.next().await {
//     //                         if let Ok(c) = chunk {
//     //                             let _ = f.write_all(&c);
//     //                         }
//     //                     }
//     //                 }

//     //                 new_images.push(file_name);
//     //             }
//     //         }
//     //     }
//     // }

//     HttpResponse::BadRequest().body("Unsupported content type")
// }


// pub async fn post_products(
//     _pool: web::Data<MySqlPool>,
// ) -> impl Responder {

//     HttpResponse::Ok().json("asdas")
// }

pub async fn post_products(
    mut payload: Payload,
) -> impl Responder {

    while let Some(item) = payload.next().await {

        match item {
            Ok(bytes) => {
                println!("{:?}", bytes);
            }
            Err(e) => {
                return HttpResponse::BadRequest()
                    .body(e.to_string());
            }
        }
    }

    HttpResponse::Ok().json("success")
}







// pub async fn get_products(
//     // db: Db,
// ) -> impl Responder {

//     HttpResponse::Ok().body("OK HANDLER")
//     // match get_products_service(
//     //     db.get_ref(),
//     // )
//     // .await
//     // {

//     //     Ok(products) => {
//     //         HttpResponse::Ok().json(products)
//     //     }

//     //     Err(err) => {

//     //         HttpResponse::InternalServerError()
//     //             .body(err.to_string())
//     //     }
//     // }
// }

// type Db = web::Data<MySqlPool>;

// pub async fn get_products(
//     db: Db,
// ) -> impl Responder {

//     match get_products_service(
//         db.get_ref(),
//     )
//     .await
//     {

//         Ok(products) => {
//             HttpResponse::Ok().json(products)
//         }

//         Err(err) => {

//             HttpResponse::InternalServerError()
//                 .body(err.to_string())
//         }
//     }
// }

// pub async fn create_product(
//     db: Db,
//     body: web::Json<CreateProduct>,
// ) -> impl Responder {

//     match create_product_service(
//         db.get_ref(),
//         body.into_inner(),
//     )
//     .await
//     {

//         Ok(product) => {
//             HttpResponse::Created().json(product)
//         }

//         Err(err) => {

//             HttpResponse::InternalServerError()
//                 .body(err.to_string())
//         }
//     }
// }