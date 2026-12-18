# screens-rust: failure

- commit: c6b56030f759fa8c7cedb9496ea3a28c9709e1a3
- ref: rust
- run: https://github.com/plentysoftware/plenty-find/actions/runs/50243826946
- time: 2026-12-18T06:55:37Z

## Errors
```
error: could not compile `find-logic` (lib) due to 1 previous error
```
## End of the log
```
error[E0716]: temporary value dropped while borrowed
   --> crates/logic/src/sync.rs:110:39
    |
110 |     let engine = Engine::new(client, &Source(&k.store));
    |                                       ^^^^^^^^^^^^^^^^ - temporary value is freed at the end of this statement
    |                                       |
    |                                       creates a temporary value which is freed while still in use
111 |     engine
    |     ------ borrow later used here
    |
help: consider using a `let` binding to create a longer lived value
    |
110 ~     let binding = Source(&k.store);
111 ~     let engine = Engine::new(client, &binding);
    |

For more information about this error, try `rustc --explain E0716`.
error: could not compile `find-logic` (lib) due to 1 previous error
```
