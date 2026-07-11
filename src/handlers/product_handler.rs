// use actix_web::{HttpResponse, HttpRequest};
// use actix_web::cookie::{Cookie, SameSite};


use actix_multipart::Multipart;



use actix_web::web::Payload;

// // use bytes::BytesMut;
 use serde_json::json;
use futures_util::StreamExt;

use sqlx::MySqlPool;

// use crate::models::product::CreateProduct;

use crate::models::product::{Product,CreateProduct};

use crate::services::product_service::{
    create_product_service,
    get_products_service,
    get_product_by_id_service
};


use actix_web::{
    HttpRequest, HttpResponse, Responder, web,HttpMessage,
    cookie::{Cookie, SameSite},
};
use crate::auth::role_auth::{create_token, Claims};





// pub async fn login(req: HttpRequest) -> HttpResponse {
//     let role = req.match_info().get("role").unwrap_or("Guest");

//     HttpResponse::Ok()
//         .cookie(
//             Cookie::build("role", role.to_string())
//                 .path("/")
//                 .http_only(true)
//                 .same_site(SameSite::Lax)
//                 .finish(),
//         )
//         .body(format!("Login as {}", role))
// }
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


pub async fn login() -> HttpResponse {
    let token = create_token(1, "admin");
    HttpResponse::Ok().body(token)
}






// pub async fn get_product_by_id() -> HttpResponse {
//     HttpResponse::Ok().body("get_product_by_id 0")
// }

pub async fn create_product_0() -> HttpResponse {
    HttpResponse::Ok().body("GET profile ooooo")
}


pub async fn create_product_01() -> HttpResponse {
    HttpResponse::Ok().body("GET profile ooooo1")
}


pub async fn create_product1() -> HttpResponse {
    HttpResponse::Ok().body("GET profile 1111")
}


pub async fn get_product_by_id(
    pool: web::Data<MySqlPool>,
    id: web::Path<String>,
) -> impl Responder {

    match get_product_by_id_service(
        pool.get_ref(),
        &id,
    )
    .await
    {

        Ok(Some(product)) => {

            HttpResponse::Ok().json(product)

        }

        Ok(None) => {

            HttpResponse::NotFound()
                .body("Product not found")

        }

        Err(err) => {

            HttpResponse::InternalServerError()
                .body(err.to_string())

        }
    }
}



pub async fn create_product(
    pool: web::Data<MySqlPool>,
    req: HttpRequest,
    mut payload: Payload,
) -> impl Responder {

    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    println!("Content-Type = {}", content_type);

    let mut result = CreateProduct {
        product_name: String::new(),
        product_price: 0.0,
         image_price: Some("uploads/default.png".to_string()),
    };

    // ================= JSON =================
    if content_type.starts_with("application/json") {

        let mut body = web::BytesMut::new();

        while let Some(chunk) = payload.next().await {
            if let Ok(c) = chunk {
                body.extend_from_slice(&c);
            }
        }

        let v: serde_json::Value = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(_) => {
                return HttpResponse::BadRequest().body("Invalid JSON");
            }
        };

        result.product_name = v["product_name"]
            .as_str()
            .unwrap_or("")
            .to_string();

        result.product_price = v["product_price"]
            .as_f64()
            .unwrap_or(0.0);
    }

    // ================= FORM =================
    else if content_type.starts_with("application/x-www-form-urlencoded") {

        let mut body = web::BytesMut::new();

        while let Some(chunk) = payload.next().await {
            if let Ok(c) = chunk {
                body.extend_from_slice(&c);
            }
        }

        let v: serde_json::Value = match serde_urlencoded::from_bytes(&body) {
            Ok(v) => v,
            Err(_) => {
                return HttpResponse::BadRequest().body("Invalid Form");
            }
        };

        result.product_name = v["product_name"]
            .as_str()
            .unwrap_or("")
            .to_string();

        result.product_price = v["product_price"]
            .as_str()
            .unwrap_or("0")
            .parse::<f64>()
            .unwrap_or(0.0);
    }

    // ================= MULTIPART =================
    else if content_type.starts_with("multipart/form-data") {

        let mut multipart = Multipart::new(req.headers(), payload);

        while let Some(item) = multipart.next().await {

            let mut field = match item {
                Ok(f) => f,
                Err(_) => continue,
            };

            let name = field
                .name()
                .to_string();

            let mut data = Vec::new();

            while let Some(chunk) = field.next().await {
                if let Ok(c) = chunk {
                    data.extend_from_slice(&c);
                }
            }

            let value = String::from_utf8_lossy(&data).to_string();

            match name.as_str() {
                "product_name" => {
                    result.product_name = value;
                }

                "product_price" => {
                    result.product_price =
                        value.parse::<f64>().unwrap_or(0.0);
                }

                _ => {}
            }
        }
    }

    else {
        return HttpResponse::BadRequest()
            .body("Unsupported Content-Type");
    }

    // ================= SAVE DATABASE =================
    match create_product_service(pool.get_ref(), result).await {

        Ok(product) => HttpResponse::Ok().json(product),

        Err(err) => HttpResponse::InternalServerError()
            .body(err.to_string()),
    }
}

















