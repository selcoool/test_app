mod connections {
    pub mod database;
}

mod models {
    pub mod product;
}

mod handlers {
    pub mod product_handler;
}

mod middleware {
    pub mod role_middleware;
}

mod auth {
    pub mod role_auth;
}

mod repositories {
    pub mod product_repository;
}

mod routes {
    pub mod product_route;
}

mod services {
    pub mod product_service;
}



use actix_files::Files;
use actix_web::{
    web,
    App,
    HttpServer,
};

use connections::database::connect_db;
use routes::product_route::product_routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    let pool = connect_db().await;

    println!("SERVER RUNNING");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(
                Files::new("/uploads", "./uploads")
            )
            .configure(product_routes)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

// mod connections {
//     pub mod database;
// }


// mod handlers {
//     pub mod product_handler;
// }

// mod repositories {
//     pub mod product_repository;
// }

// mod routes {
//     pub mod product_route;
// }

// mod services {
//     pub mod product_service;
// }


// use actix_web::{
//     web,
//     App,
//     HttpServer,
// };

// use connections::database::connect_db;
// use routes::product_route;

// #[actix_web::main]

// async fn main() -> std::io::Result<()> {

//     let pool = connect_db().await;

//     println!("SERVER RUNNING");

//     HttpServer::new(move || {

//         App::new()

//             .app_data(
//                 web::Data::new(pool.clone())
//             )

//             .configure(product_route)

           
//     })

//     .bind(("127.0.0.1", 8080))?

//     .run()

//     .await
// }