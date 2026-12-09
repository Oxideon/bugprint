# Bugprint

> **Every bug leaves a fingerprint.**

Bugprint is a local-first, privacy-first developer tool built in Rust that captures bugs directly from a development environment, collects diagnostic context, and packages everything into a portable `.bugprint` report that other developers can inspect and investigate without manually reconstructing the environment.

---

## Why Bugprint?

Bug reports often lack the context needed to reproduce or diagnose an issue quickly. Investigating a failure frequently means chasing down scattered details across terminals, logs, config files, and machines:

- Which operating system, architecture, or kernel version was running?
- Which language runtime and dependency versions were installed?
- What environment variables or configuration settings were active?
- What happened in logs, stack traces, or exit codes right before the failure?
- Why does it fail on one machine and pass on another?

Bugprint brings this context together into a structured, shareable bundle so another developer can start investigating immediately.

---

## Core Workflow

Bugprint centers on five operations:

1. **Capture** — Collect diagnostic context from the environment where the failure occurred.
2. **Analyze** — Surface errors, anomalies, repeated failures, and environment differences.
3. **Package** — Organize diagnostic data into a structured, portable bundle.
4. **Share** — Share the archive with teammates, maintainers, or contributors with explicit consent.
5. **Reproduce** — Help another developer inspect and reconstruct the relevant conditions safely.

---

## Key Features

- **Environment Snapshot (`bugprint inspect`)**: Captures OS and hardware details, detected language runtimes (Node.js, Python, Rust, Java, Go, Ruby, .NET, and more), project dependencies and lockfiles, Git repository and working-tree status, project metadata, and environment variable summaries with automatic redaction of secrets.
- **Diagnostic Collection (`bugprint collect`)**: Gathers application logs, error messages, stack traces, process exit codes, crash reports, system diagnostics, and user-provided log files across stacks and log formats.
- **Diagnostic Analysis (`bugprint analyze`)**: Groups repeated errors, highlights relevant stack traces, flags missing dependencies or suspicious environment differences, and correlates timestamped events.
- **Portable Reproduction Bundles (`bugprint capture`)**: Packages structured diagnostics into a `.bugprint` archive containing a manifest, integrity metadata, environment/diagnostic/project snapshots, and reproduction notes.
- **Safe Bundle Inspection (`bugprint view` & `bugprint validate`)**: Inspects bundles and validates integrity without extracting everything manually—treating imported archives as untrusted input and never auto-executing scripts, commands, or binaries.
- **Environment Comparison (`bugprint diff`)**: Compares two `.bugprint` reports side by side across OS, runtimes, dependencies, Git state, environment config, and hardware resources.
- **Collection Profiles**: Focuses capture with `--profile runtime`, `--profile crash`, `--profile network`, `--profile dependencies`, or `--profile full` while respecting exclusions, size limits, and redaction rules.
- **Privacy & Security First**: Redacts common secrets, tokens, passwords, and API keys automatically, hides sensitive environment variable values by default, avoids collecting source-code diffs unless opted in, enforces file-size limits, and requires explicit confirmation before sharing.

---

## CLI Overview

| Command                               | Description                                                          |
| :------------------------------------ | :------------------------------------------------------------------- |
| `bugprint init`                       | Initialize Bugprint configuration in a project                       |
| `bugprint inspect`                    | Inspect the current environment and print a summary report           |
| `bugprint capture`                    | Capture diagnostics and generate a `.bugprint` bundle                |
| `bugprint collect`                    | Collect selected diagnostic sources                                  |
| `bugprint analyze <bundle>`           | Analyze a report or collected diagnostics for anomalies and patterns |
| `bugprint view <bundle>`              | Inspect bundle contents, logs, dependencies, and integrity           |
| `bugprint diff <bundle-a> <bundle-b>` | Compare two reproduction bundles to spot environment differences     |
| `bugprint validate <bundle>`          | Validate bundle structure and integrity                              |
| `bugprint config`                     | Manage Bugprint configuration, profiles, and exclusions              |

---

---

## What is the `.bugprint` directory and what does it do?

The `.bugprint/` directory is the directory which stores the following data of the whole tool:

1. _Configuration_: Settings that describe how Bugprint should behave.
2. _Generated data_: Reports, temporary files, and cached information.
3. _Internal metadata_: Information Bugprint needs to maintain its own operations.

### 1. Proposed `.bugprint/` structure

```bash
.bugprint/ [Project workspace]
    ├── config.toml
    ├── Project configuration
    ├── .gitignore [Generated data exclusions]
    ├── reports/ [Optional]
    └── cache/ [Optional]
```

> Initially only `config.toml` and `.gitignore` are created by the `bugprint init` command by default. The `reports/` and `cache/` directories should be created lazily, only when actually needed.

### 2. Responsibilities of each file and directory

#### A. `config.toml`

This is the project's configuration file. It contains only project-specific settings and overrides.

```toml
schema_version = 1

[project]
name = "my-project"

[collection]
collect_git = true
collect_dependencies = true
collect_logs = true

[privacy]
redact_secrets = true

[limits]
max_bundle_size = "50MB"

[exclusions]
directories = [
    "node_modules",
    "target",
    "vendor"
]

files = [
    ".env",
    ".env.*"
]
```

#### B. `.gitignore`

This file prevents generated Bugprint data from accidentally entering the project's Git history.

```gitignore
# Generated diagnostic reports
/reports/

# Temporary Bugprint data
/cache/
```

> One important distinction: .bugprint/config.toml should normally be committed to Git.

Because project configuration can be shared across a development team. Everyone working on the project can benefit from the same collection preferences and exclusions.

Generated reports and temporary data, however, should remain untracked by default.

#### C. `reports/`

This directory stores generated diagnostic bundles when the user chooses project-local report storage.

```
reports/
├── report-20261209-143000.bugprint
├── report-20261209-161500.bugprint
└── report-20261210-091200.bugprint
```

#### D. `cache/`

This directory stores temporary information that can be regenerated.

Potential uses:

- Cached project metadata.
- Cached dependency inspection results.
- Temporary diagnostic processing data.
- Intermediate information during bundle generation.

> This will be introduced in the later version of this project.

---
