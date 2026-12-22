# aurugo: A Rust-to-Go Transpiler — Design Doc

- Status: Draft
- Related: [aurugo Development Process](development.md) — how aurugo is built

## 1. Overview

aurugo translates ordinary Rust code into Go code that behaves the same. A program is written and checked in Rust, and built and shipped as Go.

This document says what aurugo should be, and why.

## 2. Background

**What a machine can prove matters more than before.** More and more code is written by agents, faster than people can read it. Rust proves a lot at compile time: a `match` covers every case, a failure or a missing value is part of the type, and a value does not change unless the code says so. In Go, the same mistakes compile, and only a test or a user finds them.

**Every dependency is a risk.** It is code from someone else that runs with the program's rights, and each update brings in more of it. Choosing good packages does not solve this, because a good package can be taken over. Having fewer of them does. Go's standard library contains HTTP, TLS, JSON and archives, so a program can do without packages. Rust keeps its standard library small on purpose, and leaves these to packages.

So the strength of Rust is in the source code, and the strength of Go is in what surrounds the program. They do not compete for the same place, and a translation can have both.

## 3. Goals and Non-Goals

### 3.1 Goals

| Goal | Why |
|---|---|
| Translate general safe Rust, written without aurugo in mind | If only a subset works, the subset decides how people write, and Rust loses the features it was chosen for |
| Keep the behavior, or refuse to translate | A wrong translation is worse than none: it compiles, it looks checked, and nobody looks for the mistake there |
| Write Go that a person can read | People have to debug what they ship, and a translator that can be inspected needs less trust |
| Depend on nothing, in aurugo and in its output | A tool that exists to avoid dependencies should not be a way for them to come in |

### 3.2 Non-Goals

| Non-goal | Why not |
|---|---|
| Checking Rust code | `rustc` does it, and is the authority on it |
| Translating `unsafe` code | It relies on how Rust lays out memory, and Go has no equivalent |
| Optimizing the output | Optimized code no longer shows where it came from, and every optimization is one more way to be wrong |
| Supporting edits to the output | An edit would not be checked by Rust, and the next translation would remove it |

## 4. Design

### 4.1 Architecture

```
Rust text
  ▼  parse      what is written
Syntax tree
  ▼  resolve    what it means
Program
  ▼  lower      how Go says it
Go syntax tree
  ▼  print
Go text
```

Each stage is a pure function that takes a value and returns one of another type. Each question about the translation is then answered in one place and can be tested alone.

The types between the stages carry what has been proved. `resolve` is the last stage that can refuse: whatever it returns can be translated. The stages after it have no errors to handle, and no way to ignore one.

### 4.2 Parser

The parser is made of parser combinators: small parsers, each a function, that combine into larger ones. A rule in the code reads like the rule in the grammar, so it can be compared with the grammar and changed alone.

The parser decides by the next token and never goes back. This keeps its time linear, and its errors point at the construct that is not supported, not at the place where the parser gave up.

### 4.3 Meaning

`resolve` binds every name to what it refers to, and gives every value a type. The type is needed because the same Rust text can need different Go code, depending on the types in it.

This is the center of aurugo. Whether general Rust can be translated depends mostly on how much of Rust's type system this stage understands.

### 4.4 Differences between the languages

Where Rust and Go behave differently, the Go code does what Rust does, even when that makes it longer. The important differences are:

- **Ownership.** In Rust, changing one value never changes another. In Go, slices and maps share their storage, so a copy in Rust has to be a real copy in Go
- **Cases.** Go has no type that is one of several cases. The output has to show the cases, and has to stop if it meets one that Rust proved impossible
- **Absence and failure.** Rust puts them into the type, and Go uses `nil` and a second result. The translation keeps the difference between "no value" and "an empty value"

A difference like this does not fail to compile. It gives a wrong result, so it is what the design watches for most.

### 4.5 Correctness

A translation is right when the Go program gives the same results as the program `rustc` compiles from the same source. The expected results come from `rustc` and never pass through aurugo, so a mistake in the translation cannot hide itself.

## 5. Alternatives Considered

### 5.1 Instead of translating

- **Write in Go and add linters.** A linter finds patterns that look wrong. It cannot prove that every case is handled, because Go's types do not say what the cases are
- **Ship Rust and avoid packages.** The program would have to bring its own TLS, and writing cryptography is a greater risk than depending on it
- **Write the core in Rust and the rest in Go.** The flow of a program, what it does first and what it does when a step fails, is where mistakes hide. If only the calculations are in Rust, that flow is not checked
- **Run Rust inside Go, as WebAssembly or through a C interface.** Everything that crosses the border has to be converted by code that neither compiler checks. The result is a black box, which nobody can read or debug as Go

### 5.2 Instead of this design

- **A single pass from Rust text to Go text.** It is shorter at first, but every construct then handles grammar, types and Go syntax at once, and each new one can break the others
- **An existing parser library.** It would save much work, but it is a dependency, in a place where a hidden change would be hard to see
- **A parser generator.** It adds a second language and a build step, and its errors describe the generated machine, not the code the user wrote
- **Translating the tests along with the code, as the proof of correctness.** The expected values would pass through the same translator, so one mistake could change both and stay hidden
- **Proving the translator correct.** A proof needs a complete formal definition of both languages, and neither has one. `rustc` is what defines Rust in practice

## 6. Risks and Open Questions

- **Following Rust.** With its own parser and its own understanding of types, aurugo has to follow the language as it grows
- **Type inference.** Traits, generics and inference across statements depend on each other in Rust. How much of this can be rebuilt is the greatest uncertainty of the project
- **Generics.** Go's generics keep the output close to the source, but cannot express everything Rust's can. One copy per type always works, but is harder to read
- **Integer overflow.** Rust stops or wraps around, depending on how it is built, and Go always wraps around. Which one counts as the same behavior has to be decided
- **Macros.** They have to be expanded before the translation, and expanded code is hard to recognize
- **`async` and destructors.** Go has nothing that works the same way. It is open whether they can be translated and stay readable
- **Crates.** General Rust uses crates. Translating their source keeps the output free of dependencies, but not free of other people's code
