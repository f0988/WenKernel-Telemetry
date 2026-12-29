use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::path::Path;
use std::time::Duration;
use telemetry_config::DatabaseConfig;
use thiserror::Error;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("数据库连接失败: {0}")]
    Connect(#[source] sqlx::Error),
    #[error("数据库迁移失败: {0}")]
    Migration(#[source] sqlx::migrate::MigrateError),
    #[error("数据库查询失败: {0}")]
    Query(#[source] sqlx::Error),
}

#[derive(Clone)]
pub struct Storage {
    pool: PgPool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestOutcome {
    Inserted,
    Duplicate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewReport {
    pub report_id: Uuid,
    pub device_id: Uuid,
    pub boot_id: Uuid,
    pub schema_version: String,
    pub event_timestamp: OffsetDateTime,
    pub kernel_version: String,
    pub os_version: String,
    pub arch: String,
    pub module_name: String,
    pub module_version: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReportRow {
    pub report_id: Uuid,
    pub device_id: Uuid,
    pub boot_id: Uuid,
    pub schema_version: String,
    pub event_timestamp: OffsetDateTime,
    pub kernel_version: String,
    pub os_version: String,
    pub arch: String,
    pub module_name: String,
    pub module_version: String,
    pub payload: serde_json::Value,
    pub received_at: OffsetDateTime,
}

impl Storage {
    pub async fn connect(cfg: &DatabaseConfig) -> Result<Self, StorageError> {
        let pool = PgPoolOptions::new()
            .max_connections(cfg.max_connections)
            .acquire_timeout(Duration::from_secs(cfg.connect_timeout_seconds))
            .connect(&cfg.url)
            .await
            .map_err(StorageError::Connect)?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn migrate(&self, migrations_dir: impl AsRef<Path>) -> Result<(), StorageError> {
        let migrator = sqlx::migrate::Migrator::new(migrations_dir.as_ref())
            .await
            .map_err(StorageError::Migration)?;
        migrator
            .run(&self.pool)
            .await
            .map_err(StorageError::Migration)?;
        Ok(())
    }

    /// 幂等写入：report_id 冲突时视为重复上报。
    pub async fn ingest_report(&self, report: &NewReport) -> Result<IngestOutcome, StorageError> {
        let result = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO telemetry_reports (
                report_id, device_id, boot_id, schema_version, event_timestamp,
                kernel_version, os_version, arch, module_name, module_version, payload
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
            ON CONFLICT (report_id) DO NOTHING
            RETURNING report_id
            "#,
        )
        .bind(report.report_id)
        .bind(report.device_id)
        .bind(report.boot_id)
        .bind(&report.schema_version)
        .bind(report.event_timestamp)
        .bind(&report.kernel_version)
        .bind(&report.os_version)
        .bind(&report.arch)
        .bind(&report.module_name)
        .bind(&report.module_version)
        .bind(&report.payload)
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::Query)?;

        Ok(if result.is_some() {
            IngestOutcome::Inserted
        } else {
            IngestOutcome::Duplicate
        })
    }

    pub async fn get_by_report_id(
        &self,
        report_id: Uuid,
    ) -> Result<Option<ReportRow>, StorageError> {
        sqlx::query_as::<_, ReportRow>(
            r#"
            SELECT report_id, device_id, boot_id, schema_version, event_timestamp,
                   kernel_version, os_version, arch, module_name, module_version, payload, received_at
            FROM telemetry_reports WHERE report_id = $1
            "#,
        )
        .bind(report_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::Query)
    }

    pub async fn list_by_device(
        &self,
        device_id: Uuid,
        limit: i64,
    ) -> Result<Vec<ReportRow>, StorageError> {
        sqlx::query_as::<_, ReportRow>(
            r#"
            SELECT report_id, device_id, boot_id, schema_version, event_timestamp,
                   kernel_version, os_version, arch, module_name, module_version, payload, received_at
            FROM telemetry_reports
            WHERE device_id = $1
            ORDER BY event_timestamp DESC
            LIMIT $2
            "#,
        )
        .bind(device_id)
        .bind(limit.clamp(1, 500))
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)
    }

    pub async fn count_by_kernel_version(&self, kernel_version: &str) -> Result<i64, StorageError> {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM telemetry_reports WHERE kernel_version = $1")
                .bind(kernel_version)
                .fetch_one(&self.pool)
                .await
                .map_err(StorageError::Query)?;
        Ok(count)
    }

    pub async fn count_by_os_version(&self, os_version: &str) -> Result<i64, StorageError> {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM telemetry_reports WHERE os_version = $1")
                .bind(os_version)
                .fetch_one(&self.pool)
                .await
                .map_err(StorageError::Query)?;
        Ok(count)
    }

    pub async fn list_by_time_range(
        &self,
        start: OffsetDateTime,
        end: OffsetDateTime,
        limit: i64,
    ) -> Result<Vec<ReportRow>, StorageError> {
        sqlx::query_as::<_, ReportRow>(
            r#"
            SELECT report_id, device_id, boot_id, schema_version, event_timestamp,
                   kernel_version, os_version, arch, module_name, module_version, payload, received_at
            FROM telemetry_reports
            WHERE event_timestamp >= $1 AND event_timestamp < $2
            ORDER BY event_timestamp DESC
            LIMIT $3
            "#,
        )
        .bind(start)
        .bind(end)
        .bind(limit.clamp(1, 500))
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)
    }

    pub async fn overview_counts(&self) -> Result<OverviewCounts, StorageError> {
        let row = sqlx::query_as::<_, (i64, i64)>(
            "SELECT COUNT(*)::bigint, COUNT(DISTINCT device_id)::bigint FROM telemetry_reports",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::Query)?;
        let by_module = sqlx::query_as::<_, (String, i64)>(
            "SELECT module_name, COUNT(*)::bigint FROM telemetry_reports GROUP BY module_name ORDER BY module_name",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)?;
        Ok(OverviewCounts {
            total_reports: row.0,
            distinct_devices: row.1,
            by_module: by_module
                .into_iter()
                .map(|(module_name, count)| NameCount {
                    name: module_name,
                    count,
                })
                .collect(),
        })
    }

    pub async fn top_kernel_versions(&self, limit: i64) -> Result<Vec<NameCount>, StorageError> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "SELECT kernel_version, COUNT(*)::bigint AS c FROM telemetry_reports GROUP BY kernel_version ORDER BY c DESC LIMIT $1",
        )
        .bind(limit.clamp(1, 100))
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)?;
        Ok(rows
            .into_iter()
            .map(|(name, count)| NameCount { name, count })
            .collect())
    }

    pub async fn top_os_versions(&self, limit: i64) -> Result<Vec<NameCount>, StorageError> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "SELECT os_version, COUNT(*)::bigint AS c FROM telemetry_reports GROUP BY os_version ORDER BY c DESC LIMIT $1",
        )
        .bind(limit.clamp(1, 100))
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)?;
        Ok(rows
            .into_iter()
            .map(|(name, count)| NameCount { name, count })
            .collect())
    }

    pub async fn hardware_compatibility(
        &self,
        limit: i64,
    ) -> Result<Vec<HardwareCompatStat>, StorageError> {
        let rows = sqlx::query_as::<_, (String, String, i64)>(
            r#"
            SELECT
              COALESCE(payload->'cpu'->>'vendor', 'unknown') AS vendor,
              COALESCE(payload->'cpu'->>'model', 'unknown') AS model,
              COUNT(*)::bigint AS c
            FROM telemetry_reports
            WHERE module_name = 'hardware'
            GROUP BY vendor, model
            ORDER BY c DESC
            LIMIT $1
            "#,
        )
        .bind(limit.clamp(1, 100))
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::Query)?;
        Ok(rows
            .into_iter()
            .map(|(vendor, model, count)| HardwareCompatStat {
                vendor,
                model,
                count,
            })
            .collect())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NameCount {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OverviewCounts {
    pub total_reports: i64,
    pub distinct_devices: i64,
    pub by_module: Vec<NameCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HardwareCompatStat {
    pub vendor: String,
    pub model: String,
    pub count: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingest_outcome_equality() {
        assert_eq!(IngestOutcome::Inserted, IngestOutcome::Inserted);
        assert_ne!(IngestOutcome::Inserted, IngestOutcome::Duplicate);
    }
}
