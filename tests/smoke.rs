use alani_benchmarks::{
    benchmark_catalog, BaselineCatalog, BaselineComparison, BaselineStatus, BaselineThreshold,
    BenchmarkDomain, BenchmarkEnvironment, BenchmarkError, BenchmarkReport, BenchmarkRunMetadata,
    BenchmarkScenario, ComponentStatus, MeasurementWindow, MetricDirection, MetricSample,
    MetricSet, MetricUnit, ReportEvidenceKind, ReportStatus, ScenarioPlan, ScenarioResult,
    BENCHMARK_CATALOG, BENCHMARK_FEATURE_BASELINES, BENCHMARK_KNOWN_FEATURES, BUILTIN_SCENARIOS,
};

fn scenario() -> BenchmarkScenario<'static> {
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
    .with_description("host-mode syscall overhead")
}

#[test]
fn repository_identity_and_catalog_are_stable() {
    let info = alani_benchmarks::component_info();

    assert_eq!(alani_benchmarks::repository_name(), "alani-benchmarks");
    assert_eq!(info.repository, "alani-benchmarks");
    assert_eq!(info.status, ComponentStatus::Experimental);
    assert_eq!(
        alani_benchmarks::module_names(),
        &["scenarios", "metrics", "reports", "baselines"]
    );
    assert_eq!(benchmark_catalog(), BENCHMARK_CATALOG);
    assert_eq!(benchmark_catalog().validate(), Ok(()));
    assert_eq!(
        benchmark_catalog().features & BENCHMARK_FEATURE_BASELINES,
        BENCHMARK_FEATURE_BASELINES
    );
    assert_eq!(BENCHMARK_KNOWN_FEATURES & !benchmark_catalog().features, 0);
}

#[test]
fn built_in_scenarios_cover_required_performance_domains() {
    let plan = ScenarioPlan::<8>::builtins().unwrap();

    assert_eq!(plan.len(), BUILTIN_SCENARIOS.len());
    assert!(plan.find("scheduler_latency").is_some());
    assert!(plan.find("syscall_overhead").is_some());
    assert!(plan.find("memory_allocation").is_some());
    assert!(plan.find("device_call_throughput").is_some());
    assert!(plan.find("inference_latency").is_some());

    let device = plan.find("device_call_throughput").unwrap();
    assert_eq!(device.domain, BenchmarkDomain::Device);
    assert_eq!(device.primary_unit, MetricUnit::OperationsPerSecond);
    assert_eq!(device.primary_direction, MetricDirection::HigherIsBetter);
    assert_eq!(BenchmarkEnvironment::Host.label(), "host");
    assert_eq!(BenchmarkDomain::Cognition.label(), "cognition");
}

#[test]
fn scenario_plan_rejects_duplicates_and_overflow() {
    let item = scenario();
    let mut plan = ScenarioPlan::<1>::new();

    assert_eq!(plan.push(item), Ok(()));
    assert_eq!(plan.push(item), Err(BenchmarkError::CapacityExceeded));

    let mut duplicate = ScenarioPlan::<2>::new();
    assert_eq!(duplicate.push(item), Ok(()));
    assert_eq!(duplicate.push(item), Err(BenchmarkError::DuplicateScenario));

    let invalid = BenchmarkScenario::new(
        "",
        "bad",
        BenchmarkDomain::Syscall,
        "metric",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        "owner",
        "gate",
    );
    assert_eq!(invalid.validate(), Err(BenchmarkError::MissingField));
}

#[test]
fn metrics_and_measurement_windows_validate() {
    let latency = MetricSample::latency_ns("syscall_overhead_ns", 950)
        .with_description("median syscall overhead");
    let throughput = MetricSample::throughput_ops_per_sec("device_call_ops_per_sec", 50_000);
    let mut set = MetricSet::<2>::new();
    let window = MeasurementWindow::new(5, 100, 1_000_000);

    assert_eq!(latency.validate(), Ok(()));
    assert_eq!(throughput.unit.label(), "ops_per_sec");
    assert_eq!(throughput.direction.label(), "higher_is_better");
    assert_eq!(window.validate(), Ok(()));
    assert_eq!(window.operations_per_second(100), Ok(100_000));

    assert_eq!(set.push(latency), Ok(()));
    assert_eq!(set.push(throughput), Ok(()));
    assert_eq!(
        set.push(MetricSample::bytes("memory_bytes", 4096)),
        Err(BenchmarkError::CapacityExceeded)
    );
    assert_eq!(set.find("syscall_overhead_ns").unwrap().value, 950);
    assert_eq!(
        MeasurementWindow::new(0, 0, 0).validate(),
        Err(BenchmarkError::InvalidMeasurement)
    );
}

