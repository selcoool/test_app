
use actix_web::{web, HttpResponse};
use crate::handlers::product_handler::*;
use crate::middleware::role_middleware::JwtMiddleware;

pub fn product_routes(cfg: &mut web::ServiceConfig) {
    cfg
        // HOME
        .service(
            web::resource("/")
                .route(web::get().to(|| async {
                    println!("HOME");
                    HttpResponse::Ok().body("WELCOME HOME")
                })),
        )

        // LOGIN (public)
        .route("/login", web::get().to(login))
  

        .service(
            web::scope("/ok")
                .wrap(JwtMiddleware)
                .route("/{id}", web::get().to(create_product1))
        )



        .service(
        web::scope("")
            .wrap(JwtMiddleware)
            .route("/{id}", web::get().to(create_product))
    )

        // /ok/1
       


     


        // PROTECTED ROUTES
        .service(
            web::scope("")
                .wrap(JwtMiddleware)
                // .route("/create_product", web::post().to(create_product))
                .route("/get_products", web::get().to(get_products))
                .route("/profile", web::get().to(profile))
                .route("/admin", web::get().to(admin))
                .route("/editor", web::get().to(editor)),
        )


      

   

        .default_service(
        web::route().to(|| async {
            HttpResponse::NotFound().body("404 - Not Found")
        }),
        );
}





// use actix_web::{web};

// use crate::handlers::product_handler::*;
// use crate::middleware::rbac::Rbac;
// use crate::role::Role;

// pub fn product_routes(cfg: &mut web::ServiceConfig) {

//     // =========================
//     // PUBLIC
//     // =========================
//     cfg.service(
//         web::resource("/")
//             .route(web::get().to(|| async {
//                 "HOME"
//             }))
//     );

//     // =========================
//     // LOGIN (set cookie role)
//     // =========================
//     cfg.service(
//         web::resource("/login/{role}")
//             .route(web::get().to(login))
//     );

//     // =========================
//     // PRODUCTS (USER+)
//     // =========================
//     cfg.service(
//         web::resource("/products")
//             .wrap(Rbac::new(Role::User))
//             .route(web::get().to(get_products))
//             .route(web::post().to(create_product))
//     );

//     // =========================
//     // PRODUCT DETAIL (EDITOR+)
//     // =========================
//     cfg.service(
//         web::resource("/products/{id}")
//             .wrap(Rbac::new(Role::Editor))
//             .route(web::put().to(update_product))
//             .route(web::delete().to(delete_product))
//     );

//     // =========================
//     // ADMIN AREA
//     // =========================
//     cfg.service(
//         web::resource("/admin")
//             .wrap(Rbac::new(Role::Admin))
//             .route(web::get().to(|| async {
//                 "ADMIN DASHBOARD"
//             }))
//     );

//     // =========================
//     // 404
//     // =========================
//     cfg.default_service(
//         web::route().to(|| async {
//             "404 NOT FOUND"
//         })
//     );
// }







// use actix_web::web;

// use crate::{auth, handlers, middleware::rbac::Rbac};

// pub fn product_routes(cfg: &mut web::ServiceConfig) {

//     // AUTH
//     cfg.service(
//         web::resource("/register")
//             .route(web::post().to(auth::register))
//     );

//     cfg.service(
//         web::resource("/login")
//             .route(web::post().to(auth::login))
//     );

//     // USER
//     cfg.service(
//         web::resource("/user")
//             .wrap(Rbac::new("User"))
//             .route(web::get().to(handlers::user_api))
//     );

//     // EDITOR
//     cfg.service(
//         web::resource("/editor")
//             .wrap(Rbac::new("Editor"))
//             .route(web::get().to(handlers::editor_api))
//     );

//     // ADMIN
//     cfg.service(
//         web::resource("/admin")
//             .wrap(Rbac::new("Admin"))
//             .route(web::get().to(handlers::admin_api))
//     );
// }


// use actix_web::{web};

// use crate::handlers::product_handler::*;
// use crate::middleware::rbac::Rbac;
// use crate::role::Role;

// pub fn product_routes(cfg: &mut web::ServiceConfig) {

//     // =========================
//     // PUBLIC
//     // =========================
//     cfg.service(
//         web::resource("/")
//             .route(web::get().to(|| async {
//                 "HOME"
//             }))
//     );

//     // =========================
//     // LOGIN (set cookie role)
//     // =========================
//     cfg.service(
//         web::resource("/login/{role}")
//             .route(web::get().to(login))
//     );

//     // =========================
//     // PRODUCTS (USER+)
//     // =========================
//     cfg.service(
//         web::resource("/products")
//             .wrap(Rbac::new(Role::User))
//             .route(web::get().to(get_products))
//             .route(web::post().to(create_product))
//     );

//     // =========================
//     // PRODUCT DETAIL (EDITOR+)
//     // =========================
//     cfg.service(
//         web::resource("/products/{id}")
//             .wrap(Rbac::new(Role::Editor))
//             .route(web::put().to(update_product))
//             .route(web::delete().to(delete_product))
//     );

//     // =========================
//     // ADMIN AREA
//     // =========================
//     cfg.service(
//         web::resource("/admin")
//             .wrap(Rbac::new(Role::Admin))
//             .route(web::get().to(|| async {
//                 "ADMIN DASHBOARD"
//             }))
//     );

