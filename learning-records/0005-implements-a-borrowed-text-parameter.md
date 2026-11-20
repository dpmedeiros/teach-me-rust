# Implements a borrowed text parameter

The learner implemented exercise 1 from scratch with `report(text: &str)`, borrowed an owned String with `notes.as_str()`, passed literals directly, and used the original String afterward without cloning. The program compiles and reports the expected byte lengths for `notes.md`, `README`, empty text, and `café`, demonstrating practical use of a shared text parameter. Returning a borrowed view is the next implementation exercise. The subsequent cleanup-timing check is recorded in LR-0006.
