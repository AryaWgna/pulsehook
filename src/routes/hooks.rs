use laravel::prelude::*;

use crate::http::handlers::webhook_ingests;

pub fn routes(route: &mut Router) {
    route.any("/hooks/{token}", webhook_ingests::store);
}
