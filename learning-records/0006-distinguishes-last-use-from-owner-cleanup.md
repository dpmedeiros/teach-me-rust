# Distinguishes last use from owner cleanup

In the follow-up to their text-report implementation, the learner correctly identified that the String owned by `main` is freed when `main` ends, after two later calls that do not use it, rather than at its last use. This corrects their earlier last-use cleanup prediction in LR-0003 for this example; revisit the distinction in a later session to check retention. Exercise 1 is complete, and returning a borrowed view is the next implementation task.
