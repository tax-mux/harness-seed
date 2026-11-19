# Wire Protocol (JSON)


How CUI / GUI / other-language hosts talk to `ReActLoop` as one JSON object per line (protocol version 1). Divergent call shapes raise embed cost; one contract serves many fronts. It does not replace the human text REPL (`--json` off).

Host sends a line, the engine runs, one line comes back.

Glossary: [glossary.md](glossary.md) · [JP](../../ja/architecture/11_ワイヤプロトコル.md)

## Transport

- **JSON Lines**: one line = one request, one line = one response (`cargo run -- --json`)
- **Library**: `ReActLoop::handle_wire_json` / `handle_wire_request`
- Human text REPL (without `--json`) unchanged

## Request

### `turn` — run one turn

```json
{
  "type": "turn",
  "user_input": "list files in src",
  "options": {
    "include_trace": true,
    "include_plan": true,
    "include_context": true,
    "max_observation_chars": 8000
  }
}
```

All `options` are optional (default: include trace / plan / context).

### `session_clear` — reset short-term memory

```json
{ "type": "session_clear" }
```

### `session_export` — snapshot short-term memory

For hosts that store conversation blobs per user.

```json
{ "type": "session_export" }
```

### `session_import` — restore short-term memory

`session` is `SessionMemory` JSON (`turns` / `max_turns` / `max_chars_per_field` / `prompt_policy`).  
Semantic errors (e.g. `max_turns` = 0) return `ok=false` and **do not replace** the current session.  
A malformed or missing `session` object fails request JSON parse (`protocol_error`).

```json
{
  "type": "session_import",
  "session": {
    "turns": [{ "user_input": "help", "answer": "..." }],
    "max_turns": 8,
    "max_chars_per_field": 2000,
    "prompt_policy": "include_prior"
  }
}
```

`prompt_policy` is `include_prior` (inject Previous turns) or `omit_prior` (omit them).

### `ping` — environment check

```json
{ "type": "ping" }
```

## Response

### `turn` success

```json
{
  "type": "turn",
  "version": 1,
  "ok": true,
  "answer": "...",
  "steps_used": 3,
  "session_turns": 1,
  "trace": { "thoughts": [], "actions": [], "observations": [] },
  "plan": null,
  "subtask_results": [],
  "context": { "llm_calls": 2, "prompt_tokens": 1200, "token_source": "estimated" }
}
```

### `turn` failure (e.g. step cap)

```json
{
  "type": "turn",
  "version": 1,
  "ok": false,
  "answer": "",
  "steps_used": 0,
  "session_turns": 0,
  "error": { "code": "max_steps_exceeded", "message": "..." }
}
```

### `session_clear`

```json
{ "type": "session_clear", "version": 1, "ok": true, "session_turns": 0 }
```

### `session_export`

```json
{
  "type": "session_export",
  "version": 1,
  "ok": true,
  "session_turns": 1,
  "session": {
    "turns": [{ "user_input": "help", "answer": "..." }],
    "max_turns": 8,
    "max_chars_per_field": 2000,
    "prompt_policy": "omit_prior"
  }
}
```

### `session_import` (success)

```json
{ "type": "session_import", "version": 1, "ok": true, "session_turns": 1 }
```

### `session_import` (semantic error; existing session kept)

```json
{
  "type": "session_import",
  "version": 1,
  "ok": false,
  "session_turns": 1,
  "error": { "code": "invalid_session", "message": "max_turns must be >= 1" }
}
```

### `ping`

```json
{
  "type": "ping",
  "version": 1,
  "runtime": { "os": "windows", "arch": "x86_64", "shell_label": "...", "shell_program": "pwsh" },
  "harness_version": "0.2.0"
}
```

### `protocol_error` (JSON parse failure)

```json
{ "type": "protocol_error", "version": 1, "ok": false, "message": "..." }
```

## Related

- Implementation: `src/protocol.rs`
- ReAct core: [08_react-implementation.md](08_react-implementation.md)
