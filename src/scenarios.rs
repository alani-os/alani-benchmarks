//! Benchmark scenario definitions and fixed scenario plans.
//!
//! Scenarios describe what is being measured, who owns the gate, which
//! subsystem is under test, and which metric should be compared against a
//! baseline.

use crate::metrics::{MetricDirection, MetricUnit};
use crate::{BenchmarkError, BenchmarkResult};

/// Maximum stable scenario name length.
pub const MAX_SCENARIO_NAME_LEN: usize = 96;

/// Maximum scenario description length.
pub const MAX_SCENARIO_DESCRIPTION_LEN: usize = 256;

/// Maximum owner or approval gate label length.
pub const MAX_OWNER_LABEL_LEN: usize = 96;

/// Built-in scenario count for the MVK skeleton.
pub const BUILTIN_SCENARIO_COUNT: usize = 7;

/// Benchmark subsystem domain.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchmarkDomain {
    /// Scheduler latency and fairness.
    Scheduler = 1,
    /// Syscall dispatch overhead.
    Syscall = 2,
    /// Memory allocation and mapping.
    Memory = 3,
    /// IPC messaging.
    Ipc = 4,
    /// Filesystem metadata and data-path operations.
    Filesystem = 5,
    /// Storage block or volume operations.
    Storage = 6,
    /// Device call throughput.
    Device = 7,
    /// Cognitive model inference and retrieval.
    Cognition = 8,
}

impl BenchmarkDomain {
    /// Stable domain label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Scheduler => "scheduler",
            Self::Syscall => "syscall",
            Self::Memory => "memory",
            Self::Ipc => "ipc",
            Self::Filesystem => "filesystem",
            Self::Storage => "storage",
            Self::Device => "device",
            Self::Cognition => "cognition",
        }
    }
}

/// Benchmark execution environment.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchmarkEnvironment {
    /// Host-mode unit or integration test.
    Host = 1,
    /// Deterministic simulator.
    Simulator = 2,
    /// Emulator such as QEMU.
    Emulator = 3,
    /// Hardware target.
    Hardware = 4,
}

impl BenchmarkEnvironment {
    /// Stable environment label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Simulator => "simulator",
            Self::Emulator => "emulator",
            Self::Hardware => "hardware",
        }
    }
}

/// Benchmark reproducibility mode.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReproducibilityMode {
    /// Fully deterministic inputs and scheduling.
    Deterministic = 1,
    /// Controlled host-mode variance.
    HostControlled = 2,
    /// Hardware-dependent run.
    HardwareDependent = 3,
}

impl ReproducibilityMode {
    /// Stable reproducibility label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Deterministic => "deterministic",
            Self::HostControlled => "host_controlled",
            Self::HardwareDependent => "hardware_dependent",
        }
    }
}

/// One benchmark scenario contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BenchmarkScenario<'a> {
    /// Stable scenario identifier.
    pub id: &'a str,
    /// Human-readable scenario name.
    pub name: &'a str,
    /// Subsystem domain.
    pub domain: BenchmarkDomain,
    /// Execution environment.
    pub environment: BenchmarkEnvironment,
    /// Reproducibility mode.
    pub reproducibility: ReproducibilityMode,
    /// Primary metric name produced by the scenario.
    pub primary_metric: &'a str,
    /// Primary metric unit.
    pub primary_unit: MetricUnit,
    /// Primary metric comparison direction.
    pub primary_direction: MetricDirection,
    /// Scenario owner.
    pub owner: &'a str,
    /// Approval gate or release evidence label.
    pub approval_gate: &'a str,
    /// Scenario description.
    pub description: &'a str,
}

impl<'a> BenchmarkScenario<'a> {
    /// Creates a benchmark scenario contract.
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        id: &'a str,
        name: &'a str,
        domain: BenchmarkDomain,
        primary_metric: &'a str,
        primary_unit: MetricUnit,
        primary_direction: MetricDirection,
        owner: &'a str,
        approval_gate: &'a str,
    ) -> Self {
        Self {
            id,
            name,
            domain,
            environment: BenchmarkEnvironment::Host,
            reproducibility: ReproducibilityMode::Deterministic,
            primary_metric,
            primary_unit,
            primary_direction,
            owner,
            approval_gate,
            description: "",
        }
    }

    /// Sets the execution environment.
    pub const fn with_environment(mut self, environment: BenchmarkEnvironment) -> Self {
        self.environment = environment;
        self
    }

    /// Sets the reproducibility mode.
    pub const fn with_reproducibility(mut self, reproducibility: ReproducibilityMode) -> Self {
        self.reproducibility = reproducibility;
        self
    }

    /// Sets a scenario description.
    pub const fn with_description(mut self, description: &'a str) -> Self {
        self.description = description;
        self
    }

    /// Validates required labels and documented length ceilings.
    pub const fn validate(self) -> BenchmarkResult<()> {
        if self.id.is_empty()
            || self.name.is_empty()
            || self.primary_metric.is_empty()
            || self.owner.is_empty()
            || self.approval_gate.is_empty()
        {
            return Err(BenchmarkError::MissingField);
        }
        if self.id.len() > MAX_SCENARIO_NAME_LEN
            || self.name.len() > MAX_SCENARIO_NAME_LEN
            || self.primary_metric.len() > MAX_SCENARIO_NAME_LEN
            || self.owner.len() > MAX_OWNER_LABEL_LEN
            || self.approval_gate.len() > MAX_OWNER_LABEL_LEN
            || self.description.len() > MAX_SCENARIO_DESCRIPTION_LEN
        {
            return Err(BenchmarkError::FieldTooLong);
        }
        Ok(())
    }
}

