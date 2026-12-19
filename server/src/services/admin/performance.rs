use serde::{Deserialize, Serialize};

use crate::db::{DatabaseKind, admin, maintenance};
use crate::error::AppResult;
use crate::metrics::SeriesPoint;
use crate::metrics::process::{
    cpu_percent_between, disk_space, load_average, process_memory_bytes, process_thread_count, read_cpu,
    system_memory,
};
use crate::state::AppState;

const CPU_MEASURE_WINDOW: std::time::Duration = std::time::Duration::from_millis(250);

#[derive(Debug, Clone, Copy, Default, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PerformanceRange {
    #[default]
    Hour,
    SixHours,
    Day,
}

impl PerformanceRange {
    fn shape(self) -> (i64, i64) {
        match self {
            Self::Hour => (1, 60),
            Self::SixHours => (5, 72),
            Self::Day => (15, 96),
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CurrentUsage {
    pub cpu_percent: Option<f64>,
    pub cpu_cores: usize,
    pub thread_count: Option<u64>,
    pub process_id: u32,
    pub process_memory_bytes: Option<u64>,
    pub system_memory_total_bytes: Option<u64>,
    pub system_memory_available_bytes: Option<u64>,
    pub load_average: Option<[f64; 3]>,
    pub disk_total_bytes: Option<u64>,
    pub disk_available_bytes: Option<u64>,
    pub database_bytes: u64,
    pub data_dir: String,
    pub uptime_seconds: u64,
    pub requests_in_flight: u64,
    pub signed_in_sessions: i64,
    pub preview_renders_running: usize,
    pub preview_render_slots: usize,
    pub user_count: i64,
    pub group_count: i64,
    pub file_count: i64,
    pub folder_count: i64,
    pub stored_bytes: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Performance {
    pub current: CurrentUsage,
    pub minutes_per_point: i64,
    pub series: Vec<SeriesPoint>,
}

async fn database_bytes(state: &AppState) -> u64 {
    if state.database.kind == DatabaseKind::Postgres {
        let size = maintenance::postgres_database_bytes(&state.database.reader).await;
        return size.map_or(0, |bytes| bytes.max(0) as u64);
    }
    let database_path = state.config.database_path();
    let mut total = 0;
    for suffix in ["", "-wal"] {
        let path = format!("{}{suffix}", database_path.display());
        if let Ok(metadata) = tokio::fs::metadata(&path).await {
            total += metadata.len();
        }
    }
    total
}

async fn current_cpu_percent() -> Option<f64> {
    let earlier = read_cpu()?;
    tokio::time::sleep(CPU_MEASURE_WINDOW).await;
    cpu_percent_between(earlier, read_cpu()?)
}

pub async fn load(state: &AppState, range: PerformanceRange) -> AppResult<Performance> {
    let (minutes_per_point, point_count) = range.shape();
    let memory = system_memory();
    let disk = disk_space(&state.config.data_dir);
    let counts = admin::overview(&state.database.reader).await?;

    Ok(Performance {
        current: CurrentUsage {
            cpu_percent: current_cpu_percent().await,
            cpu_cores: std::thread::available_parallelism().map_or(1, |count| count.get()),
            thread_count: process_thread_count(),
            process_id: std::process::id(),
            process_memory_bytes: process_memory_bytes(),
            system_memory_total_bytes: memory.total_bytes,
            system_memory_available_bytes: memory.available_bytes,
            load_average: load_average(),
            disk_total_bytes: disk.total_bytes,
            disk_available_bytes: disk.available_bytes,
            database_bytes: database_bytes(state).await,
            data_dir: state.config.data_dir.display().to_string(),
            uptime_seconds: state.started_at.elapsed().as_secs(),
            requests_in_flight: state.metrics.requests_in_flight().saturating_sub(1),
            signed_in_sessions: counts.session_count,
            preview_renders_running: state.previews.running(),
            preview_render_slots: state.previews.capacity(),
            user_count: counts.user_count,
            group_count: counts.group_count,
            file_count: counts.file_count,
            folder_count: counts.folder_count,
            stored_bytes: counts.stored_bytes,
        },
        minutes_per_point,
        series: state.metrics.series(minutes_per_point, point_count),
    })
}
