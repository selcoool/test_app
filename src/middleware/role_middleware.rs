use actix_web::{
    body::EitherBody,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpResponse, HttpMessage,
};
use futures_util::future::{ok, LocalBoxFuture, Ready};
use std::{rc::Rc, task::{Context, Poll}};
// use serde_json::json;
use crate::auth::role_auth::verify_token;

pub struct JwtMiddleware;

impl<S, B> Transform<S, ServiceRequest> for JwtMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = JwtMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(JwtMiddlewareService {
            service: Rc::new(service),
        })
    }
}

pub struct JwtMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for JwtMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
        self.service.poll_ready(cx)
    }

    // fn call(&self, mut req: ServiceRequest) -> Self::Future {
    fn call(&self, req: ServiceRequest)-> Self::Future {
        let service = self.service.clone();

        Box::pin(async move {
            let auth = req.headers().get("Authorization");

            if auth.is_none() {
                return Ok(req.into_response(
                    HttpResponse::Unauthorized()
                        .body("No token")
                        .map_into_right_body(),
                ));

                //  let res = HttpResponse::Forbidden().json(json!({
                //     "success": false,
                //     "message": "đaaaaa"
                //    }));

                //    return Ok(req.into_response(res.map_into_right_body()));
            }

            let token = auth.unwrap().to_str().unwrap().replace("Bearer ", "");

            match verify_token(&token) {
                Some(claims) => {


                //    dbg!(&claims);
                    req.extensions_mut().insert(claims);
                    
                    
                }
                None => {

                //      let res = HttpResponse::Forbidden().json(json!({
                //     "success": false,
                //     "message": "đaaaaa"
                //    }));

                //    return Ok(req.into_response(res.map_into_right_body()));

                    return Ok(req.into_response(
                       HttpResponse::Unauthorized()
                            .body("Invalid token")
                            .map_into_right_body(),
                    ));
                }

                // dbg!(claims);
            }

            let res = service.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}



// use actix_web::{
//     dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
//     body::EitherBody,
//     Error, HttpResponse,
// };

// use futures_util::future::{ok, Ready, LocalBoxFuture};
// use std::rc::Rc;

// use crate::role::Role;

// #[derive(Clone)]
// pub struct Rbac {
//     pub min_role: Role,
// }

// impl Rbac {
//     pub fn new(min_role: Role) -> Self {
//         Self { min_role }
//     }
// }

// pub struct RbacMiddleware<S> {
//     service: Rc<S>,
//     min_role: Role,
// }

// impl<S, B> Transform<S, ServiceRequest> for Rbac
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<EitherBody<B>>;
//     type Error = Error;
//     type Transform = RbacMiddleware<S>;
//     type InitError = ();
//     type Future = Ready<Result<Self::Transform, Self::InitError>>;

//     fn new_transform(&self, service: S) -> Self::Future {
//         ok(RbacMiddleware {
//             service: Rc::new(service),
//             min_role: self.min_role.clone(),
//         })
//     }
// }

// impl<S, B> Service<ServiceRequest> for RbacMiddleware<S>
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<EitherBody<B>>;
//     type Error = Error;
//     type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

//     forward_ready!(service);

//     fn call(&self, req: ServiceRequest) -> Self::Future {
//         let service = self.service.clone();
//         let min_role = self.min_role.clone();

//         Box::pin(async move {

//             let role_str = req
//                 .cookie("role")
//                 .map(|c| c.value().to_string())
//                 .unwrap_or("Guest".to_string());

//             let user_role = Role::from_str(&role_str);

//             if user_role < min_role {
//                 return Ok(req.into_response(
//                     HttpResponse::Forbidden()
//                         .body("⛔ Không đủ quyền")
//                         .map_into_right_body(),
//                 ));
//             }

//             let res = service.call(req).await?;
//             Ok(res.map_into_left_body())
//         })
//     }
// }










// use actix_web::{
//     dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
//     body::EitherBody,
//     Error, HttpResponse,
// };

// use futures_util::future::{ok, Ready, LocalBoxFuture};
// use std::rc::Rc;

// use crate::role::Role;

// #[derive(Clone)]
// pub struct Rbac {
//     pub min_role: Role,
// }

// impl Rbac {
//     pub fn new(min_role: Role) -> Self {
//         Self { min_role }
//     }
// }

// pub struct RbacMiddleware<S> {
//     service: Rc<S>,
//     min_role: Role,
// }

// impl<S, B> Transform<S, ServiceRequest> for Rbac
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<EitherBody<B>>;
//     type Error = Error;
//     type Transform = RbacMiddleware<S>;
//     type InitError = ();
//     type Future = Ready<Result<Self::Transform, Self::InitError>>;

//     fn new_transform(&self, service: S) -> Self::Future {
//         ok(RbacMiddleware {
//             service: Rc::new(service),
//             min_role: self.min_role.clone(),
//         })
//     }
// }

// impl<S, B> Service<ServiceRequest> for RbacMiddleware<S>
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<EitherBody<B>>;
//     type Error = Error;
//     type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

//     forward_ready!(service);

//     fn call(&self, req: ServiceRequest) -> Self::Future {
//         let service = self.service.clone();
//         let min_role = self.min_role.clone();

//         Box::pin(async move {

//             // 🍪 get role
//             let role_str = req
//                 .cookie("role")
//                 .map(|c| c.value().to_string())
//                 .unwrap_or("Guest".to_string());

//             let user_role = Role::from_str(&role_str);

//             // ❌ forbidden
//             if user_role < min_role {
//                 return Ok(req.into_response(
//                     HttpResponse::Forbidden()
//                         .body("⛔ Không đủ quyền")
//                         .map_into_right_body(),
//                 ));
//             }

//             // ✅ pass request (FIX QUAN TRỌNG)
//             let res = service.call(req).await?;

//             Ok(res.map_into_left_body())
//         })
//     }
// }

// use actix_web::{
//     dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
//     Error, HttpResponse,
// };
// use futures_util::future::{ok, Ready, LocalBoxFuture};
// use std::rc::Rc;

// use crate::role::Role;

// #[derive(Clone)]
// pub struct Rbac {
//     pub min_role: Role,
// }

// impl Rbac {
//     pub fn new(min_role: Role) -> Self {
//         Self { min_role }
//     }
// }

// pub struct RbacMiddleware<S> {
//     service: Rc<S>,
//     min_role: Role,
// }

// impl<S, B> Transform<S, ServiceRequest> for Rbac
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<B>;
//     type Error = Error;
//     type Transform = RbacMiddleware<S>;
//     type InitError = ();
//     type Future = Ready<Result<Self::Transform, Self::InitError>>;

//     fn new_transform(&self, service: S) -> Self::Future {
//         ok(RbacMiddleware {
//             service: Rc::new(service),
//             min_role: self.min_role.clone(),
//         })
//     }
// }

// impl<S, B> Service<ServiceRequest> for RbacMiddleware<S>
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<B>;
//     type Error = Error;
//     type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

//     forward_ready!(service);

//     fn call(&self, req: ServiceRequest) -> Self::Future {
//         let service = self.service.clone();
//         let min_role = self.min_role.clone();

//         Box::pin(async move {

//             // 🍪 lấy role từ cookie
//             let role_str = req
//                 .cookie("role")
//                 .map(|c| c.value().to_string())
//                 .unwrap_or("Guest".to_string());

//             let user_role = Role::from_str(&role_str);

//             // ❌ check quyền
//             if user_role < min_role {
//                 return Ok(req.into_response(
//                     HttpResponse::Forbidden()
//                         .body("⛔ Không đủ quyền")
//                         .map_into_right_body(),
//                 ));
//             }

//             service.call(req).await
//         })
//     }
// }