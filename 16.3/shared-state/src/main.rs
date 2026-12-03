use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc stands for Atomic reference counted.
    // Arc is thread safe compared to Rc. Rust will not compile if we use Rc, as Rc is not Send.
    // The reason we have to use reference counter type is because we pass counter to multiple
    // threads, and a plain mutex would be moved into the first thread's closure and could not be
    // used in the next loop iteration.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();

            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
