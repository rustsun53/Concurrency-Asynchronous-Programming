# Rust Concurrency & Async Programming

Contoh sederhana penggunaan **thread** dan **async/await** di Rust.  
Untuk memahami dasar concurrency, parallelism, dan non-blocking execution.

##  Materi yang Dicakup

###  Concurrency dengan `std::thread`
- Membuat thread dengan `thread::spawn`
- Sinkronisasi dengan `join()`
- Delay menggunakan `thread::sleep`

### Asynchronous dengan `async/await` dan `tokio`
- Fungsi `async fn` dan future
- Menjalankan banyak task async secara paralel
- Non-blocking delay dengan `tokio::time::sleep`

##  Setup Project

### 1. Buat project baru

``bash
cargo new concurrency-Asynchronousprogramming
cd concurrency-Asynchronousprogramming
cargo run.

### 2. Tambahkan dependency di Cargo.toml

[dependencies]
tokio = { version = "1", features = ["full"] }

###3. Contoh output

Contoh Output
Updating crates.io index
Downloading tokio v1.38.0
Compiling tokio v1.38.0
Compiling your_project v0.1.0
Finished dev [unoptimized + debuginfo] target(s) in 12.34s
Running `target/debug/concurrency_async_example`
Task A iterasi 1
Task B iterasi 1

#### Catatan

Rust tidak memiliki garbage collector, tapi tetap aman saat concurrency.
thread::spawn menjalankan OS-level threads.
tokio menjalankan async tasks di thread pool (lebih ringan, efisien).
Semua data yang digunakan antar-thread harus Send + Sync.

#### Referensi
Rust Book - Concurrency
Tokio
Rust Async Programming

#### Lisensi
MIT