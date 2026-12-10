# xmip-core-report-dora

DORA, as the Regulation Quest probes it (ADR-0072, amendment 2026-12-09).
Regulation (EU) 2022/2554 on digital operational resilience for the
financial sector, with Implementing Regulation (EU) 2024/2956 and Delegated
Regulation (EU) 2025/301: the safeguards of `xmip-core-report-safeguard`,
the keys and the wire, and the financial entity's register, contracts,
incident reports and tests.

| Item | What it is |
| --- | --- |
| `Dora` | The `report::Regulation`, offered on every surface as `DORA`, its requirements in order |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-09; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
