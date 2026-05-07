//! Benchmark report records and release-gate summaries.
//!
//! Reports preserve the benchmark inputs, environment, primary metrics, and
//! baseline comparisons needed for CI or release evidence.

use crate::baselines::{BaselineComparison, BaselineStatus};
use crate::metrics::{MeasurementWindow, MetricSample};
use crate::scenarios::{BenchmarkDomain, BenchmarkEnvironment, BenchmarkScenario};
use crate::{BenchmarkError, BenchmarkResult};

/// Maximum report identifier length.
pub const MAX_REPORT_ID_LEN: usize = 96;

/// Maximum benchmark profile name length.
pub const MAX_PROFILE_NAME_LEN: usize = 96;

/// Evidence class for a report.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportEvidenceKind {
    /// Host-mode smoke or unit evidence.
    HostSmoke = 1,
    /// Deterministic simulator evidence.
    Simulator = 2,
    /// Emulator evidence such as QEMU.
    Emulator = 3,
    /// Release gate evidence.
    ReleaseGate = 4,
}

impl ReportEvidenceKind {
    /// Stable evidence label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::HostSmoke => "host_smoke",
            Self::Simulator => "simulator",
            Self::Emulator => "emulator",
            Self::ReleaseGate => "release_gate",
        }
    }
}

/// Overall benchmark report status.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportStatus {
    /// All gated metrics passed.
    Pass = 1,
    /// At least one metric warned and none failed.
    Warn = 2,
    /// At least one gated metric failed.
    Fail = 3,
    /// Report has no scenario results.
    Incomplete = 4,
}

impl ReportStatus {
    /// Stable status label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
            Self::Incomplete => "incomplete",
        }
    }

    /// Returns `true` when release gating should fail.
    pub const fn is_failure(self) -> bool {
        matches!(self, Self::Fail | Self::Incomplete)
    }
}

/// Reproducibility metadata attached to a benchmark run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BenchmarkRunMetadata<'a> {
    /// Stable run identifier.
    pub run_id: &'a str,
    /// Build identity or commit-like label.
    pub build_id: &'a str,
    /// Benchmark profile name.
    pub profile: &'a str,
    /// Execution environment.
    pub environment: BenchmarkEnvironment,
    /// Start timestamp in nanoseconds when available.
    pub started_ns: u64,
    /// Total run duration in nanoseconds.
    pub duration_ns: u64,
    /// Owner responsible for approving the run.
    pub owner: &'a str,
    /// Evidence class.
    pub evidence: ReportEvidenceKind,
}

impl<'a> BenchmarkRunMetadata<'a> {
    /// Creates benchmark run metadata.
    pub const fn new(
        run_id: &'a str,
        build_id: &'a str,
        profile: &'a str,
        environment: BenchmarkEnvironment,
    ) -> Self {
        Self {
            run_id,
            build_id,
            profile,
            environment,
            started_ns: 0,
            duration_ns: 0,
            owner: "Performance team",
            evidence: ReportEvidenceKind::HostSmoke,
        }
    }

    /// Adds timing information.
    pub const fn with_time(mut self, started_ns: u64, duration_ns: u64) -> Self {
        self.started_ns = started_ns;
        self.duration_ns = duration_ns;
        self
    }

    /// Sets the owner.
    pub const fn with_owner(mut self, owner: &'a str) -> Self {
        self.owner = owner;
        self
    }

    /// Sets the evidence class.
    pub const fn with_evidence(mut self, evidence: ReportEvidenceKind) -> Self {
        self.evidence = evidence;
        self
    }

    /// Validates reproducibility metadata.
    pub fn validate(self) -> BenchmarkResult<()> {
        if self.run_id.is_empty()
            || self.build_id.is_empty()
            || self.profile.is_empty()
            || self.owner.is_empty()
        {
            return Err(BenchmarkError::MissingField);
        }
        if self.run_id.len() > MAX_REPORT_ID_LEN
            || self.build_id.len() > MAX_REPORT_ID_LEN
            || self.profile.len() > MAX_PROFILE_NAME_LEN
            || self.owner.len() > MAX_PROFILE_NAME_LEN
        {
            return Err(BenchmarkError::FieldTooLong);
        }
        if self.duration_ns == 0 {
            return Err(BenchmarkError::InvalidMeasurement);
        }
        Ok(())
    }
}

/// Benchmark result for one scenario.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScenarioResult<'a> {
    /// Scenario identifier.
    pub scenario_id: &'a str,
    /// Scenario domain.
    pub domain: BenchmarkDomain,
    /// Primary metric sample.
    pub primary_metric: MetricSample<'a>,
    /// Measurement window.
    pub window: MeasurementWindow,
    /// Baseline comparison for the primary metric.
    pub comparison: BaselineComparison<'a>,
    /// Approval gate copied from the scenario.
    pub approval_gate: &'a str,
}

