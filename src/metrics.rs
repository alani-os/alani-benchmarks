//! Benchmark metric values and fixed-capacity metric sets.
//!
//! The crate stores measurements in typed integer units so benchmark results
//! are deterministic, no-alloc friendly, and suitable for later serialization
//! by a protocol or report layer.

use crate::{BenchmarkError, BenchmarkResult};

/// Maximum stable metric name length.
pub const MAX_METRIC_NAME_LEN: usize = 96;

/// Maximum stable metric description length.
pub const MAX_METRIC_DESCRIPTION_LEN: usize = 192;

/// Units supported by the benchmark skeleton.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricUnit {
    /// Elapsed time in nanoseconds.
    Nanoseconds = 1,
    /// Elapsed time in microseconds.
    Microseconds = 2,
    /// Byte count.
    Bytes = 3,
    /// Operation count.
    Operations = 4,
    /// Operations per second.
    OperationsPerSecond = 5,
    /// Percentage represented as basis points.
    BasisPoints = 6,
    /// Generic count.
    Count = 7,
    /// Token count.
    Tokens = 8,
    /// Page count.
    Pages = 9,
}

impl MetricUnit {
    /// Stable unit label used in reports.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Nanoseconds => "ns",
            Self::Microseconds => "us",
            Self::Bytes => "bytes",
            Self::Operations => "ops",
            Self::OperationsPerSecond => "ops_per_sec",
            Self::BasisPoints => "basis_points",
            Self::Count => "count",
            Self::Tokens => "tokens",
            Self::Pages => "pages",
        }
    }
}

/// Direction used by baseline comparison.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricDirection {
    /// Smaller values are better.
    LowerIsBetter = 1,
    /// Larger values are better.
    HigherIsBetter = 2,
    /// Metric is recorded for context only.
    Informational = 3,
}

impl MetricDirection {
    /// Stable direction label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::LowerIsBetter => "lower_is_better",
            Self::HigherIsBetter => "higher_is_better",
            Self::Informational => "informational",
        }
    }
}

/// One measured benchmark value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MetricSample<'a> {
    /// Stable metric name.
    pub name: &'a str,
    /// Measured value.
    pub value: u64,
    /// Unit for the value.
    pub unit: MetricUnit,
    /// Comparison direction.
    pub direction: MetricDirection,
    /// Human-readable metric description.
    pub description: &'a str,
}

impl<'a> MetricSample<'a> {
    /// Creates a metric sample.
    pub const fn new(
        name: &'a str,
        value: u64,
        unit: MetricUnit,
        direction: MetricDirection,
    ) -> Self {
        Self {
            name,
            value,
            unit,
            direction,
            description: "",
        }
    }

    /// Creates a latency sample in nanoseconds.
    pub const fn latency_ns(name: &'a str, value: u64) -> Self {
        Self::new(
            name,
            value,
            MetricUnit::Nanoseconds,
            MetricDirection::LowerIsBetter,
        )
    }

    /// Creates a throughput sample in operations per second.
    pub const fn throughput_ops_per_sec(name: &'a str, value: u64) -> Self {
        Self::new(
            name,
            value,
            MetricUnit::OperationsPerSecond,
            MetricDirection::HigherIsBetter,
        )
    }

    /// Creates an allocation-size sample in bytes.
    pub const fn bytes(name: &'a str, value: u64) -> Self {
        Self::new(
            name,
            value,
            MetricUnit::Bytes,
            MetricDirection::LowerIsBetter,
        )
    }

    /// Adds a description to the metric sample.
    pub const fn with_description(mut self, description: &'a str) -> Self {
        self.description = description;
        self
    }

    /// Validates the metric name and description.
    pub const fn validate(self) -> BenchmarkResult<()> {
        if self.name.is_empty() {
            return Err(BenchmarkError::MissingField);
        }
        if self.name.len() > MAX_METRIC_NAME_LEN
            || self.description.len() > MAX_METRIC_DESCRIPTION_LEN
        {
            return Err(BenchmarkError::FieldTooLong);
        }
        Ok(())
    }
}

/// Benchmark measurement window metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MeasurementWindow {
    /// Warmup iterations excluded from reported samples.
    pub warmup_iterations: u32,
    /// Measured iterations included in samples.
    pub measured_iterations: u32,
    /// Elapsed measured time in nanoseconds.
    pub elapsed_ns: u64,
}

impl MeasurementWindow {
    /// Creates a measurement window.
    pub const fn new(warmup_iterations: u32, measured_iterations: u32, elapsed_ns: u64) -> Self {
        Self {
            warmup_iterations,
            measured_iterations,
            elapsed_ns,
        }
    }

    /// Validates that measured work and elapsed time are present.
    pub const fn validate(self) -> BenchmarkResult<()> {
        if self.measured_iterations == 0 || self.elapsed_ns == 0 {
            Err(BenchmarkError::InvalidMeasurement)
        } else {
            Ok(())
        }
    }

    /// Computes operations per second using integer arithmetic.
    pub const fn operations_per_second(self, operations: u64) -> BenchmarkResult<u64> {
        if self.elapsed_ns == 0 {
            return Err(BenchmarkError::InvalidMeasurement);
        }
        Ok(operations.saturating_mul(1_000_000_000) / self.elapsed_ns)
    }
}

/// Fixed-capacity metric collection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricSet<'a, const N: usize> {
    samples: [Option<MetricSample<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> MetricSet<'a, N> {
    /// Creates an empty metric set.
    pub const fn new() -> Self {
        Self {
            samples: [None; N],
            len: 0,
        }
    }

    /// Returns the number of samples.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the set contains no samples.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns fixed storage capacity.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Pushes a validated metric sample.
    pub fn push(&mut self, sample: MetricSample<'a>) -> BenchmarkResult<()> {
        sample.validate()?;
        if self.len == N {
            return Err(BenchmarkError::CapacityExceeded);
        }
        self.samples[self.len] = Some(sample);
        self.len += 1;
        Ok(())
    }

    /// Returns a sample by zero-based index.
    pub fn sample(&self, index: usize) -> Option<&MetricSample<'a>> {
        if index < self.len {
            self.samples[index].as_ref()
        } else {
            None
        }
    }

    /// Finds a metric by stable name.
    pub fn find(&self, name: &str) -> Option<&MetricSample<'a>> {
        self.iter().find(|sample| sample.name == name)
    }

    /// Iterates over committed metric samples.
    pub fn iter(&self) -> impl Iterator<Item = &MetricSample<'a>> {
        self.samples[..self.len].iter().filter_map(Option::as_ref)
    }
}

impl<'a, const N: usize> Default for MetricSet<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsDescriptor<'a> {
    /// Component name.
    pub name: &'a str,
    /// Component version marker.
    pub version: u32,
}

impl<'a> MetricsDescriptor<'a> {
    /// Creates a metrics component descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}
