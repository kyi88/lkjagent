# Local Endpoint Runbook

## Purpose

This file owns the operator steps for running real benchmarks against a local
OpenAI-compatible endpoint, with LM Studio as the reference manual path.

## LM Studio

Load one model in LM Studio and start its local server. Configure the endpoint
base URL for lkjagent; the client appends the chat-completions route.

For Docker benchmark runs on Windows or WSL, the agent container reaches the
host through `host.docker.internal`:

```sh
export LKJAGENT_ENDPOINT_URL=http://host.docker.internal:1234
export LKJAGENT_MODEL=local-model
```

If a host-side preflight cannot resolve `host.docker.internal`, override only
the preflight command and leave the benchmark value unchanged:

```sh
LKJAGENT_ENDPOINT_URL=http://localhost:1234 \
cargo run -p lkjagent-xtask -- benchmark endpoint-check
```

## Preflight

`endpoint-check` sends the same narrow chat-completions shape used by the
runtime: non-streaming messages, `max_tokens`, sampling fields, and the
`</act>` stop sequence.

```sh
cargo run -p lkjagent-xtask -- benchmark endpoint-check
```

The command uses `LKJAGENT_API_KEY` when set and honors
`LKJAGENT_ENDPOINT_TIMEOUT_SECONDS`. If these values live in `.env`, the
preflight reads them from the repository root.

Success proves HTTP reachability and response shape. It does not score model
quality. A missing `usage` field is reported because token accounting becomes
less informative, but the runtime tolerates missing usage fields.

## Real Benchmark

Run the tiny suite after preflight succeeds:

```sh
cargo run -p lkjagent-xtask -- benchmark run --suite tiny --data data/benchmark
```

Save the printed report path, the generated `summary.md`, and task transcript
paths. Compare two runs with:

```sh
cargo run -p lkjagent-xtask -- benchmark compare old.tsv new.tsv
```

## Status

implemented
