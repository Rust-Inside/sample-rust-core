use crate::{
    api::{
        get_me,
        types::{Me, RpcContext},
    },
    storage,
};
use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::get,
    Extension, Json,
};

#[rustfmt::skip]
#[path = "generated/routes.rs"]
mod rpc;

async fn authenticate(
    State(expected): State<String>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        != Some(&expected)
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    request
        .extensions_mut()
        .insert(rpc::Principal("martin".into()));
    Ok(next.run(request).await)
}

// v0.2 clients use the GET route and camelCase JSON fields.
async fn legacy_profile(Extension(user): Extension<rpc::Principal>) -> Json<Me> {
    Json(get_me(RpcContext {
        principal: user.0,
        request_id: uuid::Uuid::new_v4().to_string(),
    }))
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    report_sample_store::config::load_env_file()?;
    serve()
}

#[tokio::main]
async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("SAMPLE_API_TOKEN").unwrap_or_default();
    if token.trim().is_empty() {
        return Err("Set a nonempty SAMPLE_API_TOKEN".into());
    }
    let media = report_sample_store::media::routes(|user: rpc::Principal| user.0)?;
    storage::initialize()?;
    let app = rpc::router()
        .merge(media)
        .route("/v1/me", get(legacy_profile))
        .route(
            "/v1/report-feed",
            get(|Extension(user): Extension<rpc::Principal>| report_sample_store::feed(user.0)),
        )
        .layer(middleware::from_fn_with_state(
            format!("Bearer {token}"),
            authenticate,
        ));
    let bind = std::env::var("RUST_INSIDE_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(bind).await?;
    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
