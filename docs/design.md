# aurugo: A Rust-to-Go Transpiler — Design Doc

- Status: Draft
- Name: `aurugo`

## 1. Overview

aurugo translates Rust source code into Go source code. The goal is to translate ordinary Rust: code that `rustc` accepts, written without this tool in mind.

The output is a Go package that a person can read, that depends only on the Go standard library, and that behaves as the Rust code does. Where aurugo cannot keep the behavior, it reports an error and produces nothing.

## 2. Motivation

Rust and Go are strong in different places.

- **Rust checks more before the program runs.** Exhaustive `match`, `Result` and `Option`, and immutability by default turn many mistakes into compile errors.
- **Go is simpler to ship.** Its standard library covers HTTP, TLS, JSON and archives, so a program needs few third-party packages, and it builds into one static binary.

With aurugo, a program is written and checked in Rust, and built and shipped in Go. `rustc` checks the source; aurugo has to carry what was checked into Go without losing it.

## 3. Goals and Non-Goals

### 3.1 Goals

1. **General Rust as input.** Coverage grows until ordinary safe Rust translates. No construct is supported only in the shape one particular project uses
2. **The same behavior.** For the same input, the Go code returns the same value, reports the same error, or panics where the Rust code panics
3. **No silent mistranslation.** Anything aurugo does not support is an error that names the construct, the module and the line
4. **Readable output.** The structure of the Go code follows the Rust code, item by item
5. **No runtime dependency.** The output uses the Go standard library and small helper functions generated with it

### 3.2 Non-Goals

- **Checking Rust code.** The input is assumed to pass `cargo check`; aurugo reports only what it cannot translate
- **`unsafe` code, inline assembly and FFI.** They depend on a memory layout that Go does not share
- **Matching Rust's performance.** The output is not optimized
- **Translating Go to Rust.** The Rust code is the source, and the Go code is never edited by hand

## 4. Usage

aurugo takes the Rust files of one crate and writes one Go package. Each Rust module `x.rs` becomes these files:

| File | Content |
|---|---|
| `x.go` | The translated module |
| `x_test.go` | The translated `#[cfg(test)]` module, if there is one |
| `runtime.go` | The helper functions the package uses, defined once |
| `valuesemantics_test.go` | Generated tests that shared arguments are not modified (§7.3) |

Generated tests carry the build tag `small`, so they run with `go test -tags=small`.

aurugo can also write a differential test harness for the same input (§7.2).

An error stops the whole translation. A partial package is never written, because a missing function could go unnoticed.

## 5. Architecture

```
Rust source files
  ▼
[Parse]    syn: one syntax tree per module
  ▼
[Collect]  types, function signatures and constants of all modules
  ▼
[Translate] items → statements → expressions, with the Go type of each expression
  ▼
[Assemble] imports, helper functions, one file per module
  ▼
Go package
```

- **Collect runs over the whole crate first**, so that a module can use what another module defines
- **Translation follows the syntax.** Each Rust construct has one mapping rule, and the rule does not depend on what surrounds it. There is no optimization pass
- **Every expression is translated together with its Go type.** The type decides the mapping: `len()` on a string and on a map are different Go code
- **An unknown case is an error.** No rule falls back to a guess

`syn`, `quote` and `proc-macro2` are the only dependencies of aurugo itself.

## 6. Mapping Rules

This section describes the intended mapping. §9 says how far it is implemented.

### 6.1 Types

| Rust | Go |
|---|---|
| `bool`, `char`, `f32`, `f64` | `bool`, `rune`, `float32`, `float64` |
| `u8` … `u64`, `i8` … `i64`, `usize`, `isize` | The Go integer of the same width and signedness |
| `String`, `&str` | `string` |
| `Vec<T>`, `&[T]` | `[]T` |
| `HashMap<K, V>` | `map[K]V` |
| `Option<T>` | `*T`; for an enum with data, the interface itself, with `nil` for `None` |
| `(A, B)` | A generated struct with the fields `F0`, `F1` |
| `struct` | `struct` with exported fields |
| `&T` | The mapping of `T`; the callee does not modify it |
| `&mut T` | `*T` |

Lifetimes and ownership have no counterpart in Go. `rustc` has already checked them, so they are erased.

### 6.2 Enums and `match`

An enum without data becomes a named integer with constants. An enum with data becomes a sealed interface and one struct per variant:

```rust
enum Command {
    Shell { name: String },
    Help,
}
```

