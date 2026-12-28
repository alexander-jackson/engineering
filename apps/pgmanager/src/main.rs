use std::sync::Arc;
use std::time::Duration;

use aws_sdk_s3::primitives::ByteStream;
use chrono::Utc;
use color_eyre::eyre::Result;
use opentelemetry::KeyValue;
use opentelemetry::metrics::Gauge;
use rustls::ClientConfig;
use rustls::crypto::aws_lc_rs;
use tokio::time::Instant;
use tokio_postgres::Client;
use tokio_postgres::NoTls;
use tokio_postgres_rustls::MakeRustlsConnect;

mod config;
mod databases;
mod tls;
mod utils;

use crate::config::{BackupLocation, BackupSchedule, Configuration, TargetDatabaseConfiguration};
use crate::databases::{discover, dump, table_sizes};
use crate::tls::NoCertificateVerification;
use crate::utils::{compress, get_initial_offset};

struct PgManagerMetrics {
    table_size_bytes: Gauge<u64>,
    table_row_count: Gauge<u64>,
}

impl PgManagerMetrics {
    fn new() -> Self {
        let meter = opentelemetry::global::meter("pgmanager");

        Self {
            table_size_bytes: meter
                .u64_gauge("pgmanager_table_size_bytes")
                .with_description("Total size in bytes of each table (data + indexes + toast)")
                .with_unit("By")
                .build(),
            table_row_count: meter
                .u64_gauge("pgmanager_table_row_count")
                .with_description("Estimated live row count per table (from pg_stat_user_tables)")
                .build(),
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let config = foundation_init::run::<Configuration>()?;

    let sdk_config = foundation_credentials::load().await?;
    let s3_client = aws_sdk_s3::Client::new(&sdk_config);

    let metrics = PgManagerMetrics::new();

    match config.backup_schedule {
        BackupSchedule::Oneshot => {
            take_backups(
                &s3_client,
                &config.backup_location,
                &config.target_database,
                &metrics,
            )
            .await?
        }
        BackupSchedule::Daily { time } => {
            let offset = get_initial_offset(Utc::now().time(), time);
            tracing::info!(offset_secs = offset.as_secs(), %time, "waiting some time before running the first backups");

            let start = Instant::now() + offset;
            let period = Duration::from_secs(60 * 60 * 24);
            let mut interval = tokio::time::interval_at(start, period);

            loop {
                interval.tick().await;
                take_backups(
                    &s3_client,
                    &config.backup_location,
                    &config.target_database,
                    &metrics,
                )
                .await?;
            }
        }
    }

    Ok(())
}

async fn connect(database_config: &TargetDatabaseConfiguration, database: &str) -> Result<Client> {
    let mut pg_config = tokio_postgres::Config::from(database_config);
    pg_config.dbname(database);

    if database_config.ssl {
        let tls_config =
            ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
                .with_safe_default_protocol_versions()?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(NoCertificateVerification))
                .with_no_client_auth();

        let (client, connection) = pg_config
            .connect(MakeRustlsConnect::new(tls_config))
            .await?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                tracing::error!(error = %e, "postgres connection error");
            }
        });

        Ok(client)
    } else {
        let (client, connection) = pg_config.connect(NoTls).await?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                tracing::error!(error = %e, "postgres connection error");
            }
        });

        Ok(client)
    }
}

async fn take_backups(
    s3_client: &aws_sdk_s3::Client,
    backup_location: &BackupLocation,
    database_config: &TargetDatabaseConfiguration,
    metrics: &PgManagerMetrics,
) -> Result<()> {
    let date = Utc::now().format("%Y-%m-%d");

    let span = tracing::info_span!("backup", %date);
    let _guard = span.enter();

    let client = connect(database_config, &database_config.database).await?;
    let databases = discover(&client).await?;

    for database in &databases {
        let dump = dump(database_config, database).await?;
        let compressed = compress(&dump)?;

        let key = format!("{database}/{database}.{date}.sql.gz");

        match backup_location {
            BackupLocation::S3 { bucket } => {
                s3_client
                    .put_object()
                    .bucket(bucket)
                    .key(&key)
                    .body(ByteStream::from(compressed))
                    .send()
                    .await?;
            }
            BackupLocation::Filesystem { root } => {
                let path = root.join(&key);

                if let Some(parent) = path.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }

                tokio::fs::write(path, compressed).await?;
            }
        }

        tracing::info!(location = ?backup_location, %key, "persisted a backup");

        let db_client = connect(database_config, database).await?;

        for ts in table_sizes(&db_client).await? {
            let attrs = [
                KeyValue::new("database", database.clone()),
                KeyValue::new("schema", ts.schema),
                KeyValue::new("table", ts.table),
            ];

            metrics.table_size_bytes.record(ts.bytes, &attrs);
            metrics.table_row_count.record(ts.row_count, &attrs);
        }
    }

    Ok(())
}
