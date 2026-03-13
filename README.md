# Boa Compiler: Variables and Binary Operators

## What is this?
This is a compiler for the **Boa** language. It takes simple code (written as S-expressions) and converts it into x86-64 assembly language so it can run on a computer.

## New Features in this Version
This update adds several important features to the compiler:
* **Variables**: You can now name values and store them in memory.
* **Let Bindings**: You can define one or more variables at once and use them inside a specific block of code.
* **Math Operators**: Support for addition (+), subtraction (-), and multiplication (*).
* **Stack Management**: The compiler now uses the "stack" (memory) to keep track of variable values.

## How to Run the Project

### 1. Build the compiler
Use Rust to build the project:
`cargo build`

### 2. Run the test suite
The easiest way to check if everything works is to run the automated tests:
`make test`

### 3. Run a specific file
To compile and run a single file (like `simple.snek`):
1. `cargo run -- test/simple.snek test/simple.s`
2. `make test/simple.run`
3. `./test/simple.run`

## Error Handling
The compiler is designed to catch common mistakes and will show an error if:
* You try to define the same variable name twice in the same `let` block.
* You try to use a variable that hasn't been defined yet.
* There is a syntax error in your code.
