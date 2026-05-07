#![cfg_attr(not(feature = "std"), no_std)]

//! Dependency-free benchmark contracts for the Alani MVK.
//!
//! This crate owns benchmark scenario metadata, typed metric samples,
//! baseline thresholds, and fixed-capacity reports for scheduler, syscall,
//! memory, IPC, filesystem, storage, device, and cognition measurements.

pub mod baselines;
pub mod metrics;
pub mod reports;
pub mod scenarios;

pub use baselines::{
    BaselineCatalog, BaselineComparison, BaselineStatus, BaselineThreshold, BaselinesDescriptor,
    MAX_BASELINE_ENTRIES,
};
pub use metrics::{
    MeasurementWindow, MetricDirection, MetricSample, MetricSet, MetricUnit, MetricsDescriptor,
    MAX_METRIC_DESCRIPTION_LEN, MAX_METRIC_NAME_LEN,
};
pub use reports::{
    BenchmarkReport, BenchmarkRunMetadata, ReportEvidenceKind, ReportStatus, ReportSummary,
    ReportsDescriptor, ScenarioResult, MAX_PROFILE_NAME_LEN, MAX_REPORT_ID_LEN,
};
pub use scenarios::{
    BenchmarkDomain, BenchmarkEnvironment, BenchmarkScenario, ReproducibilityMode, ScenarioPlan,
    ScenariosDescriptor, BUILTIN_SCENARIOS, BUILTIN_SCENARIO_COUNT, MAX_OWNER_LABEL_LEN,
    MAX_SCENARIO_DESCRIPTION_LEN, MAX_SCENARIO_NAME_LEN,
};

/// Repository name.
pub const REPOSITORY: &str = "alani-benchmarks";

/// Crate version.
pub const VERSION: &str = "0.1.0";

/// Public module names exposed by this crate.
pub const MODULES: &[&str] = &["scenarios", "metrics", "reports", "baselines"];

/// Feature bit for built-in scenario contracts.
pub const BENCHMARK_FEATURE_SCENARIOS: u64 = 1 << 0;
/// Feature bit for typed metric samples.
pub const BENCHMARK_FEATURE_METRICS: u64 = 1 << 1;
/// Feature bit for baseline comparison.
pub const BENCHMARK_FEATURE_BASELINES: u64 = 1 << 2;
/// Feature bit for fixed-capacity reports.
pub const BENCHMARK_FEATURE_REPORTS: u64 = 1 << 3;
/// Feature bit for reproducibility metadata.
pub const BENCHMARK_FEATURE_REPRODUCIBILITY: u64 = 1 << 4;

/// All feature bits known by this crate version.
pub const BENCHMARK_KNOWN_FEATURES: u64 = BENCHMARK_FEATURE_SCENARIOS
    | BENCHMARK_FEATURE_METRICS
    | BENCHMARK_FEATURE_BASELINES
    | BENCHMARK_FEATURE_REPORTS
    | BENCHMARK_FEATURE_REPRODUCIBILITY;

/// Result alias used by benchmark validation APIs.
pub type BenchmarkResult<T> = Result<T, BenchmarkError>;

/// Error taxonomy for benchmark metadata, measurements, baselines, and reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchmarkError {
    /// Required field was omitted.
    MissingField,
    /// String metadata exceeded a documented maximum.
    FieldTooLong,
    /// Measurement window or sample was invalid.
    InvalidMeasurement,
    /// Baseline threshold metadata was invalid.
    InvalidBaseline,
    /// Metric name, unit, direction, or scenario did not match.
    MetricMismatch,
    /// Fixed-capacity collection is full.
    CapacityExceeded,
    /// Scenario identifier already exists in the collection.
    DuplicateScenario,
    /// Baseline threshold already exists in the collection.
    DuplicateBaseline,
    /// Report has no scenario results.
    ReportIncomplete,
    /// Internal invariant failed.
    Internal,
}

impl BenchmarkError {
    /// Stable reason label for tests and diagnostics.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::MissingField => "missing_field",
            Self::FieldTooLong => "field_too_long",
            Self::InvalidMeasurement => "invalid_measurement",
            Self::InvalidBaseline => "invalid_baseline",
            Self::MetricMismatch => "metric_mismatch",
            Self::CapacityExceeded => "capacity_exceeded",
            Self::DuplicateScenario => "duplicate_scenario",
            Self::DuplicateBaseline => "duplicate_baseline",
            Self::ReportIncomplete => "report_incomplete",
            Self::Internal => "internal",
        }
    }
}

/// Implementation maturity marker for generated repository metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentStatus {
    /// API is present as a draft skeleton.
    Draft,
    /// API is implemented enough for host-mode experimentation.
    Experimental,
    /// API is compatible and stable.
    Stable,
}

/// Stable component identity record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentInfo {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Current implementation status.
    pub status: ComponentStatus,
}

/// Returns stable component identity metadata.
pub const fn component_info() -> ComponentInfo {
    ComponentInfo {
        repository: REPOSITORY,
        version: VERSION,
        status: ComponentStatus::Experimental,
    }
}

/// Returns the repository name.
pub const fn repository_name() -> &'static str {
    REPOSITORY
}

/// Returns public module names.
pub fn module_names() -> &'static [&'static str] {
    MODULES
}

/// Compact root view of the benchmark crate contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BenchmarkCatalog {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Feature bitmap.
    pub features: u64,
    /// Built-in scenario count.
    pub built_in_scenarios: usize,
    /// Maximum metric name length.
    pub max_metric_name_len: usize,
    /// Maximum scenario name length.
    pub max_scenario_name_len: usize,
}

impl BenchmarkCatalog {
    /// Current benchmark catalog.
    pub const CURRENT: Self = Self {
        repository: REPOSITORY,
        version: VERSION,
        features: BENCHMARK_KNOWN_FEATURES,
        built_in_scenarios: BUILTIN_SCENARIO_COUNT,
        max_metric_name_len: MAX_METRIC_NAME_LEN,
        max_scenario_name_len: MAX_SCENARIO_NAME_LEN,
    };

    /// Returns the current catalog.
    pub const fn current() -> Self {
        Self::CURRENT
    }

    /// Validates catalog metadata.
    pub const fn validate(self) -> BenchmarkResult<()> {
        if self.repository.is_empty() || self.version.is_empty() {
            return Err(BenchmarkError::MissingField);
        }
        if self.features & !BENCHMARK_KNOWN_FEATURES != 0 {
            return Err(BenchmarkError::InvalidBaseline);
        }
        if self.built_in_scenarios == 0
            || self.max_metric_name_len == 0
            || self.max_scenario_name_len == 0
        {
            return Err(BenchmarkError::InvalidMeasurement);
        }
        Ok(())
    }
}

/// Current benchmark catalog.
pub const BENCHMARK_CATALOG: BenchmarkCatalog = BenchmarkCatalog::CURRENT;

/// Returns the current benchmark catalog.
pub const fn benchmark_catalog() -> BenchmarkCatalog {
    BenchmarkCatalog::CURRENT
}
