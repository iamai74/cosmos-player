# CosmosPlayer

CosmosPlayer is a Rust media playback library. The project is being developed around a stable public `Player` API, deterministic lifecycle and concurrency behavior, explicit native-resource ownership, and a backend architecture that prioritizes Apple system capabilities before bundled fallback implementations.

> **Project status:** early implementation stage. The architecture and implementation plan are documented, but the presence of a documented feature or test scenario does not mean it has been implemented or verified.

## Repository layout

```text
.
├── Agents.md
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   └── cosmos-player/
│       ├── Cargo.toml
│       └── src/
└── docs/
    ├── Architecture/
    │   ├── README.md
    │   └── CosmosPlayer_Architecture_and_API.md
    ├── Development.md
    ├── ImplementationPlan.md
    └── TestingStrategy.md
```

The tree above describes the intended documentation layout; source-code modules will be added incrementally as implementation slices are completed.

## Start here

1. Read [Agents.md](Agents.md) before using an AI coding agent.
2. Read the [architecture specification](docs/Architecture/CosmosPlayer_Architecture_and_API.md) for normative API and behavior contracts.
3. Read [Development.md](docs/Development.md) for local development workflow.
4. Read [TestingStrategy.md](docs/TestingStrategy.md) for verification expectations.
5. Read [ImplementationPlan.md](docs/ImplementationPlan.md) before selecting implementation work.

## Architecture at a glance

- Public facade: `Player`; implementation engine remains private.
- Language/toolchain: Rust stable, Edition 2024.
- Initial platform direction: Apple platforms.
- Backend policy: Apple System first, bundled backend as fallback where supported.
- Initial source direction: local media and network sources, with progressive HTTP and HLS in the planned scope.
- Public API and concurrency semantics are specified before implementation; agents must not infer behavior from the current scaffold.

## Current implementation status

The repository began as a minimal Cargo workspace. Treat the architecture document as the specification of intended behavior, not as evidence that the corresponding code exists.

Implementation progress must be reflected in code, tests, and the implementation plan. Do not mark a slice complete solely because its design or test cases are documented.

## License

License terms have not yet been established in this repository. Do not assume that the project is licensed until a license file is added.
