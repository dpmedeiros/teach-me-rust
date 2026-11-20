---
status: superseded by LR-0008
---

# Implements a borrowed return with a pending behavior fix

The learner wrote `unquote(text: &str) -> &str` using borrowed-return string methods, successfully called it with a caller-owned String and literals, and preserved the original input without cloning. Compilation, execution, and independent checks confirm the borrowed view, including the Unicode case; the exercise remains incomplete because repeated trimming removes interior boundary quotes and the main program uses an unquoted empty literal instead of the requested two-quote input. Next review should verify removal of exactly one outer pair and ask the learner to explain who owns the returned bytes and how long the view may be used.