// pub async fn create_product(
//     pool: web::Data<MySqlPool>,
//     req: HttpRequest,
//     mut payload: Payload,
// ) -> impl Responder {

//     let content_type = req
//         .headers()
//         .get("content-type")
//         .and_then(|v| v.to_str().ok())
//         .unwrap_or("");

//     println!("Content-Type = {}", content_type);

//     // ================= JSON =================
//     if content_type.starts_with("application/json") {

//         let mut body = web::BytesMut::new();

//         while let Some(chunk) = payload.next().await {
//             if let Ok(c) = chunk {
//                 body.extend_from_slice(&c);
//             }
//         }

//         let v: serde_json::Value =
//             serde_json::from_slice(&body).unwrap();

//         let result = CreateProduct {
//             product_name: v["product_name"].as_str().unwrap_or("").to_string(),
//             product_price: v["product_price"].as_f64().unwrap_or(0.0),
           
//         };

//         // return HttpResponse::Ok().json(result);

       
//     }

//     // ================= FORM =================
//     if content_type.starts_with("application/x-www-form-urlencoded") {

//         let mut body = web::BytesMut::new();

//         while let Some(chunk) = payload.next().await {
//             if let Ok(c) = chunk {
//                 body.extend_from_slice(&c);
//             }
//         }

//         let v: serde_json::Value =
//             serde_urlencoded::from_bytes(&body).unwrap();

//         let result = CreateProduct {
//             product_name: v["product_name"].as_str().unwrap_or("").to_string(),
//             product_price: v["product_price"]
//                 .as_str()
//                 .unwrap_or("0")
//                 .parse::<f64>()
//                 .unwrap_or(0.0),
//             // product_image: v.get("product_image").and_then(|x| x.as_str()).map(|s| s.to_string()),
//         };

//         return HttpResponse::Ok().json(result);
//     }

//     // ================= MULTIPART =================
//     if content_type.starts_with("multipart/form-data") {

//         let mut multipart = Multipart::new(req.headers(), payload);

//         let mut result = CreateProduct {
//             product_name: String::new(),
//             product_price: 0.0,
//             // product_image: None,
//         };

//         while let Some(item) = multipart.next().await {

//             let mut field = match item {
//                 Ok(f) => f,
//                 Err(e) => {
//                     eprintln!("multipart error: {:?}", e);
//                     continue;
//                 }
//             };

//             let name = field.name().to_string();

//             let mut data = Vec::new();

//             while let Some(chunk) = field.next().await {
//                 if let Ok(c) = chunk {
//                     data.extend_from_slice(&c);
//                 }
//             }

//             let value = String::from_utf8_lossy(&data).to_string();

//             match name.as_str() {
//                 "product_name" => result.product_name = value,
//                 "product_price" => {
//                     result.product_price = value.parse().unwrap_or(0.0);
//                 }
//                 // "product_image" => {
//                 //     result.product_image = Some(value);
//                 // }
//                 _ => {}
//             }
//         }

//         return HttpResponse::Ok().json(result);
//     }




//     HttpResponse::BadRequest().body("Unsupported content type")


//      // ================= SAVE DATABASE =================
//     match create_product_service(pool.get_ref(), result).await {

//         Ok(product) => HttpResponse::Ok().json(product),

//         Err(err) => HttpResponse::InternalServerError()
//             .body(err.to_string()),
//     }


