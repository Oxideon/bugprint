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
