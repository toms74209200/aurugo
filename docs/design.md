# aurugo — Design Doc

## 1. Vision

Write a program in Rust, and ship it as Go.

aurugo translates ordinary Rust code into Go code that behaves the same. The Rust code is where a program is written and checked. The Go code is what is built and shipped.

## 2. Why

### 2.1 Why write in Rust

More and more code is written by agents, faster than people can read it. What a machine can prove about the code then matters more than what a reviewer might notice.

Rust proves a lot at compile time. A `match` covers every case. A failure or a missing value is part of the type, so it cannot be forgotten. A value does not change unless the code says so. In Go, the same mistakes compile, and only a test or a user finds them.

### 2.2 Why ship as Go

Every dependency is code from someone else that runs with the program's rights, and each update brings in more of it. Choosing good packages does not solve this, because a good package can be taken over. Having fewer of them does.

Go's standard library contains HTTP, TLS, JSON and archives, so a program can do without packages. Rust keeps its standard library small on purpose, and leaves these to packages. A Rust program that talks to a server over TLS already depends on many of them, some of which build C code.

### 2.3 Why translate

The strength of Rust is in the source code, and the strength of Go is in what surrounds the program. They do not compete for the same place, so a translation can have both.

- **Why not write in Go and add linters?** A linter finds patterns that look wrong. It cannot prove that every case is handled, because Go's types do not say what the cases are
- **Why not ship Rust and avoid packages?** The program would have to bring its own TLS. Writing cryptography is a greater risk than depending on it
- **Why not write the core in Rust and the rest in Go?** The flow of a program, what it does first and what it does when a step fails, is where mistakes hide. If only the calculations are in Rust, that flow is not checked
- **Why not run Rust inside Go, as WebAssembly or through a C interface?** Everything that crosses the border has to be converted by hand-written code that neither compiler checks. The result is also a black box, which nobody can read or debug as Go

## 3. What It Should Be

### 3.1 It translates general Rust

aurugo translates safe Rust that was written without aurugo in mind.

A translator for a limited subset would be far smaller. But then the subset decides how people write, and the language that was chosen for its checks loses the features that make them work. Something made for one program's style also has to be extended for the next one.

`unsafe` code is the exception. It relies on how Rust lays out memory, and Go has no equivalent to translate it to.

### 3.2 It is right, or it refuses

Code that aurugo cannot translate faithfully is an error, never a guess and never a warning.

Rust's guarantees reach the shipped program only if the translation keeps them. A wrong translation is worse than none: it compiles, it looks checked, and nobody looks for the mistake there. A refusal costs a moment, and says what is missing.

### 3.3 Its output can be read

The Go code follows the structure of the Rust code, so that a person can find any part of one in the other.

People have to debug what they ship, and a translator that can be inspected needs less trust. For this reason aurugo does not optimize: optimized code is faster but no longer shows where it came from, and every optimization is one more way to be wrong.

The output is never edited. An edit would not be checked by Rust, and the next translation would remove it.

### 3.4 It depends on nothing

aurugo uses no package, and neither does its output. A tool that exists to avoid dependencies should not be one more way for them to come in, and a translator is a place where a hidden change would be hard to see.

The cost is that aurugo has its own parser and has to follow Rust as it grows. That is accepted, because the parser is also the part whose errors people read most.

## 4. How It Should Be Built

### 4.1 A chain of pure functions

Reading the code, finding its meaning, choosing the Go code and writing it out are separate stages. Each takes a value and returns a new one of another type.

Translating in a single pass is shorter at first. But then every construct has to handle grammar, types and Go syntax at once, and each new one can break the others. With separate stages, each question is answered in one place and tested alone.

The types between the stages carry what has been proved. Finding the meaning is the last stage that can refuse. What it returns can always be translated, so the stages after it have no errors to handle, and no way to ignore one.

### 4.2 A parser made of parsers

The parser combines small parsers into larger ones, each a function. A rule in the code then reads like the rule in the grammar.

- **Why not a parser generator?** It adds a second language and a build step, and its errors describe the generated machine, not the code the user wrote
- **Why not a parser written as one large state machine?** It can be faster, but the grammar disappears into the control flow, and a change to one rule touches the others

### 4.3 `rustc` as the judge

A translation is right when the Go program gives the same results as the program `rustc` compiles from the same source.

- **Why not only translate the tests along with the code?** The expected values would pass through the same translator, so one mistake could change both and stay hidden
- **Why not compare the output with Go code written by hand?** That checks how the code looks. Two different Go programs can both be right, and one that looks right can be wrong
- **Why not prove the translator correct?** A proof needs a formal definition of both languages, and neither has a complete one. `rustc` is what defines Rust in practice
