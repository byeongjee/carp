from pathlib import Path

from evaluation.benchmark import Benchmark, Parameter


def args(
    inputs: dict[str, Path], sink: Path, parameters: dict[str, Parameter]
) -> list[str]:
    return [
        "selfplay",
        str(parameters["hash_mb"]),
        str(parameters["moves"]),
        str(parameters["nodes"]),
    ]


BENCHMARK = Benchmark(
    crate="engine",
    manifest="benchmarks/carp/Cargo.toml",
    inputs={},
    parameters={"hash_mb": 4096, "moves": 50, "nodes": 1_000_000},
    args=args,
    trigger_at_s=10.0,
)
