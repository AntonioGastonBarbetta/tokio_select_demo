# 🚀 Tokio Select Demo — Async Coordination and Cancellation in Rust

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Tokio](https://img.shields.io/badge/Tokio-Async%20Runtime-blue?logo=rust)

---

## 📌 Overview

This project demonstrates how to coordinate asynchronous tasks in Rust using the `tokio::select!` macro.
It runs a simulated asynchronous workload in parallel with a timeout, allowing the program to react
immediately to whichever operation completes first.

The example focuses on task coordination, cancellation, and control flow in asynchronous Rust.

---

## 🎯 Motivation

I publish small, focused Rust projects to demonstrate practical async patterns and runtime behavior
using Tokio.
This example highlights how to structure concurrent logic where multiple asynchronous outcomes
compete and only one should proceed.

---

## 🧠 Concepts Demonstrated

- tokio::select! for concurrent async branching
- Competitive async execution
- Cancellation via scope exit
- Non-blocking delays using tokio::time::sleep
- Precise async control flow

---

## 🛠 Code Snapshot (Main Logic)

use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    println!("Starting simulated work with timeout...");

    let work_duration = Duration::from_secs(5);
    let timeout_duration = Duration::from_secs(3);

    let work = async {
        println!("Work started...");
        sleep(work_duration).await;
        "Work completed successfully"
    };

    let result = tokio::select! {
        res = work => format!("Success: {}", res),
        _ = sleep(timeout_duration) => "Timeout reached, work cancelled".to_string(),
    };

    println!("Result: {}", result);
}

---

## ▶️ Running the Project

cargo run

---

## ✅ Expected Output

Starting simulated work with timeout...
Work started...
Result: Timeout reached, work cancelled

---

## 🙋‍♂️ About Me

I'm a full stack developer from Argentina, with solid experience in Rust, asynchronous programming,
and backend-oriented systems.
I publish small, focused Rust projects like this one to demonstrate concrete async patterns,
runtime behavior, and clean Rust design.

---

## 🤝 Let’s Connect

GitHub: https://github.com/AntonioGastonBarbetta/
LinkedIn: https://www.linkedin.com/in/agbarbetta/
Email: a.g.barbetta@gmail.com

---

## 📎 Code Summary

This program runs two asynchronous operations concurrently: a simulated workload and a timeout.
Using tokio::select!, the runtime waits for the first operation to complete and immediately executes
the corresponding branch.
If the timeout completes first, the unfinished work future is dropped, effectively cancelling it.
The example demonstrates competitive async execution, cancellation through scope exit,
and precise control over async flow using Tokio.