```go
type Command interface {
	isCommand()
}

type CommandShell struct {
	Name string
}

func (CommandShell) isCommand() {}

type CommandHelp struct{}

func (CommandHelp) isCommand() {}
```

A `match` becomes a chain of conditions in the order of its arms. `rustc` has checked that the arms cover every case, so the chain ends in `panic("unreachable")`. Reaching it means that aurugo has a bug.

### 6.3 Errors

A function that returns `Result<T, E>` returns `(T, error)` in Go, and `Result<(), E>` becomes `error`. The `?` operator becomes an early return on `err != nil`. An error type that implements `Display` keeps its message through `Error()`.

### 6.4 Value semantics

A Rust value has one owner, so changing one value never changes another. Go slices and maps share their storage when they are assigned, and a struct that holds them shares it too. This is where a translation can compile and still be wrong.

- `clone()` copies everything the value owns, at every depth
- Passing `&T` needs no copy, because the callee cannot modify it
- A move needs no copy, because the source is not used again

### 6.5 Closures and iterators

A closure becomes a Go function value. When it is the argument of a combinator, such as `map` or `filter`, the combinator becomes a loop or a condition and the closure body is written inside it.

### 6.6 Traits and generics

A trait becomes a Go interface, and `dyn Trait` is a value of that interface. The methods of an `impl` become methods of the Go type.

### 6.7 Standard library and crates

A function of the Rust standard library maps to the Go standard library when the two behave the same, and to a generated helper function when they differ. For example, `str::find` returns an `Option`, while `strings.Index` returns `-1`.

A call into another crate is an error unless the source of that crate is part of the input.

### 6.8 Names

`snake_case` names become `PascalCase` for items and fields. A name that is a Go keyword gets a different name.

## 7. Correctness

`rustc` guarantees the Rust code, and nothing guarantees the Go code by itself. aurugo is the only step between them, so its correctness is what the design has to protect. A Go build error is visible; a wrong result is not. The checks below look for wrong results.

### 7.1 Translated tests

The tests of the Rust code are translated with it and run in Go. They show that the Go code meets the same expectations. Their expected values pass through aurugo too, so a mistake that changes both the code and the expectation stays hidden.

### 7.2 Differential tests

Differential tests close that gap. aurugo writes a Rust program that calls each public function on generated inputs and records the results. It prints them as a Go test, which calls the translated function on the same inputs and compares.

- The expected values come from code compiled by `rustc`, not from the translation
- Inputs are built from the string literals in the source, so that they reach the branches that compare against those literals
- A function whose parameters or result cannot be generated or compared is listed as skipped, with the reason

### 7.3 Value semantics tests

For each function that takes a slice, a map or an optional value by shared reference, a generated Go test calls it and checks that the argument is unchanged.

## 8. Risks and Open Questions

- **Type information.** aurugo infers types from the syntax tree. General Rust needs more: method resolution through traits, inference across statements, and associated types. Either aurugo grows its own type inference, or it takes the types from the compiler
- **Generics.** Go type parameters keep the output close to the source but cannot express every trait bound. Generating one function per concrete type always works but makes the output larger
- **Macros.** `macro_rules!` and derive macros have to be expanded before translation. Expanded code is harder to read
- **Integer overflow.** Rust panics or wraps depending on the build profile, while Go always wraps
- **`Drop`.** Go has no destructors. `defer` covers a value that lives in one function, not one that is moved away
- **`async`.** Whether it maps to goroutines or to plain blocking calls is not decided

## 9. Coverage

| Area | State |
|---|---|
| Structs, enums, tuples, constants, functions | Supported |
| Methods with `self` | Enums only |
| `Option`, `Result`, `?`, `let … else` | Supported for common forms |
| `match`, `if let`, loops | Supported for common patterns |
| Strings, `Vec`, `HashMap`, iterator combinators | Partly supported |
| Closures | Local closures with typed parameters, and combinator arguments |
| Integers | `u8` and `u64` keep their type; the others become `int` |
| `f32` | Becomes `float64` |
| `clone()` | One level deep: slices and maps inside the value are still shared |
| `&mut HashMap` | Passed as the map itself, so assigning a new map through it is lost |
| `impl` of traits | `Display` and `Error` only |
| Trait definitions, `dyn`, generic functions | Rejected |
| Macros, except common standard ones | Rejected |
| `async`, `unsafe` | Rejected |

The rows for integers, `f32`, `clone()` and `&mut HashMap` are mistranslations that go unreported, against goal 3 (§3.1). They come before new coverage.
