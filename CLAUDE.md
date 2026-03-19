# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run

```bash
cargo build                # dev build
cargo build --release      # release build
cargo run -- <args>        # run with arguments
```

No tests or linter are configured yet.

## What This Project Does

**apigen** is a runtime CLI tool that reads OpenAPI 3.x specs and dynamically generates clap subcommand trees — no codegen, no Rust toolchain needed on the user's machine. A single binary handles everything:

```
apigen add <spec-file> [--name <n>] [--base-url <url>]   # register an API
apigen <api> <resource> <endpoint> [--param value ...]    # make HTTP calls
apigen auth <api> --set <scheme> <value>                  # store credentials
apigen list / remove <api>                                # manage registry
```

## Architecture

The pipeline flows in one direction: **spec → internal model → clap tree → resolved request → HTTP call → formatted output**.

1. **Spec ingestion** (`spec/`): Load file → parse JSON/YAML via `openapiv3` crate → normalize into internal `ApiSpec` (resolving `$ref`s, grouping by tags, kebab-casing operation IDs).

2. **Dynamic CLI** (`cli/builder.rs`): At startup, `main.rs` loads all registered specs from `~/.apigen/apis/` and calls `build_api_command()` for each, producing a 3-level clap tree: `api → resource → endpoint`. Parameters become `--long` flags; endpoints with request bodies get `--body`; all endpoints get `--raw`.

3. **Dispatch** (`cli/dispatcher.rs`): After clap parses args, `resolve()` maps `ArgMatches` back to the matched `Endpoint` and segregates parameters by location (path/query/header) into a `ResolvedRequest`.

4. **Auth injection** (`http/auth_injector.rs`): Before the HTTP call, stored credentials from `~/.apigen/credentials.json` are injected as headers or query params based on the spec's security scheme definitions.

5. **HTTP execution** (`http/client.rs`): Path template substitution, then reqwest sends the request.

6. **Output** (`output/formatter.rs`): Default is a JSON envelope `{status, headers, body}` for agent consumption. `--raw` outputs the body only.

## Key Conventions

- **Internal model types** (`model/`) are intentionally separate from `openapiv3` types — all normalization happens in `spec/normalizer.rs`, and downstream code never touches `openapiv3` directly.
- **Exit codes**: 0 = success (2xx), 1 = client error (4xx), 2 = server error (5xx), 3 = tool/internal error.
- **Storage**: Specs live at `~/.apigen/apis/<name>.json`, credentials at `~/.apigen/credentials.json`. Both are plain JSON.
- **Naming**: All CLI-facing names (resources, endpoints, parameters) are kebab-cased via `to_kebab_case()` in the normalizer.
- **Static vs dynamic commands**: `add`, `list`, `remove`, `auth` are hardcoded in `main.rs`. Every registered API becomes a dynamic subcommand built at startup.
