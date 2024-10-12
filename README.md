# rusticdevs

# Rust Projects Collection

This repository contains a diverse collection of Rust projects, ranging from simple CLI applications to web apps and games. Each project demonstrates different aspects of Rust programming and its ecosystem.

## Project Categories

### Command Line Tools

- **CLI**: Command line interface application
- **Cli_App**: Advanced command line application
- **task_manager_cli**: Task management system with CLI interface
- **todo**: Todo list manager
- **password_generator**: Utility to generate secure passwords
- **network_scanner**: Network scanning utility
- **rfzf**: File finder utility
- **typing_test**: Terminal-based typing speed test

### Web Applications

- **WebApp**: Basic web application
- **rust_web_clock**: Web-based clock application
- **chat_app**: Real-time chat application
- **simple-p2p-chat**: Peer-to-peer chat implementation

### Games

- **snake_game**: Classic Snake game implementation
- **hangman**: Word guessing game with word list
- **apple_catcher**: Apple catching game with resources
- **guessing_game**: Number guessing game
- **rps_game**: Rock, Paper, Scissors game
- **RPG**: Role-playing game implementation

### Learning and Practice

- **hello_cargo**: Initial Cargo project
- **Datatypes_Functions**: Examples of Rust data types and functions
- **Structure**: Demonstrations of Rust structures
- **Smart_Pointers**: Implementation of smart pointer concepts
- **error_handling**: Error handling patterns and examples
- **Macros**: Examples of Rust macros
- **Tests**: Collection of test examples
- **Aysnc_Func**: Asynchronous programming examples
- **Revision**: Revision materials and examples
- **Revise**: Additional revision content
- **Dict**: Dictionary implementations
- **ConsoleApp**: Console application examples

### Utility Applications

- **expense_tracker**: Track and manage expenses
- **Currency_Converter**: Currency conversion utility
- **calculator**: Basic calculator implementation
- **imgconv**: Image conversion utility
- **Library**: Library management system
- **hoof**: File processing utility

### Component Examples

- **CM**: Component management examples
- **FC**: Function component examples
- **IC**: Interface component examples

## Project Structure

Each project typically follows this structure:

```
project_name/
├── Cargo.toml
├── Cargo.lock
├── src/
│   └── main.rs
└── target/
```

Some projects include additional resources:

- Static assets (in `static/` directory)
- Configuration files
- Resource files (like `words.txt`, `tasks.json`, etc.)

## Getting Started

To run any project:

1. Navigate to the project directory:

```bash
cd project_name
```

2. Build the project:

```bash
cargo build
```

3. Run the project:

```bash
cargo run
```

## Development

Each project can be developed independently. To start development:

1. Ensure you have Rust and Cargo installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. Clone this repository:

```bash
git clone <repository-url>
```

3. Navigate to any project and start development:

```bash
cd project_name
cargo check
```

## Contributing

Feel free to contribute to any of these projects by:

1. Forking the repository
2. Creating a new branch for your feature
3. Submitting a pull request

## License

These projects are open source and available under the MIT License.
