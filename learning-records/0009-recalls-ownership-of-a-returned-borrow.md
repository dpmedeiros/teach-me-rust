# Recalls ownership of a returned borrow

On 2026-11-26, one week after the borrowing exercises, the learner correctly recalled that an `&str` returned by `unquote` owns none of the text and that the owning `String` must stay alive while the view is used. This supplies evidence of retention for the ownership relationship established in LR-0008. Use it to introduce `format!` returning an independent owned `String`; understanding of that new behavior still needs an exercise or explanation.
