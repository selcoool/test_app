// use actix_web::web;

// use crate::handlers::product_handler;

// pub fn product_routes(cfg: &mut web::ServiceConfig) {

//     cfg
//     .service(
//            web::resource("/images")
//             .route(web::delete().to(image_handler::delete_image))
//     );
// }


use actix_web::{
    web,
    HttpResponse,
};


// use crate::handlers::product_handler::{
//     // create_product,
//     get_products,
//     post_products,
//     put_products,
// };

use crate::handlers::product_handler::*;



// use crate::handlers::product_handler;

pub fn product_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .service(
            web::resource("/")
                .route(web::get().to(|| async {
                    println!("HOME");

                    HttpResponse::Ok().body("WELCOME HOME")
                }))
        )

        .service(
            web::resource("/test_handler")
                .route(web::get().to(get_products))
                .route(web::post().to(post_products))
                .route(web::put().to(put_products))
        )
    
        .service(
            
            web::resource("/products")
                .route(
                    web::get().to(|| async {
                        println!("READ");

                        HttpResponse::Ok().body("READ")
                    })
                )
                .route(
                    web::post().to(|| async {
                        println!("CREATE");

                        HttpResponse::Ok().body("CREATE")
                    })
                )
        )
        .service(
            web::resource("/products/{id}")
                .route(
                    web::get().to(|| async {
                        println!("READ ONE");

                        HttpResponse::Ok().body("READ ONE")
                    })
                )
                .route(
                    web::delete().to(|| async {
                        println!("DELETE ONE");

                        HttpResponse::Ok().body("DELETE ONE")
                    })
                )
                 .route(
                    web::put().to(|| async {
                        println!("UPDATE ONE");

                        HttpResponse::Ok().body("UPDATE ONE")
                    })
                )
               
        )
         .default_service(
            web::route().to(|| async {
                HttpResponse::NotFound().body("404 - Not Found")
            })
        );
}