#[test]
fn baselines_classify_lower_and_higher_better_metrics() {
    let syscall_baseline = BaselineThreshold::new(
        "syscall_overhead",
        "syscall_overhead_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        1_000,
    )
    .with_thresholds(10, 25)
    .with_approval_gate("mvk.performance.syscall");
    let device_baseline = BaselineThreshold::new(
        "device_call_throughput",
        "device_call_ops_per_sec",
        MetricUnit::OperationsPerSecond,
        MetricDirection::HigherIsBetter,
        10_000,
    )
    .with_thresholds(10, 25);
    let mut catalog = BaselineCatalog::<4>::new();

    assert_eq!(catalog.push(syscall_baseline), Ok(()));
    assert_eq!(catalog.push(device_baseline), Ok(()));
    assert_eq!(
        catalog.push(syscall_baseline),
        Err(BenchmarkError::DuplicateBaseline)
    );

    let pass = catalog
        .compare(
            "syscall_overhead",
            MetricSample::latency_ns("syscall_overhead_ns", 900),
        )
        .unwrap();
    let warn = catalog
        .compare(
            "syscall_overhead",
            MetricSample::latency_ns("syscall_overhead_ns", 1_050),
        )
        .unwrap();
    let fail = catalog
        .compare(
            "syscall_overhead",
            MetricSample::latency_ns("syscall_overhead_ns", 1_500),
        )
        .unwrap();
    let throughput_warn = catalog
        .compare(
            "device_call_throughput",
            MetricSample::throughput_ops_per_sec("device_call_ops_per_sec", 9_500),
        )
        .unwrap();
    let missing = catalog
        .compare("unknown", MetricSample::latency_ns("missing_ns", 1))
        .unwrap();

    assert_eq!(pass.status, BaselineStatus::Pass);
    assert_eq!(warn.status, BaselineStatus::Warn);
    assert_eq!(fail.status, BaselineStatus::Fail);
    assert!(fail.is_failure());
    assert_eq!(throughput_warn.status, BaselineStatus::Warn);
    assert_eq!(missing.status, BaselineStatus::Missing);
    assert_eq!(
        syscall_baseline.compare(MetricSample::bytes("syscall_overhead_ns", 100)),
        Err(BenchmarkError::MetricMismatch)
    );
}

#[test]
fn reports_preserve_reproducibility_and_gate_summary() {
    let scenario = scenario();
    let metric = MetricSample::latency_ns("syscall_overhead_ns", 1_050);
    let baseline = BaselineThreshold::new(
        "syscall_overhead",
        "syscall_overhead_ns",
        MetricUnit::Nanoseconds,
        MetricDirection::LowerIsBetter,
        1_000,
    )
    .with_thresholds(10, 25);
    let comparison = baseline.compare(metric).unwrap();
    let result = ScenarioResult::new(
        scenario,
        metric,
        MeasurementWindow::new(5, 50, 1_000_000),
        comparison,
    );
    let metadata = BenchmarkRunMetadata::new(
        "run-001",
        "build-abc",
        "host-smoke",
        BenchmarkEnvironment::Host,
    )
    .with_time(100, 2_000)
    .with_evidence(ReportEvidenceKind::HostSmoke);
    let mut report = BenchmarkReport::<2>::new(metadata);

    assert_eq!(result.validate(), Ok(()));
    assert_eq!(report.push(result), Ok(()));
    assert_eq!(report.summary().total, 1);
    assert_eq!(report.summary().warned, 1);
    assert_eq!(report.status(), ReportStatus::Warn);
    assert_eq!(report.validate(), Ok(()));
    assert_eq!(
        report.find("syscall_overhead").unwrap().comparison,
        comparison
    );

    let missing = ScenarioResult::new(
        scenario,
        MetricSample::latency_ns("syscall_overhead_ns", 1_200),
        MeasurementWindow::new(1, 1, 10),
        BaselineComparison::new(
            "syscall_overhead",
            "syscall_overhead_ns",
            BaselineStatus::Missing,
            1_200,
            0,
        ),
    );
    assert_eq!(report.push(missing), Err(BenchmarkError::DuplicateScenario));
}

#[test]
fn empty_report_is_incomplete() {
    let metadata = BenchmarkRunMetadata::new(
        "run-002",
        "build-abc",
        "host-smoke",
        BenchmarkEnvironment::Host,
    )
    .with_time(100, 1_000);
    let report = BenchmarkReport::<1>::new(metadata);

    assert_eq!(report.status(), ReportStatus::Incomplete);
    assert_eq!(report.validate(), Err(BenchmarkError::ReportIncomplete));
    assert!(ReportStatus::Fail.is_failure());
}
