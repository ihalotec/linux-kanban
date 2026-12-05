# Linux Kanban

A local-first Linux desktop Kanban project written in Rust.

This first M0 slice contains a Rust board core and a SQLite migration tested independently. It is not a desktop app yet: the Rust storage adapter, GPUI interface and Wayland/X11 smoke tests are the next steps. The design documentation is reviewed separately in PR #1.

Run `cargo test --locked` for the board rules and `python3 -m unittest discover -s tests` for storage invariants. GitHub CI runs these checks plus formatting, linting and a build, with no secrets.
