use std::time::Duration;

use tokio::time::sleep;

#[tokio::main]
async fn main() {
    loop {
        println!("Hello, world! {:?}", std::time::SystemTime::now());
        sleep(Duration::from_secs(5)).await
    }
}