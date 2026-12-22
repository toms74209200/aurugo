# aurugo — Design Doc

## Vision

Write a program in Rust, and ship it as Go.

Rust finds mistakes before a program runs. Go turns a program into one simple binary, with a standard library that covers most of what it needs. aurugo translates Rust code into Go code, so that a program has both.

## Goals

- **General Rust.** aurugo translates ordinary safe Rust, written without aurugo in mind
- **The same behavior.** The Go code does what the Rust code does
- **No silent mistakes.** Code that cannot be translated faithfully is an error, never a guess
- **Readable Go.** A person can read the output and recognize the Rust code in it
- **No dependencies.** aurugo depends on no crate, and its output only on the Go standard library

## Non-Goals

- Checking Rust code, which is the work of `rustc`
- Translating `unsafe` code
- Making the output faster than a direct translation
- Editing the output by hand: the Rust code is the source

## Design

- **A chain of pure functions.** Parsing, finding the meaning, choosing the Go code and printing it are separate stages. Each one passes a value of its own type to the next
- **A parser made of parsers.** Small parsers combine into larger ones, so the grammar in the code reads like the grammar of Rust
- **Types carry the proof.** Once the meaning of a program is found, everything in it can be translated, and the stages after that cannot fail
- **`rustc` is the judge.** The translation is right when the Go program gives the same results as the program `rustc` compiles
