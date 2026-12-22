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

## 5. Changing the Checks

- A check is added when a failure shows that it is needed, starting with the cheapest one that catches it
- A check that reports correct code is fixed, not worked around with exceptions
- Two baselines record what does not meet a rule yet: the coverage threshold in `scripts/judge-coverage.sh` and the functions in `scripts/mut-baseline.txt`. They only move toward the rule
