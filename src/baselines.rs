//! Baseline thresholds and regression classification.
//!
//! Baselines are expressed in the same units as metric samples. They keep the
//! first implementation independent of external benchmark harnesses while
//! making release gates explicit and testable.

use crate::metrics::{MetricDirection, MetricSample, MetricUnit};
use crate::{BenchmarkError, BenchmarkResult};

/// Maximum baseline catalog entries for host-mode reports.
pub const MAX_BASELINE_ENTRIES: usize = 64;

/// Baseline comparison outcome.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BaselineStatus {
    /// Metric is within target.
    Pass = 1,
    /// Metric exceeded warning threshold but not failure threshold.
    Warn = 2,
    /// Metric failed the configured threshold.
    Fail = 3,
    /// No baseline exists for the metric.
    Missing = 4,
    /// Metric is informational and not gated.
    Informational = 5,
}

impl BaselineStatus {
    /// Stable status label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
            Self::Missing => "missing",
            Self::Informational => "informational",
        }
    }

    /// Returns `true` when this status should fail a release gate.
    pub const fn is_failure(self) -> bool {
        matches!(self, Self::Fail | Self::Missing)
    }
}

/// One baseline threshold for a scenario metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BaselineThreshold<'a> {
    /// Scenario identifier.
    pub scenario_id: &'a str,
    /// Metric name.
    pub metric_name: &'a str,
    /// Expected unit.
    pub unit: MetricUnit,
    /// Comparison direction.
    pub direction: MetricDirection,
    /// Target value.
    pub target: u64,
    /// Warning threshold as percent away from target.
    pub warning_percent: u32,
    /// Failure threshold as percent away from target.
    pub failure_percent: u32,
    /// Approval gate attached to the baseline.
    pub approval_gate: &'a str,
}

impl<'a> BaselineThreshold<'a> {
    /// Creates a baseline threshold.
    pub const fn new(
        scenario_id: &'a str,
        metric_name: &'a str,
        unit: MetricUnit,
        direction: MetricDirection,
        target: u64,
    ) -> Self {
        Self {
            scenario_id,
            metric_name,
            unit,
            direction,
            target,
            warning_percent: 10,
            failure_percent: 25,
            approval_gate: "",
        }
    }

    /// Sets warning and failure percentages.
    pub const fn with_thresholds(mut self, warning_percent: u32, failure_percent: u32) -> Self {
        self.warning_percent = warning_percent;
        self.failure_percent = failure_percent;
        self
    }

    /// Sets the approval gate.
    pub const fn with_approval_gate(mut self, approval_gate: &'a str) -> Self {
        self.approval_gate = approval_gate;
        self
    }

    /// Validates threshold metadata.
    pub const fn validate(self) -> BenchmarkResult<()> {
        if self.scenario_id.is_empty() || self.metric_name.is_empty() || self.target == 0 {
            return Err(BenchmarkError::MissingField);
        }
        if self.warning_percent > self.failure_percent {
            return Err(BenchmarkError::InvalidBaseline);
        }
        Ok(())
    }