// }



// pub async fn create_product(
//     pool: web::Data<MySqlPool>,
//     req: HttpRequest,
//     mut payload: Payload,
// ) -> impl Responder {

//     let content_type = req
//         .headers()
//         .get("content-type")
//         .and_then(|v| v.to_str().ok())
//         .unwrap_or("");

//     if !content_type.starts_with("application/json") {
//         return HttpResponse::BadRequest().json("JSON only");
//     }

//     let mut body = web::BytesMut::new();

//     while let Some(chunk) = payload.next().await {

//         let chunk = chunk.unwrap();

//         body.extend_from_slice(&chunk);
//     }

//     let value: serde_json::Value =
//         serde_json::from_slice(&body).unwrap();

//     let product = CreateProduct {

//         product_name: value["product_name"]
//             .as_str()
//             .unwrap_or("")
//             .to_string(),

//         product_price: value["product_price"]
//             .as_f64()
//             .unwrap_or(0.0),
//     };

//     match create_product_service(
//         pool.get_ref(),
//         &product,
//     )
//     .await
//     {

//         Ok(_) => {

//             HttpResponse::Ok().json(json!({
//                 "success":true,
//                 "message":"Create Success"
//             }))
//         }

//         Err(err) => {

//             HttpResponse::InternalServerError().json(json!({
//                 "success":false,
//                 "message":err.to_string()
//             }))
//         }

//     }
// }



pub async fn profile() -> HttpResponse {
    HttpResponse::Ok().body("GET profile")
}

pub async fn admin() -> HttpResponse {
    HttpResponse::Ok().body("CREATE admin")
}

pub async fn editor() -> HttpResponse {
    HttpResponse::Ok().body("UPDATE editor")
}

// pub async fn delete_product() -> HttpResponse {
//     HttpResponse::Ok().body("DELETE PRODUCT")
// }
// pub async fn get_products() -> HttpResponse {
//     HttpResponse::Ok().body("GET PRODUCTS")
// }

// pub async fn create_product() -> HttpResponse {
//     HttpResponse::Ok().body("CREATE PRODUCT")
// }

// pub async fn update_product() -> HttpResponse {
//     HttpResponse::Ok().body("UPDATE PRODUCT")
// }

// pub async fn delete_product() -> HttpResponse {
//     HttpResponse::Ok().body("DELETE PRODUCT")
// }



// use actix_multipart::Multipart;

// use actix_web::{
//     HttpRequest, HttpResponse, Responder, web,
//     cookie::{Cookie, SameSite},
// };

// use actix_web::web::Payload;

// // use bytes::BytesMut;
// // use serde_json::json;
// use futures_util::StreamExt;




// use sqlx::MySqlPool;

// // use crate::models::product::CreateProduct;

// use crate::services::product_service::{
//     // create_product_service,
//     get_products_service,
// };


// // use serde::Deserialize;

// // #[derive(Deserialize)]
// // pub struct FormData {
// //     name_album: String,
// //     content_album: String,
// // }


// // use serde::Serialize;

// // #[derive(Debug, Serialize)]
// // pub struct ProductInput {
// //     pub product_name: String,
// //     pub product_price: f64,
// //     pub product_image: Option<String>,
// // }


// pub async fn get_products(
//   pool: web::Data<MySqlPool>
// ) -> impl Responder {

//     match get_products_service(
//         pool.get_ref(),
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


// pub async fn set_cookie(req: HttpRequest) -> HttpResponse {
//     let role = req.match_info().get("role").unwrap_or("Guest");

//     HttpResponse::Ok()
//         .cookie(
//             Cookie::build("role", role.to_string())
//                 .path("/")
//                 .http_only(true)
//                 .same_site(SameSite::Lax)
//                 .finish(),
//         )
//         .body(format!("Login as {}", role))
// }


// // pub async fn set_cookie() -> impl Responder {

// //     let ij = "sadasd";

// //     HttpResponse::Ok()
// //         .cookie(
// //             Cookie::build("token", ij)
// //                 .http_only(true)
// //                 .secure(false) // localhost
// //                 .same_site(SameSite::Lax)
// //                 .path("/")
// //                 .finish(),
// //         )
// //         .body("Login success")
// // }


