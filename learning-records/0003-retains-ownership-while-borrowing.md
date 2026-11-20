---
status: superseded by LR-0006
---

# Retains ownership while borrowing

The learner correctly identified that `main` retains ownership of its `String` during `show(&name)`. They attributed cleanup to the string’s last use; the distinction between last use and cleanup at scope exit still needs a follow-up check.

After discussing string types and returned references, the learner independently restated that `show(&name)` leaves ownership of the String with the caller and lets `show` borrow it. This reinforces the distinction between borrowing and ownership transfer; it does not yet resolve the separate cleanup-timing follow-up.