//     // =========================
//     // 404
//     // =========================
//     cfg.default_service(
//         web::route().to(|| async {
//             "404 NOT FOUND"
//         })
//     );
// }


// use actix_web::{
//     web,
//     HttpResponse,
// };

// use crate::handlers::product_handler::*;
// use crate::middleware::rbac::Rbac;
// use crate::role::Role;

// pub fn product_routes(cfg: &mut web::ServiceConfig) {

//     // =========================
//     // HOME (PUBLIC)
//     // =========================
//     cfg.service(
//         web::resource("/")
//             .route(web::get().to(|| async {
//                 println!("HOME");
//                 HttpResponse::Ok().body("WELCOME HOME")
//             }))
//     );

//     // =========================
//     // TEST HANDLER (RBAC PER METHOD)
//     // =========================

//     // GET → USER+
//     cfg.route(
//         "/test_handler",
//         web::get()
//             .to(get_products)
//     );

//     // PUT → EDITOR+
//     cfg.route(
//         "/test_handler",
//         web::put()
//             .to(put_products)
//     );

//     // POST → ADMIN ONLY
//     cfg.route(
//         "/test_handler",
//         web::post()
//             .to(set_cookie)
//     );

//     // 👉 GẮN RBAC SAU (CÁCH ĐÚNG LÀ WRAP SERVICE, KHÔNG WRAP ROUTE)
//     cfg.service(
//         web::resource("/test_handler_rbac")
//             .route(web::get().to(get_products).wrap(Rbac::new(Role::User)))
//             .route(web::put().to(put_products).wrap(Rbac::new(Role::Editor)))
//             .route(web::post().to(set_cookie).wrap(Rbac::new(Role::Admin)))
//     );

//     // =========================
//     // PRODUCTS
//     // =========================
//     cfg.service(
//         web::resource("/products")
//             .route(web::get().to(|| async {
//                 println!("READ");
//                 HttpResponse::Ok().body("READ")
//             }))
//             .route(web::post().to(|| async {
//                 println!("CREATE");
//                 HttpResponse::Ok().body("CREATE")
//             }))
//     );

//     // =========================
//     // PRODUCT BY ID
//     // =========================
//     cfg.service(
//         web::resource("/products/{id}")
//             .route(web::get().to(|| async {
//                 println!("READ ONE");
//                 HttpResponse::Ok().body("READ ONE")
//             }))
//             .route(web::delete().to(|| async {
//                 println!("DELETE ONE");
//                 HttpResponse::Ok().body("DELETE ONE")
//             }))
//             .route(web::put().to(|| async {
//                 println!("UPDATE ONE");
//                 HttpResponse::Ok().body("UPDATE ONE")
//             }))
//     );

//     // =========================
//     // 404
//     // =========================
//     cfg.default_service(
//         web::route().to(|| async {
//             HttpResponse::NotFound().body("404 - Not Found")
//         })
//     );
// }














// // use actix_web::web;

// // use crate::handlers::product_handler;

// // pub fn product_routes(cfg: &mut web::ServiceConfig) {

// //     cfg
// //     .service(
// //            web::resource("/images")
// //             .route(web::delete().to(image_handler::delete_image))
// //     );
// // }


// use actix_web::{
//     web,
//     HttpResponse,
// };


// // use crate::handlers::product_handler::{
// //     // create_product,
// //     get_products,
// //     post_products,
// //     put_products,
// // };

// use crate::handlers::product_handler::*;



// // use crate::handlers::product_handler;

// pub fn product_routes(cfg: &mut web::ServiceConfig) {
//     cfg
//         .service(
//             web::resource("/")
//                 .route(web::get().to(|| async {
//                     println!("HOME");

//                     HttpResponse::Ok().body("WELCOME HOME")
//                 }))
//         )

//         // .service(
//         //     web::resource("/test_handler")
//         //         .route(web::get().to(get_products))
//         //         // .route(web::post().to(post_products))
//         //         .route(web::put().to(put_products))
//         //        .route(web::post().to(set_cookie))
//         // )

        
    
//         .service(
            
//             web::resource("/products")
//                 .route(
//                     web::get().to(|| async {
//                         println!("READ");

//                         HttpResponse::Ok().body("READ")
//                     })
//                 )
//                 .route(
//                     web::post().to(|| async {
//                         println!("CREATE");

//                         HttpResponse::Ok().body("CREATE")
//                     })
//                 )
//         )
//         .service(
//             web::resource("/products/{id}")
//                 .route(
//                     web::get().to(|| async {
//                         println!("READ ONE");

//                         HttpResponse::Ok().body("READ ONE")
//                     })
//                 )
//                 .route(
//                     web::delete().to(|| async {
//                         println!("DELETE ONE");

//                         HttpResponse::Ok().body("DELETE ONE")
//                     })
//                 )
//                  .route(
//                     web::put().to(|| async {
//                         println!("UPDATE ONE");

//                         HttpResponse::Ok().body("UPDATE ONE")
//                     })
//                 )
               
//         )
//          .default_service(
//             web::route().to(|| async {
//                 HttpResponse::NotFound().body("404 - Not Found")
//             })
//         );
// }