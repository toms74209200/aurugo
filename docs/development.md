# aurugo Development Process

- Status: Draft
- Related: [aurugo Design Doc](design.md) — the product itself

This document describes how aurugo is built with coding agents. What aurugo is and how it works is in the design doc.

## 1. Approach

Agents write the code, and checks decide whether it is accepted. A person sets the direction, answers questions and reads the results, but no step waits for approval.

[shampoo](https://github.com/toms74209200/shampoo) runs this loop. It knows where the current task stands, says what to do next, runs the checks from the agent's hooks, and merges a pull request once its checks pass.

## 2. Setup

The dev container installs everything. Elsewhere, install `shampoo`, `gh` and the Rust toolchain, then enable the Git hook:

```sh
git config core.hooksPath .githooks
```

To start the loop, run `/shampoo-start` in the agent.

## 3. The Life of a Task

| Step | What happens | Checked by |
|---|---|---|
| Take a task | The agent takes an open issue labelled `task` and creates a branch from `master` | — |
| Edit | The agent changes files | Edit checks, after each tool call |
| Finish the task | The agent commits and stops | Task checks |
| Review | Another agent reads the diff against the policies | Findings marked `must` are fixed first |
| Pull request | The branch is pushed and a pull request is opened | GitHub Actions |
| Merge | shampoo merges the pull request, which closes the issue | — |

A failed check sends the work back to editing. When checks keep failing, shampoo asks the agent to repair the checks or the workflow, and turns to a person only when that fails too.

## 4. Rules and Policies

- **A rule** is decided by a command, and its result is not a matter of opinion. Rules are in `.shampoo/rules/`, and the commands they run are in `.shampoo/checks/` and `scripts/`
- **A policy** needs judgment. Policies are in `.shampoo/policies/`; they are given to the agent when a session starts, and used in the review

Each file states its own rule, so this document does not repeat them.

Every check reports its result by exit code: `0` for pass, `1` for a problem in the work, and anything else for a problem in the check itself. Keeping the last two apart stops an agent from rewriting correct code because a tool failed.

## 5. Tests

- **Small tests** are the unit tests in `src/`. They run in one process and touch no files. They cover 100% of the code outside `src/main.rs`, which is possible because everything else is pure
- **Behavior tests** compare the Go output with `rustc` ([design doc](design.md) §7). They start compilers, so they run when a task is finished, not after every edit

## 6. Pull Request Checks

Files named `on-*.yml` in `.github/workflows/` say when a workflow starts and in which order its jobs run. Files named `job-*.yml` hold the steps of one job, and are called by them.

| Workflow | Starts when | Jobs |
|---|---|---|
| `on-pullrequest-rs.yml` | Code, tests, scripts or workflows change | `lint` and `small-test` start together; `coverage` and `behavior-test` follow `small-test` |
| `on-pullrequest-commit.yml` | Always | `commit-message` |

- **shampoo decides from the path filters which workflows a pull request needs**, and merges it when all of them pass. A path missing from a filter means that the pull request is merged without that check. When a check starts to read a new file, its path is added to the rule in `.shampoo/rules/` and to the filter
- **Jobs run the same scripts as the hooks**, so a check gives the same answer locally and on GitHub
- **`small-test` runs the tests and uploads the coverage; `coverage` judges it.** A failed test and missing coverage show as different jobs
- **A job that needs no compiler runs on `ubuntu-slim`**, and the others on `ubuntu-latest`
- **No job pushes a commit**, so every commit of a pull request has been checked, and all jobs have read-only access

## 7. Changing the Checks

- A check is added when a failure shows that it is needed, starting with the cheapest one that catches it
- A check that reports correct code is fixed, not worked around with exceptions
