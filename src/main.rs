use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// A thread-safe Token Bucket for flow control and rate limiting.
pub struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_rate: f64, // Tokens per second
    last_refill: Instant,
}

impl TokenBucket {
    /// Creates a new TokenBucket.
    ///
    /// * `capacity` - The maximum burst size allowed.
    /// * `refill_rate` - How many tokens are added per second.
    pub fn new(capacity: f64, refill_rate: f64) -> Self {
        Self {
            capacity,
            tokens: capacity, // The bucket starts full
            refill_rate,
            last_refill: Instant::now(),
        }
    }

    /// Internal method to calculate and add newly generated tokens based on elapsed time.
    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();

        let tokens_to_add = elapsed * self.refill_rate;

        // Add tokens, but cap it at the bucket's maximum capacity
        self.tokens = (self.tokens + tokens_to_add).min(self.capacity);
        self.last_refill = now;
    }

    /// Attempts to consume a specific number of tokens.
    /// Returns `true` if successful, `false` if the bucket doesn't have enough tokens.
    pub fn try_consume(&mut self, tokens_needed: f64) -> bool {
        self.refill();

        if self.tokens >= tokens_needed {
            self.tokens -= tokens_needed;
            true
        } else {
            false
        }
    }
}

fn main() {
    // Create a bucket with a capacity of 5 tokens, refilling at 2 tokens per second.
    // We wrap it in Arc<Mutex<>> to safely share it across threads if needed.
    let bucket = Arc::new(Mutex::new(TokenBucket::new(5.0, 2.0)));

    println!("Simulating an immediate burst of 6 requests...");
    for i in 1..=6 {
        let mut b = bucket.lock().unwrap();
        if b.try_consume(1.0) {
            println!("Request {}: Allowed", i);
        } else {
            println!("Request {}: Denied (Rate limited)", i);
        }
    }

    println!("\nWaiting for 1.5 seconds to let the bucket refill...");
    thread::sleep(Duration::from_millis(1500));

    println!("\nSimulating 4 more requests...");
    for i in 7..=10 {
        let mut b = bucket.lock().unwrap();
        if b.try_consume(1.0) {
            println!("Request {}: Allowed", i);
        } else {
            println!("Request {}: Denied (Rate limited)", i);
        }
        // Slight pause between requests to simulate real-world arrival times
        thread::sleep(Duration::from_millis(100));
    }
}
