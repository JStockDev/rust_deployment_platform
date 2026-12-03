use migration::{Migrator, MigratorTrait};
use openid::Client as OpenIDClient;
use rand::{SeedableRng, rngs::{StdRng, SysRng}};
use reqwest::Client as HttpClient;
use sea_orm::{Database, DatabaseConnection};
use serde::Deserialize;
use std::env;
use tokio::net::TcpListener;
use redis::{Client as RedisClient, aio::MultiplexedConnection};

use crate::{auth::oauth, error::CodeError};

mod auth;
mod error;
mod router;
mod db;

#[tokio::main()]
async fn main() -> Result<(), CodeError> {
    if cfg!(debug_assertions) {
        dotenvy::dotenv()?;
    }

    let addr = env::var("ADDRESS")?;
    let listener = TcpListener::bind(addr).await?;

    let redis = RedisClient::open(env::var("REDIS_URL")?)?;
    let redis_con = redis.get_multiplexed_async_connection().await?;

    let db: DatabaseConnection = Database::connect(env::var("DATABASE_URL")?).await?;
    Migrator::up(&db, None).await?;

    let http_client = HttpClient::new();
    let openid_client = oauth::build_client(http_client.clone()).await?;
    
     let jwt_secret = env::var("JWT_SECRET").unwrap().into_bytes();

    let state = RouterState {
        redis: redis_con,
        db,
        base_url: env::var("BASE_ADDRESS")?,
        http_client,
        openid_client,
        jwt_secret
    };

    let router = router::build_router(state);
    axum::serve(listener, router).await?;

    Ok(())
}

pub struct RouterState {
    redis: MultiplexedConnection,
    db: DatabaseConnection,
    base_url: String,
    http_client: HttpClient,
    openid_client: OpenIDClient,
    jwt_secret: Vec<u8>
}