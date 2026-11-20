# Transferring resource cleanup

The learner independently applied ownership transfer to a lock guard: passing it by value hands control of unlock timing to the receiving function, so the caller cannot assume the lock remains held afterward. This extends their ownership reasoning from string memory to resource cleanup and motivates retaining ownership while lending references.
