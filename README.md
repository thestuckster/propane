# Propane Programming Language 🔥

*A programming language with C-like syntax backed by Rust, featuring King of the Hill quotes as keywords!*

## What is Propane?

Propane is a fun, educational programming language that combines the power of Rust with the humor of King of the Hill. Every keyword in the language is a famous quote from the beloved animated series, making programming both entertaining and memorable.

## King of the Hill Keywords

| Keyword | Meaning | Quote Origin |
|---------|---------|--------------|
| `yep` | `true` | Hank's famous response |
| `nope` | `false` | Hank's negative response |
| `dangit` | `if` | Hank's frustration expression |
| `well` | `else` | Hank's thoughtful response |
| `boy` | `while` | Hank addressing Bobby |
| `itellyouwhat` | `for` | Hank's way of introducing explanations |
| `thatboy` | `function` | Hank referring to someone |
| `propane` | `return` | Hank's favorite fuel |
| `accessories` | `import` | Strickland Propane accessories |
| `strickland` | `class` | Strickland Propane company |
| `new` | `new` | Creating new instances |
| `this` | `this` | Current object reference |

## Installation

1. Make sure you have Rust installed on your system
2. Clone this repository
3. Build the project:

```bash
cargo build --release
```

4. The `propane` executable will be created in `target/release/`

## Usage

### Command Line Interface

```bash
# Execute a Propane file
propane examples/hello.propane

# Execute code directly
propane -e 'yep;'

# Show tokens (for debugging)
propane --tokens examples/hello.propane

# Show AST (for debugging)
propane --ast examples/hello.propane
```

### Basic Syntax Examples

#### Variables and Assignment
```propane
var message = "I tell you what, propane is the way to go!";
var count = 42;
var is_propane_good = yep;
```

#### Conditional Statements
```propane
dangit (temperature > 80) {
    "Boy, it's hotter than a propane grill in July!";
} well {
    "Well, at least it's not too hot for grilling.";
}
```

#### Loops
```propane
var count = 1;
boy (count <= 5) {
    "Count: " + count;
    count = count + 1;
}
```

#### Functions
```propane
thatboy greet(name) {
    "Howdy, " + name + "! I tell you what, propane is the way to go!";
}

thatboy calculate_propane_needed(grill_size) {
    var propane_needed = grill_size * 2.5;
    propane propane_needed;
}
```

#### Classes
```propane
strickland PropaneGrill {
    thatboy initialize(brand, size) {
        "Initializing " + brand + " grill with size " + size;
    }
    
    thatboy start_grill() {
        "Starting the propane grill!";
    }
}
```

## Language Features

### Data Types
- **Numbers**: `42`, `3.14`
- **Strings**: `"I tell you what"`
- **Booleans**: `yep`, `nope`
- **Nil**: `nil`

### Operators
- **Arithmetic**: `+`, `-`, `*`, `/`
- **Comparison**: `==`, `!=`, `<`, `<=`, `>`, `>=`
- **Logical**: `!` (not)
- **Assignment**: `=`

### Control Flow
- **Conditionals**: `dangit` / `well`
- **Loops**: `boy` (while)
- **Functions**: `thatboy` / `propane`
- **Classes**: `strickland`

## Examples

Check out the `examples/` directory for complete programs:

- `hello.propane` - Basic Hello World
- `conditional.propane` - Conditional statements
- `loop.propane` - Loop examples
- `function.propane` - Function definitions
- `class.propane` - Class definitions

## Running Examples

```bash
# Run the hello world example
propane examples/hello.propane

# Run with token debugging
propane --tokens examples/conditional.propane

# Run with AST debugging
propane --ast examples/function.propane
```

## Language Design

Propane is built with a traditional compiler architecture:

1. **Lexer** (`src/lexer.rs`) - Converts source code into tokens
2. **Parser** (`src/parser.rs`) - Builds an Abstract Syntax Tree (AST)
3. **Interpreter** (`src/interpreter.rs`) - Executes the AST

The language supports:
- Variable declarations and assignment
- Arithmetic and logical expressions
- Control flow statements
- Function definitions and calls
- Class definitions
- String concatenation
- Error handling with King of the Hill themed messages

## Error Messages

Propane provides helpful error messages when things go wrong:

```
Lexer error: Unexpected character '@' at line 5
Parser error: Expect ')' after if condition.
Runtime error: Division by zero
```

## Contributing

Feel free to contribute to Propane! Some ideas for improvements:

- Add more King of the Hill keywords
- Implement more language features
- Add a standard library
- Create more examples
- Improve error messages
- Add syntax highlighting for editors

## License

This project is open source and available under the MIT License.

---

*"I tell you what, this propane programming language is dang good!" - Hank Hill* 