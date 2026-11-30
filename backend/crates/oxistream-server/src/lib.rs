//! Oxistream HTTP server.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use metrics_exporter_prometheus::PrometheusHandle;
use oxistream_db::{
    ChannelBlockRepository, HiddenVideoRepository, HistoryRepository, LikeRepository,
    PgChannelBlockRepository, PgChannelRepository, PgHiddenVideoRepository, PgHistoryRepository,
    PgLikeRepository, PgPlaylistFollowRepository, PgPlaylistRepository, PgPool, PgQueueRepository,
    PgRoomRepository, PgSessionRepository, PgSponsorBlockSettingsRepository, PgStatsRepository,
    PgSubscriptionGroupRepository, PgSubscriptionRepository, PgUserRepository,
    PgUserSettingsRepository, PgVideoRepository, PgYouTubePlaylistRepository,
    PlaylistFollowRepository, PlaylistRepository, QueueRepository, SponsorBlockSettingsRepository,
    StatsRepository, SubscriptionGroupRepository, SubscriptionRepository, UserSettingsRepository,
    VideoRepository,
};
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

pub mod api;
mod atom;
pub mod auth;
pub mod config;
pub mod feed;
mod ops;
pub mod proxy;
pub mod rate_limit;
pub mod retention;
pub mod rooms;
mod spa;
pub mod sponsorblock;
pub mod subscription_io;
pub mod telemetry;
pub mod youtube;

pub use config::Config;

/// Release version, injected by the release build; falls back to the fixed crate version.
pub const VERSION: &str = match option_env!("OXISTREAM_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub metrics: PrometheusHandle,
    pub youtube: youtube::YouTube,
    pub videos: Arc<dyn VideoRepository>,
    pub subscriptions: Arc<dyn SubscriptionRepository>,
    pub groups: Arc<dyn SubscriptionGroupRepository>,
    pub history: Arc<dyn HistoryRepository>,
    /// Longest retention users may pick; `history` must cap at the same value.
    pub history_max_retention: retention::Retention,
    pub settings: Arc<dyn UserSettingsRepository>,
    pub playlists: Arc<dyn PlaylistRepository>,
    /// Followed YouTube playlists.
    pub follows: Arc<dyn PlaylistFollowRepository>,
    pub likes: Arc<dyn LikeRepository>,
    /// Up-next queues of signed-in users.
    pub queue: Arc<dyn QueueRepository>,
    /// Blocked channels.
    pub blocks: Arc<dyn ChannelBlockRepository>,
    /// Videos users are not interested in.
    pub hidden: Arc<dyn HiddenVideoRepository>,
    pub feed: feed::Feed,
    pub proxy: proxy::Proxy,
    /// `None` disables rate limiting.
    pub rate_limit: Option<rate_limit::RateLimit>,
    pub auth: auth::Auth,
    pub sponsorblock: sponsorblock::SponsorBlock,
    pub sponsorblock_settings: Arc<dyn SponsorBlockSettingsRepository>,
    pub rooms: rooms::Rooms,
    /// Counts and checks for the admin status page.
    pub stats: Arc<dyn StatsRepository>,
    pub started_at: time::OffsetDateTime,
}

impl AppState {
    /// The URL clients use to load an upstream image. All image URLs in responses go through here.
    pub fn image_url(&self, upstream: &str) -> String {
        self.proxy.image_url(upstream)
    }

    /// Signed proxy URL of an adaptive stream; `track` is the audio track ID, if any.
    pub fn stream_url(&self, video_id: &str, itag: u32, track: Option<&str>) -> String {
        self.proxy.stream_url(video_id, itag, track)
    }

    /// Signed proxy URL of a subtitle, see [`proxy::subtitle_ids`].
    pub fn subtitle_url(&self, video_id: &str, id: &str) -> String {
        self.proxy.subtitle_url(video_id, id)
    }
}

pub fn app(state: AppState) -> Router {
    let session = axum::middleware::from_fn_with_state(state.clone(), auth::middleware);
    let mut api = api::router().layer(session.clone());
    let mut proxy = proxy::router().layer(session);
    if let Some(rate_limit) = &state.rate_limit {
        api = api.layer(rate_limit.layer());
        proxy = proxy.layer(rate_limit.layer());
    }
    // Media is already compressed, and compressing it would drop range support.
    let compress = DefaultPredicate::new()
        .and(NotForContentType::const_new("video/"))
        .and(NotForContentType::const_new("audio/"));

    Router::new()
        .merge(ops::router())
        .merge(api)
        .merge(proxy)
        .route_layer(axum::middleware::from_fn(telemetry::track_http))
        .fallback(spa::fallback)
        .layer(CompressionLayer::new().compress_when(compress))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(telemetry::make_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state)
}

