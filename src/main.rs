use tokio::time::{sleep, Duration};

async fn tugas_async(nama: &str, delay: u64) {
    for i in 1..=3 {
        println!("{} iterasi {}", nama, i);
        sleep(Duration::from_millis(delay)).await;
    }
}

#[tokio::main]
async fn main() {
    let t1 = tugas_async("Task A", 500);
    let t2 = tugas_async("Task B", 300);

    // Jalankan secara bersamaan
    tokio::join!(t1, t2);
}
