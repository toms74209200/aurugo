# Tasks

The goal is aurugo as `docs/design.md` describes it.

- A task is an open issue of https://github.com/toms74209200/aurugo/issues labelled `task`. Its body says what makes it done under `## Done when`. Issues without the label, such as the questions `shampoo ask` opens, are not tasks
- A task names each task it needs first on a line `Depends on #<n>`, and is not taken before those are closed
- Take the oldest open task that can be taken. When none is open, stop
- A task too large for one pull request is split into smaller task issues, and the original is closed with a comment that links them
- The pull request of a task closes its issue: its body carries `Closes #<number>`
- An accepted `task` finding is opened as a task issue
- A mistranslation, where the Go code compiles but behaves differently, comes before new coverage
- The agent that runs the loop does not write the code: it gives each task to an agent of its own, and the review to another one
- A task that needs a new structure is designed before it is implemented, by an agent that tries the risky parts in code first
- The edit checks run on the working tree after every tool call of every agent, so each change to a broken tree counts as another failure of the checks. What they report is fixed before anything else is changed, and a wide change is made in steps that each pass them
- Work, experiments included, happens in the working tree and builds into its `target/`: a copy of the repository elsewhere builds everything again and fills the disk. An experiment that breaks the code is small, starts from a commit of the work so far, and is undone at once by restoring that commit. The programs that it builds run under `scripts/limit.sh`, which stops them at the limits of time, memory and file size that the checks have
- A program that compares aurugo with `rustc` is kept in `tests/fixtures/` when it shows something new, and removed when it does not
- What is learned about how to work goes into the policies, the rules or this file, where every agent reads it, not into the memory of one agent