/// Built-in MVK benchmark scenarios required by the performance spec.
pub const BUILTIN_SCENARIOS: [BenchmarkScenario<'static>; BUILTIN_SCENARIO_COUNT] = [
    BenchmarkScenario::new(
        "scheduler_latency",
        "Scheduler latency",
        BenchmarkDomain::Scheduler,
        "scheduler_latency_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.scheduler",
    )
    .with_description("Measures scheduler handoff latency in deterministic host mode."),
    BenchmarkScenario::new(
        "syscall_overhead",
        "Syscall overhead",
        BenchmarkDomain::Syscall,
        "syscall_overhead_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.syscall",
    )
    .with_description("Measures dispatch overhead for the minimal syscall path."),
    BenchmarkScenario::new(
        "memory_allocation",
        "Memory allocation",
        BenchmarkDomain::Memory,
        "memory_allocation_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.memory",
    )
    .with_description("Measures fixed-size memory allocation or mapping cost."),
    BenchmarkScenario::new(
        "ipc_round_trip",
        "IPC round trip",
        BenchmarkDomain::Ipc,
        "ipc_round_trip_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.ipc",
    )
    .with_description("Measures host-mode message round-trip latency."),
    BenchmarkScenario::new(
        "filesystem_metadata",
        "Filesystem metadata",
        BenchmarkDomain::Filesystem,
        "filesystem_metadata_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.filesystem",
    )
    .with_description("Measures deterministic metadata lookup or path operation cost."),
    BenchmarkScenario::new(
        "device_call_throughput",
        "Device call throughput",
        BenchmarkDomain::Device,
        "device_call_ops_per_sec",
        MetricUnit::OperationsPerSecond,
        MetricDirection::HigherIsBetter,
        "Performance team",
        "mvk.performance.device",
    )
    .with_description("Measures device-call throughput using a host-mode fake device."),
    BenchmarkScenario::new(
        "inference_latency",
        "Inference latency",
        BenchmarkDomain::Cognition,
        "inference_latency_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "Performance team",
        "mvk.performance.cognition",
    )
    .with_description("Measures mock inference latency under a bounded deterministic budget."),
];

/// Fixed-capacity benchmark scenario plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioPlan<'a, const N: usize> {
    scenarios: [Option<BenchmarkScenario<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> ScenarioPlan<'a, N> {
    /// Creates an empty scenario plan.
    pub const fn new() -> Self {
        Self {
            scenarios: [None; N],
            len: 0,
        }
    }

    /// Creates a plan from the built-in scenarios when capacity is sufficient.
    pub fn builtins() -> BenchmarkResult<Self> {
        let mut plan = Self::new();
        for scenario in BUILTIN_SCENARIOS {
            plan.push(scenario)?;
        }
        Ok(plan)
    }

    /// Returns the number of scenarios.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the plan is empty.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns fixed scenario capacity.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Pushes a validated scenario.
    pub fn push(&mut self, scenario: BenchmarkScenario<'a>) -> BenchmarkResult<()> {
        scenario.validate()?;
        if self.len == N {
            return Err(BenchmarkError::CapacityExceeded);
        }
        if self.find(scenario.id).is_some() {
            return Err(BenchmarkError::DuplicateScenario);
        }
        self.scenarios[self.len] = Some(scenario);
        self.len += 1;
        Ok(())
    }

    /// Finds a scenario by identifier.
    pub fn find(&self, id: &str) -> Option<&BenchmarkScenario<'a>> {
        self.iter().find(|scenario| scenario.id == id)
    }

    /// Returns a scenario by zero-based index.
    pub fn scenario(&self, index: usize) -> Option<&BenchmarkScenario<'a>> {
        if index < self.len {
            self.scenarios[index].as_ref()
        } else {
            None
        }
    }

    /// Iterates over planned scenarios.
    pub fn iter(&self) -> impl Iterator<Item = &BenchmarkScenario<'a>> {
        self.scenarios[..self.len].iter().filter_map(Option::as_ref)
    }
}

impl<'a, const N: usize> Default for ScenarioPlan<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenariosDescriptor<'a> {
    /// Component name.
    pub name: &'a str,
    /// Component version marker.
    pub version: u32,
}

impl<'a> ScenariosDescriptor<'a> {
    /// Creates a scenarios component descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}
