use std::sync::Mutex;

fn take_one(stock: &mut u32) -> bool {
    if *stock == 0 {
        return false;
    }

    *stock -= 1;
    true
}

fn main() {
    let stock = Mutex::new(1_u32);

    {
        let mut guard = stock.lock().expect("stock lock poisoned");
        let taken = take_one(&mut *guard);
        println!("taken: {taken}, remaining: {}", *guard);
        // The caller still owns the guard after the helper returns.
    } // Dropping the guard releases the lock here.

    println!("lock released");
}
