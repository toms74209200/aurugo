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

```sh
aurugo <file.rs> <outdir>
```

aurugo translates one Rust module into one Go file. `src/shape.rs` with the output directory `out/shapes` becomes `out/shapes/shape.go`, in the package `shapes`.

The error message names the line, what was found there, and what aurugo expected or could not translate:

```
shape.rs: line 3: unsupported: `struct`, expected a function
```

On an error, nothing is written, because a missing function could go unnoticed.

| Exit code | Meaning |
|---|---|
| 0 | The Go file is written |
| 1 | The file cannot be read, translated or written |
| 2 | The arguments are wrong |

## 5. Architecture

The translation is a chain of pure functions. Each stage takes the value of the stage before it and returns a value of its own type.

```
Rust text
  ▼  parse
Syntax tree     what is written, with line numbers
  ▼  resolve
Program         names bound to what they mean, every value with its type
  ▼  lower
Go syntax tree  Go names, Go statements
  ▼  print
Go text
```

- **Parse** knows the grammar and nothing about meaning
- **Resolve** is the only stage that decides whether the meaning of a construct is supported. A `Program` therefore holds nothing that cannot be translated, and the later stages cannot fail
- **Lower** decides how Go expresses the program: names that do not clash with Go keywords, and variables that Go would reject as unused
- **Print** is the only place that produces Go text. The output has the format of `gofmt`

Reading arguments and files, and writing the result, happens only in `main`.

aurugo has no dependencies.

### 5.1 Parser

The parser is built from parser combinators. A parser is a function from an input position to a value and the next position, or to a failure. Combinators such as "both", "either" and "many" make larger parsers from smaller ones, so the code of a grammar rule reads like the rule.

- **An alternative is chosen by its first token.** Once a parser has read something, its failure is final, and no other alternative is tried. The parser never reads the same text twice, so its time grows linearly with the input
- **A failure keeps its position**, so the error names the construct that is not supported
- **There is no separate lexer.** A parser reads the text it expects at that point. `>>` can then be an operator in one place and two closing brackets in another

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

`rustc` guarantees the Rust code, and nothing guarantees the Go code by itself. aurugo is the only step between them, so its correctness is what the design has to protect. A Go build error is visible; a wrong result is not.

- **Unsupported code cannot pass.** Each stage handles every case of its input type, and `rustc` checks that it does. What a stage does not know is an error, not a default
- **The Go output is compared with `rustc`.** Each supported construct has a fixture: a Rust module, and two small programs, one in Rust and one in Go, that call it with the same inputs. The Rust program is compiled by `rustc` and calls the original. The Go program calls the translation. Both must print the same. The expected results never pass through aurugo, so a mistranslation cannot hide itself

## 8. Risks and Open Questions

- **Type information.** `resolve` finds a type from the expression itself and from what surrounds it. General Rust needs more: inference across statements, method resolution through traits, and associated types. This is the largest piece of work ahead
- **The grammar.** aurugo has its own parser, so it has to follow the Rust grammar as the language changes
- **Generics.** Go type parameters keep the output close to the source but cannot express every trait bound. Generating one function per concrete type always works but makes the output larger
- **Macros.** `macro_rules!` and derive macros have to be expanded before translation. Expanded code is harder to read
- **Integer overflow.** Rust panics or wraps depending on the build profile, while Go always wraps
- **`Drop`.** Go has no destructors. `defer` covers a value that lives in one function, not one that is moved away
- **`async`.** Whether it maps to goroutines or to plain blocking calls is not decided

## 9. Coverage

aurugo is at its beginning. It translates:

- Functions with parameters and a result
- `bool` and the integer types from 8 to 64 bits, `usize` and `isize`
- `let` with a value, including shadowing
- `if` and `else` as the value of a function
- Calls between functions of the same module
- Comparison, `&&`, `||`, `!`, and integer literals
- An integer literal whose type is written, or follows from a parameter, a result or the other operand

Everything else is reported as unsupported.
