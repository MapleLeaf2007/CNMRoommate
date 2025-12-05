
use std::sync::atomic::{AtomicI64, Ordering};
use std::thread;
use std::time::Duration;
use crate::model::audio_monitor::AudioMonitor;

mod model;
mod util;

// 全局变量:响度
static CURRENT_RMS: AtomicI64 = AtomicI64::new(0);

fn main() {
    println!("🎤 Starting audio monitor...");
    
    // 创建并启动音频监控器
    let audio_monitor = match AudioMonitor::new().start() {
        Ok(monitor) => {
            println!("✅ Audio monitor started successfully");
            monitor
        }
        Err(e) => {
            eprintln!("❌ Failed to start audio monitor: {}", e);
            return;
        }
    };
    
    // 获取共享的 is_running 标志
    let is_running = audio_monitor.is_running.clone();
    
    // 设置 Ctrl+C 处理
    let is_running_ctrlc = is_running.clone();
    ctrlc::set_handler(move || {
        println!("\n🛑 Shutting down...");
        is_running_ctrlc.store(false, Ordering::Relaxed);
    }).expect("Error setting Ctrl-C handler");
    
    // 读取音频数据并处理
    while is_running.load(Ordering::Relaxed) {
        // 从全局变量读取RMS值，并转换回f64
        let rms_raw = CURRENT_RMS.load(Ordering::Relaxed);
        let rms = (rms_raw as f64) / 1_000_000.0;
        
        println!("🎵 Mic RMS: {:.6}", rms);

        // 如果声音大
        if rms > 0.05 {
            println!("🔊 Loud sound detected!");
        }

        // 控制更新频率（避免刷屏）
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("👋 Audio monitor stopped");
}