// pub async fn put_products(
//     req: HttpRequest,
//     mut payload: Payload,
// ) -> impl Responder {

//     let content_type = req
//         .headers()
//         .get("content-type")
//         .and_then(|v| v.to_str().ok())
//         .unwrap_or("");


//        if content_type.is_empty() {
//                return HttpResponse::Ok().json("content_type is empty");
//       }
//       if content_type.starts_with("application/json") {
//             let mut body = web::BytesMut::new();

//         while let Some(chunk) = payload.next().await {
//             let chunk = chunk.unwrap();
//             body.extend_from_slice(&chunk);
//         }

//         let value: serde_json::Value =
//             serde_json::from_slice(&body).unwrap();

//         let product_name = value["product_name"]
//             .as_str()
//             .unwrap_or("");

//         let product_price = value["product_price"]
//             .as_f64()
//             .unwrap_or(0.0);

//         println!("Name: {}", product_name);
//         println!("Price: {}", product_price);

//         // return HttpResponse::Ok().json(value);

           

               
//             //    let mut body = web::BytesMut::new();

//             //     while let Some(chunk) = payload.next().await {
//             //         let chunk = chunk.unwrap();
//             //         body.extend_from_slice(&chunk);
//             //     }

//             //     println!("{}", String::from_utf8_lossy(&body));

//                 return HttpResponse::Ok().json("application/json");

//       }


//         if content_type.starts_with("application/x-www-form-urlencoded") {
//             let mut body = web::BytesMut::new();

//             while let Some(chunk) = payload.next().await {
//                 let chunk = chunk.unwrap();
//                 body.extend_from_slice(&chunk);
//             }

//             let value: serde_json::Value =
//                 serde_urlencoded::from_bytes(&body).unwrap();

//             let product_name = value["product_name"]
//                 .as_str()
//                 .unwrap_or("");

//             let product_price = value["product_price"]
//                 .as_str()
//                 .unwrap_or("0")
//                 .parse::<f64>()
//                 .unwrap_or(0.0);

//             println!("Name: {}", product_name);
//             println!("Price: {}", product_price);

//             // return HttpResponse::Ok().json(value);
            

//             // let mut body = web::BytesMut::new();

//             // while let Some(chunk) = payload.next().await {
//             //     body.extend_from_slice(&chunk.unwrap());
//             // }
//             return HttpResponse::Ok().json("application/x-www-form-urlencoded");
//       }


//       if content_type.starts_with("multipart/form-data") {

//                 use std::fs;
//                 use uuid::Uuid;
//                 use serde_json::json;

//                 const UPLOAD_DIR: &str = "./uploads/";

//                 fs::create_dir_all(UPLOAD_DIR).ok();

//                 let mut multipart = Multipart::new(req.headers(), payload);

//                 let mut product_name = String::new();
//                 let mut product_price: f64 = 0.0;

//                 // ✅ chỉ nhận file đúng field
//                 let mut product_image_buffer: Option<(String, Vec<u8>)> = None;

//                 while let Some(item) = multipart.next().await {

//                     let mut field = match item {
//                         Ok(f) => f,
//                         Err(e) => {
//                             eprintln!("multipart error: {:?}", e);
//                             continue;
//                         }
//                     };

//                     let name = field.name().to_string();

//                     // ================= FILE =================
//                     let is_file = field
//                         .content_disposition()
//                         .get_filename()
//                         .is_some();

//                     if is_file && name == "product_image" {

//                         let mut data = Vec::new();

//                         while let Some(chunk) = field.next().await {
//                             if let Ok(bytes) = chunk {
//                                 data.extend_from_slice(&bytes);
//                             }
//                         }

//                         // 👉 buffer ONLY product_image
//                         if let Some(filename) = field
//                             .content_disposition()
//                             .get_filename()
//                         {
//                             product_image_buffer = Some((filename.to_string(), data));
//                         }

//                         continue;
//                     }

//                     // ================= TEXT =================
//                     let mut data = Vec::new();

//                     while let Some(chunk) = field.next().await {
//                         if let Ok(bytes) = chunk {
//                             data.extend_from_slice(&bytes);
//                         }
//                     }

//                     let value = String::from_utf8_lossy(&data).to_string();