    /// Compares a metric sample against this threshold.
    pub fn compare(self, sample: MetricSample<'a>) -> BenchmarkResult<BaselineComparison<'a>> {
        self.validate()?;
        sample.validate()?;
        if sample.name != self.metric_name || sample.unit != self.unit {
            return Err(BenchmarkError::MetricMismatch);
        }
        if matches!(self.direction, MetricDirection::Informational)
            || matches!(sample.direction, MetricDirection::Informational)
        {
            return Ok(BaselineComparison::new(
                self.scenario_id,
                self.metric_name,
                BaselineStatus::Informational,
                sample.value,
                self.target,
            ));
        }
        if sample.direction != self.direction {
            return Err(BenchmarkError::MetricMismatch);
        }

        let status = match self.direction {
            MetricDirection::LowerIsBetter => {
                if sample.value <= self.target {
                    BaselineStatus::Pass
                } else if sample.value <= percent_above(self.target, self.warning_percent) {
                    BaselineStatus::Warn
                } else {
                    BaselineStatus::Fail
                }
            }
            MetricDirection::HigherIsBetter => {
                if sample.value >= self.target {
                    BaselineStatus::Pass
                } else if sample.value >= percent_below(self.target, self.warning_percent) {
                    BaselineStatus::Warn
                } else {
                    BaselineStatus::Fail
                }
            }
            MetricDirection::Informational => BaselineStatus::Informational,
        };
        Ok(BaselineComparison::new(
            self.scenario_id,
            self.metric_name,
            status,
            sample.value,
            self.target,
        ))
    }
}

const fn percent_above(value: u64, percent: u32) -> u64 {
    value.saturating_add(value.saturating_mul(percent as u64) / 100)
}

const fn percent_below(value: u64, percent: u32) -> u64 {
    value.saturating_sub(value.saturating_mul(percent as u64) / 100)
}

/// Result of comparing one metric against a baseline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BaselineComparison<'a> {
    /// Scenario identifier.
    pub scenario_id: &'a str,
    /// Metric name.
    pub metric_name: &'a str,
    /// Comparison status.
    pub status: BaselineStatus,
    /// Observed value.
    pub observed: u64,
    /// Baseline target value.
    pub target: u64,
}

impl<'a> BaselineComparison<'a> {
    /// Creates a baseline comparison.
    pub const fn new(
        scenario_id: &'a str,
        metric_name: &'a str,
        status: BaselineStatus,
        observed: u64,
        target: u64,
    ) -> Self {
        Self {
            scenario_id,
            metric_name,
            status,
            observed,
            target,
        }
    }

    /// Returns `true` when this comparison failed a gate.
    pub const fn is_failure(self) -> bool {
        self.status.is_failure()
    }
}

/// Fixed-capacity baseline catalog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BaselineCatalog<'a, const N: usize> {
    thresholds: [Option<BaselineThreshold<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> BaselineCatalog<'a, N> {
    /// Creates an empty catalog.
    pub const fn new() -> Self {
        Self {
            thresholds: [None; N],
            len: 0,
        }
    }

    /// Returns the number of thresholds.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when there are no thresholds.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Pushes a validated baseline threshold.
    pub fn push(&mut self, threshold: BaselineThreshold<'a>) -> BenchmarkResult<()> {
        threshold.validate()?;
        if self.len == N {
            return Err(BenchmarkError::CapacityExceeded);
        }
        if self
            .find(threshold.scenario_id, threshold.metric_name)
            .is_some()
        {
            return Err(BenchmarkError::DuplicateBaseline);
        }
        self.thresholds[self.len] = Some(threshold);
        self.len += 1;
        Ok(())
    }

    /// Finds a threshold by scenario and metric.
    pub fn find(&self, scenario_id: &str, metric_name: &str) -> Option<&BaselineThreshold<'a>> {
        self.iter().find(|threshold| {
            threshold.scenario_id == scenario_id && threshold.metric_name == metric_name
        })
    }

    /// Compares a sample to the matching threshold.
    pub fn compare(
        &self,
        scenario_id: &'a str,
        sample: MetricSample<'a>,
    ) -> BenchmarkResult<BaselineComparison<'a>> {
        match self.find(scenario_id, sample.name) {
            Some(threshold) => threshold.compare(sample),
            None => Ok(BaselineComparison::new(
                scenario_id,
                sample.name,
                BaselineStatus::Missing,
                sample.value,
                0,
            )),
        }
    }

    /// Iterates over thresholds.
    pub fn iter(&self) -> impl Iterator<Item = &BaselineThreshold<'a>> {
        self.thresholds[..self.len]
            .iter()
            .filter_map(Option::as_ref)
    }
}

impl<'a, const N: usize> Default for BaselineCatalog<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BaselinesDescriptor<'a> {
    /// Component name.
    pub name: &'a str,
    /// Component version marker.
    pub version: u32,
}

impl<'a> BaselinesDescriptor<'a> {
    /// Creates a baselines component descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}