pub async fn run(config: Config) -> anyhow::Result<()> {
    telemetry::init_tracing(&config.log_filter, config.log_format)?;
    let metrics = telemetry::install_metrics_recorder()?;
    tracing::debug!(?config, "loaded configuration");

    let pool_options = oxistream_db::PoolOptions {
        max_connections: config.database_max_connections,
        ..Default::default()
    };
    let db = oxistream_db::connect(&config.database_url, &pool_options).await?;
    oxistream_db::migrate(&db).await?;
    tracing::info!("database migrations applied");

    let youtube = youtube::YouTube::new(&config.youtube)?;
    let proxy = proxy::Proxy::new(&config.proxy)?;
    let sponsorblock = sponsorblock::SponsorBlock::new(&config.sponsorblock)?;
    let rate_limit = config.rate_limit.as_ref().map(rate_limit::RateLimit::new);
    let auth = auth::Auth::new(
        config.auth.clone(),
        Arc::new(PgUserRepository::new(db.clone())),
        Arc::new(PgSessionRepository::new(db.clone())),
        config.rate_limit.as_ref(),
        &config.proxy.secret,
    );
    auth.spawn_cleanup();
    if let Some(oidc) = auth.oidc() {
        oidc.spawn_discovery();
    }
    if !config.auth.cookie_secure {
        tracing::warn!("session cookies are sent without the Secure flag");
    }
    if let Some(rate_limit) = &rate_limit {
        rate_limit.spawn_cleanup();
    } else {
        tracing::warn!("rate limiting is disabled");
    }
    if let Some(version) = youtube.botguard_version().await {
        tracing::info!(%version, "using rustypipe-botguard");
    } else {
        tracing::warn!("rustypipe-botguard not found, PO tokens are unavailable");
    }

    let channels = Arc::new(PgChannelRepository::new(db.clone()));
    let (feed, feed_requests) = feed::Feed::new(channels.clone());
    feed::FeedWorker::new(
        db.clone(),
        channels,
        Arc::new(youtube.clone()),
        config.feed.interval,
    )
    .with_playlists(
        Arc::new(PgYouTubePlaylistRepository::new(db.clone())),
        Arc::new(youtube.clone()),
    )
    .spawn(feed_requests);

    let rooms = rooms::Rooms::new(
        Arc::new(PgRoomRepository::new(db.clone())),
        Some(Arc::new(youtube.clone())),
    );
    rooms.spawn(db.clone());

    let history: Arc<dyn HistoryRepository> = Arc::new(
        PgHistoryRepository::new(db.clone())
            .with_max_retention_days(config.history_max_retention.days()),
    );
    retention::spawn_cleanup(db.clone(), history.clone());

    let listener = TcpListener::bind(config.bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "listening");

    axum::serve(
        listener,
        app(AppState {
            videos: Arc::new(PgVideoRepository::new(db.clone())),
            subscriptions: Arc::new(PgSubscriptionRepository::new(db.clone())),
            groups: Arc::new(PgSubscriptionGroupRepository::new(db.clone())),
            history,
            history_max_retention: config.history_max_retention,
            settings: Arc::new(PgUserSettingsRepository::new(db.clone())),
            playlists: Arc::new(PgPlaylistRepository::new(db.clone())),
            follows: Arc::new(PgPlaylistFollowRepository::new(db.clone())),
            likes: Arc::new(PgLikeRepository::new(db.clone())),
            queue: Arc::new(PgQueueRepository::new(db.clone())),
            blocks: Arc::new(PgChannelBlockRepository::new(db.clone())),
            hidden: Arc::new(PgHiddenVideoRepository::new(db.clone())),
            feed,
            db: db.clone(),
            metrics,
            youtube,
            proxy,
            rate_limit,
            auth,
            sponsorblock,
            sponsorblock_settings: Arc::new(PgSponsorBlockSettingsRepository::new(db.clone())),
            rooms,
            stats: Arc::new(PgStatsRepository::new(db.clone())),
            started_at: time::OffsetDateTime::now_utc(),
        })
        .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    db.close().await;
    tracing::info!("shut down");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %err, "failed to listen for ctrl-c");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                tracing::error!(error = %err, "failed to listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
