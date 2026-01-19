
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    println!("Starting simulated work with timeout...");

    let work_duration = Duration::from_secs(5);
    let timeout_duration = Duration::from_secs(3);

    let work = async {
        println!("Work started...");
        sleep(work_duration).await;
        println!("Work completed!");
        "Work finished"
    };

    let result = tokio::select! {
        res = work => {
            format!("Success: {}", res)
        }
        _ = sleep(timeout_duration) => {
            String::from("Timeout reached, work cancelled")
        }
    };

    println!("Result: {}", result);
}