//                     match name.as_str() {
//                         "product_name" => product_name = value,
//                         "product_price" => {
//                             product_price = value.parse().unwrap_or(0.0);
//                         }
//                         _ => {}
//                     }
//                 }

//                 // ================= VALIDATION =================
//                 if product_name.trim().is_empty() || product_price <= 0.0 {
//                     return HttpResponse::BadRequest()
//                         .body("Invalid product data - NO FILE SAVED");
//                 }

//                 // ================= SAVE FILE ONLY IF VALID =================
//                 let mut saved_file: Option<String> = None;

//                 if let Some((filename, data)) = product_image_buffer {

//                     let ext = filename.split('.').last().unwrap_or("jpg");
//                     let file_name = format!("{}.{}", Uuid::new_v4(), ext);
//                     let file_path = format!("{}{}", UPLOAD_DIR, file_name);

//                     if let Err(e) = fs::write(&file_path, data) {
//                         return HttpResponse::InternalServerError()
//                             .body(format!("file save error: {}", e));
//                     }

//                     saved_file = Some(file_name);
//                 }

//                 // ================= RESPONSE =================
//                 return HttpResponse::Ok().json(json!({
//                     "product_name": product_name,
//                     "product_price": product_price,
//                     "product_image": saved_file
//                 }));
//     }










    

        //     if content_type.starts_with("multipart/form-data") {

        //     use std::fs;
        //     use std::io::Write;
        //     use uuid::Uuid;
        //     use serde_json::json;

        //     const UPLOAD_DIR: &str = "./uploads/";

        //     fs::create_dir_all(UPLOAD_DIR).ok();

        //     let mut multipart = Multipart::new(req.headers(), payload);

        //     let mut product_name = String::new();
        //     let mut product_price: f64 = 0.0;
        //     let mut product_image: Option<String> = None;

        //     while let Some(item) = multipart.next().await {

        //         let mut field = match item {
        //             Ok(f) => f,
        //             Err(e) => {
        //                 eprintln!("multipart error: {:?}", e);
        //                 continue;
        //             }
        //         };

        //         let name = field.name().to_string();

        //         // ================= FILE =================
        //         if let Some(filename) = field
        //             .content_disposition()
        //             .get_filename()
        //         {
        //             let ext = filename.split('.').last().unwrap_or("jpg");

        //             let file_name = format!("{}.{}", Uuid::new_v4(), ext);
        //             let file_path = format!("{}{}", UPLOAD_DIR, file_name);

        //             let mut file = match fs::File::create(&file_path) {
        //                 Ok(f) => f,
        //                 Err(e) => {
        //                     eprintln!("file create error: {:?}", e);
        //                     continue;
        //                 }
        //             };

        //             while let Some(chunk) = field.next().await {
        //                 if let Ok(bytes) = chunk {
        //                     let _ = file.write_all(&bytes);
        //                 }
        //             }

        //             if name == "product_image" {
        //                 product_image = Some(file_name);
        //             }

        //             continue;
        //         }

        //         // ================= TEXT =================
        //         let mut data = Vec::new();

        //         while let Some(chunk) = field.next().await {
        //             if let Ok(bytes) = chunk {
        //                 data.extend_from_slice(&bytes);
        //             }
        //         }

        //         let value = String::from_utf8_lossy(&data).to_string();

        //         match name.as_str() {
        //             "product_name" => product_name = value,
        //             "product_price" => {
        //                 product_price = value.parse().unwrap_or(0.0);
        //             }
        //             "product_image" => {
        //                 product_image = Some(value);
        //             }
        //             _ => {}
        //         }
        //     }

        //     return HttpResponse::Ok().json(json!({
        //         "product_name": product_name,
        //         "product_price": product_price,
        //         "product_image": product_image
        //     }));
        // }


        // if content_type.starts_with("multipart/form-data") {
            
                
    
            // let mut multipart = Multipart::new(req.headers(), payload);

            // while let Some(item) = multipart.next().await {

            //     // let mut field = item.unwrap();
            //      let mut field = match item {
            //         Ok(f) => f,
            //         Err(_) => continue,
            //     };

            //     let name = field.name().to_string();

            //     let mut data = Vec::new();

            //     while let Some(chunk) = field.next().await {
            //         data.extend_from_slice(&chunk.unwrap());
            //     }

            //     let value = String::from_utf8_lossy(&data);

            //     println!("{} = {}", name, value);
            // }





            // let mut multipart = Multipart::new(req.headers(), payload);

            // while let Some(item) = multipart.next().await {

            //     let mut field = item.unwrap();

            //     println!("{}", field.name());

            //     let mut data = Vec::new();

            //     while let Some(chunk) = field.next().await {
            //         data.extend_from_slice(&chunk.unwrap());
            //     }

            //     println!("{}", String::from_utf8_lossy(&data));
            // }


    //        return HttpResponse::Ok().json("multipart/form-data");
    //   }

