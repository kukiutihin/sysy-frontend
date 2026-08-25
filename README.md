# SySy Compiler Frontend

A compiler frontend for the **SySy** language written from scratch in Rust. 

This project is implemented without the use of third-party parsing libraries and heavily focuses on providing informative, human-readable error diagnostics similar to the Rust compiler.

## Features

- **Lexical Analysis:** 
  Tokenization of SySy source code.

- **Syntax Analysis:** 
  Construction of the Abstract Syntax Tree (AST).

- **Semantic Analysis:** 
  Scope resolution, type checking, and constant validation.

- **Detailed Diagnostics:** 
  Precise indication of the file, line, and column, along with visual code highlighting.

## Installation and Usage

This project uses `nix` to provide a reproducible development environment.

1. **Enter the Nix shell environment:**
   ```bash
   nix develop
   ```

2. **Build and run the project using `cargo`:**
   ```bash
   cargo run -- <path_to_file.sy>
   ```

## Error Diagnostic Examples

The compiler accurately points out the root cause of an error and its surrounding context.

### Lexer / Parser Error

Expected an identifier, but encountered a keyword:

```text
error: Expected identifier, but got: int
 --> crates/driver/src/main.rs (line 2, 16:19) 

        2 |     int a = 5, int x = 5;
                               ^^^
```

### Expression Error

Missing condition inside a `while` loop:

```text
error: Expected expression, but got: )
 --> crates/driver/src/main.rs (line 2, 12:13) 

        2 |     while () {}
                       ^
```

### Semantic Error

Attempting to mutate a variable declared as `const`, pointing back to its original definition:

```text
error: Cannot modify a constant variable: a.
 --> crates/driver/src/main.rs (line 4, 5:13) 

        4 |     a = a + 1;
                ^^^^^^^
defined here:

        3 |     const int a = 5; 
```