impl<'a> ScenarioResult<'a> {
    /// Creates a result from a scenario, metric sample, and comparison.
    pub const fn new(
        scenario: BenchmarkScenario<'a>,
        primary_metric: MetricSample<'a>,
        window: MeasurementWindow,
        comparison: BaselineComparison<'a>,
    ) -> Self {
        Self {
            scenario_id: scenario.id,
            domain: scenario.domain,
            primary_metric,
            window,
            comparison,
            approval_gate: scenario.approval_gate,
        }
    }

    /// Returns the scenario result status.
    pub const fn status(self) -> BaselineStatus {
        self.comparison.status
    }

    /// Validates metric, measurement, and comparison consistency.
    pub fn validate(self) -> BenchmarkResult<()> {
        if self.scenario_id.is_empty() || self.approval_gate.is_empty() {
            return Err(BenchmarkError::MissingField);
        }
        self.primary_metric.validate()?;
        self.window.validate()?;
        if self.comparison.scenario_id != self.scenario_id
            || self.comparison.metric_name != self.primary_metric.name
        {
            return Err(BenchmarkError::MetricMismatch);
        }
        Ok(())
    }
}

/// Summary counts for a benchmark report.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReportSummary {
    /// Total scenario results.
    pub total: u32,
    /// Passing results.
    pub passed: u32,
    /// Warning results.
    pub warned: u32,
    /// Failing results.
    pub failed: u32,
    /// Missing baselines.
    pub missing: u32,
    /// Informational results.
    pub informational: u32,
}

impl ReportSummary {
    /// Returns the overall report status.
    pub const fn status(self) -> ReportStatus {
        if self.total == 0 {
            ReportStatus::Incomplete
        } else if self.failed > 0 || self.missing > 0 {
            ReportStatus::Fail
        } else if self.warned > 0 {
            ReportStatus::Warn
        } else {
            ReportStatus::Pass
        }
    }
}

/// Fixed-capacity benchmark report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenchmarkReport<'a, const N: usize> {
    /// Run metadata.
    pub metadata: BenchmarkRunMetadata<'a>,
    results: [Option<ScenarioResult<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> BenchmarkReport<'a, N> {
    /// Creates an empty report.
    pub const fn new(metadata: BenchmarkRunMetadata<'a>) -> Self {
        Self {
            metadata,
            results: [None; N],
            len: 0,
        }
    }

    /// Returns the number of scenario results.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when there are no scenario results.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds a scenario result.
    pub fn push(&mut self, result: ScenarioResult<'a>) -> BenchmarkResult<()> {
        result.validate()?;
        if self.len == N {
            return Err(BenchmarkError::CapacityExceeded);
        }
        if self.find(result.scenario_id).is_some() {
            return Err(BenchmarkError::DuplicateScenario);
        }
        self.results[self.len] = Some(result);
        self.len += 1;
        Ok(())
    }

    /// Finds a scenario result by identifier.
    pub fn find(&self, scenario_id: &str) -> Option<&ScenarioResult<'a>> {
        self.iter().find(|result| result.scenario_id == scenario_id)
    }

    /// Returns a scenario result by zero-based index.
    pub fn result(&self, index: usize) -> Option<&ScenarioResult<'a>> {
        if index < self.len {
            self.results[index].as_ref()
        } else {
            None
        }
    }

    /// Iterates over scenario results.
    pub fn iter(&self) -> impl Iterator<Item = &ScenarioResult<'a>> {
        self.results[..self.len].iter().filter_map(Option::as_ref)
    }

    /// Computes summary counts.
    pub fn summary(&self) -> ReportSummary {
        let mut summary = ReportSummary::default();
        for result in self.iter() {
            summary.total += 1;
            match result.status() {
                BaselineStatus::Pass => summary.passed += 1,
                BaselineStatus::Warn => summary.warned += 1,
                BaselineStatus::Fail => summary.failed += 1,
                BaselineStatus::Missing => summary.missing += 1,
                BaselineStatus::Informational => summary.informational += 1,
            }
        }
        summary
    }

    /// Returns the overall report status.
    pub fn status(&self) -> ReportStatus {
        self.summary().status()
    }

    /// Validates report metadata and all scenario results.
    pub fn validate(&self) -> BenchmarkResult<()> {
        self.metadata.validate()?;
        if self.len == 0 {
            return Err(BenchmarkError::ReportIncomplete);
        }
        for result in self.iter() {
            result.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportsDescriptor<'a> {
    /// Component name.
    pub name: &'a str,
    /// Component version marker.
    pub version: u32,
}

impl<'a> ReportsDescriptor<'a> {
    /// Creates a reports component descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}