//      HttpResponse::BadRequest().body("Unsupported content type")


// }


// pub async fn put_products(
//     req: HttpRequest,
//     mut payload: Payload,
// ) -> impl Responder {

//     let content_type = req
//         .headers()
//         .get("content-type")
//         .and_then(|v| v.to_str().ok())
//         .unwrap_or("");

//     println!("Content-Type = {}", content_type);

//     // ================= JSON =================
//     if content_type.starts_with("application/json") {

//         let mut body = web::BytesMut::new();

//         while let Some(chunk) = payload.next().await {
//             if let Ok(c) = chunk {
//                 body.extend_from_slice(&c);
//             }
//         }

//         let v: serde_json::Value =
//             serde_json::from_slice(&body).unwrap();

//         let result = ProductInput {
//             product_name: v["product_name"].as_str().unwrap_or("").to_string(),
//             product_price: v["product_price"].as_f64().unwrap_or(0.0),
//             product_image: v.get("product_image").and_then(|x| x.as_str()).map(|s| s.to_string()),
//         };

//         return HttpResponse::Ok().json(result);
//     }

//     // ================= FORM =================
//     if content_type.starts_with("application/x-www-form-urlencoded") {

//         let mut body = web::BytesMut::new();

//         while let Some(chunk) = payload.next().await {
//             if let Ok(c) = chunk {
//                 body.extend_from_slice(&c);
//             }
//         }

//         let v: serde_json::Value =
//             serde_urlencoded::from_bytes(&body).unwrap();

//         let result = ProductInput {
//             product_name: v["product_name"].as_str().unwrap_or("").to_string(),
//             product_price: v["product_price"]
//                 .as_str()
//                 .unwrap_or("0")
//                 .parse::<f64>()
//                 .unwrap_or(0.0),
//             product_image: v.get("product_image").and_then(|x| x.as_str()).map(|s| s.to_string()),
//         };

//         return HttpResponse::Ok().json(result);
//     }

//     // ================= MULTIPART =================
//     if content_type.starts_with("multipart/form-data") {

//         let mut multipart = Multipart::new(req.headers(), payload);

//         let mut result = ProductInput {
//             product_name: String::new(),
//             product_price: 0.0,
//             product_image: None,
//         };

//         while let Some(item) = multipart.next().await {

//             let mut field = match item {
//                 Ok(f) => f,
//                 Err(e) => {
//                     eprintln!("multipart error: {:?}", e);
//                     continue;
//                 }
//             };

//             let name = field.name().to_string();

//             let mut data = Vec::new();

//             while let Some(chunk) = field.next().await {
//                 if let Ok(c) = chunk {
//                     data.extend_from_slice(&c);
//                 }
//             }

//             let value = String::from_utf8_lossy(&data).to_string();

//             match name.as_str() {
//                 "product_name" => result.product_name = value,
//                 "product_price" => {
//                     result.product_price = value.parse().unwrap_or(0.0);
//                 }
//                 "product_image" => {
//                     result.product_image = Some(value);
//                 }
//                 _ => {}
//             }
//         }

//         return HttpResponse::Ok().json(result);
//     }

//     HttpResponse::BadRequest().body("Unsupported content type")
// }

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

// pub async fn post_products(
//     mut payload: Payload,
// ) -> impl Responder {

//     while let Some(item) = payload.next().await {

//         match item {
//             Ok(bytes) => {
//                 println!("{:?}", bytes);
//             }
//             Err(e) => {
//                 return HttpResponse::BadRequest()
//                     .body(e.to_string());
//             }
//         }
//     }

//     HttpResponse::Ok().json("success")
// }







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