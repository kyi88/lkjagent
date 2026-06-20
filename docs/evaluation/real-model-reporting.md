# Real Model Reporting

## Purpose

This file owns the report facts an operator records when using a real local
model to evaluate lkjagent.

## Required Facts

Every real-model report names:

- model label from `LKJAGENT_MODEL`,
- endpoint host from the benchmark TSV,
- model family and quantization when the operator knows them,
- GPU and memory class when relevant to latency or failures,
- context length from `LKJAGENT_CONTEXT_LENGTH` or the runtime default,
- benchmark command and report path,
- score line from `summary.md`,
- task ids with failures worth investigating,
- transcript paths for those failures.

The generated `summary.md` records model and endpoint facts. Operators fill
hardware and context notes from the local run environment.

Do not report a harness error, endpoint timeout, or missing endpoint config as
model capability. Report it as operational data with the exact failure reason.

## Failure Tags

Use these tags when summarizing failed real runs:

- `endpoint`: connection, timeout, malformed response, or context overflow.
- `parse`: completion did not become one valid action.
- `tool`: a tool rejected parameters or failed while executing.
- `loop`: repeated invalid action class or repeated no-progress action.
- `premature-done`: `agent.done` appeared before required evidence.
- `artifact`: judge failed because the requested file or tree was incomplete.

## Handoff Shape

Send the author a compact handoff:

```text
model:
hardware:
command:
summary:
interesting failures:
transcripts:
```

Attach or paste only the focused transcript spans needed to reproduce a
failure. The full benchmark directory remains the source of truth.

## Status

implemented
