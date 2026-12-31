use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

use bimage_boarb::db;

#[tokio::main]
async fn main() {
    // Just terminate if the user provided an invalid address.
    // Unset is fine; default to 127.0.0.1:303.
    let listen_addr = match env::var("LISTEN_ADDR") {
        Ok(addr) => addr
            .parse::<SocketAddr>()
            .unwrap_or_else(|e| panic!("Invalid $LISTEN_ADDR env var: {addr:?}: {e}")),
        Err(env::VarError::NotPresent) => {
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 3030)
        }
        Err(e) => panic!("Invalid $LISTEN_ADDR env var: {e}"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();
    let db_name = db::get_default_db_name();
    let pool = db::make_pool(db_name).await;

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migration");

    let all_routes = bimage_boarb::routes(pool);

    tracing::info!("Listening on {listen_addr} ...");
    warp::serve(all_routes).run(listen_addr).await;
}
