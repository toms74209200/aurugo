# Tasks

The goal is aurugo as `docs/design.md` describes it.

- A task is an open issue of https://github.com/toms74209200/aurugo/issues labelled `task`. Its body says what makes it done under `## Done when`. Issues without the label, such as the questions `shampoo ask` opens, are not tasks
- A task names each task it needs first on a line `Depends on #<n>`, and is not taken before those are closed
- Take the oldest open task that can be taken. When none is open, stop
- A task too large for one pull request is split into smaller task issues, and the original is closed with a comment that links them
- The pull request of a task closes its issue: its body carries `Closes #<number>`
- An accepted `task` finding is opened as a task issue
- A mistranslation, where the Go code compiles but behaves differently, comes before new coverage
