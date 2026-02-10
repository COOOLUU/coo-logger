use coo_logger::init_logger;
use tracing::{info, warn, error};

#[tokio::main]
async fn main() {
    let _guard = init_logger("logs", "coo-diary");
    
    info!("Starting COO Diary test...");
    
    let handle = tokio::spawn(async {
        info!("Concurrent log from task!");
    });

    warn!("This is a warning log.");
    error!("This is an error log.");

    handle.await.unwrap();
    info!("Logger test finished.");
}
