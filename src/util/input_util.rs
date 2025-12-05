use std::sync::atomic::Ordering;
use cpal::Sample;
use crate::CURRENT_RMS;

// 音频输入回调：处理原始音频数据
pub fn input_data_callback<T: Sample>(
    data: &[T],
    _: &cpal::InputCallbackInfo,
) where
    f32: cpal::FromSample<T>,
{
    // 转为 f32 以便统一计算
    let samples_f32: Vec<f32> = data.iter()
        .map(|s| s.to_sample())
        .collect();

    // 计算 RMS（Root Mean Square）—— 常用响度指标
    let sum_squares: f32 = samples_f32.iter()
        .map(|&x| x * x)
        .sum();

    let rms = if !samples_f32.is_empty() {
        (sum_squares / samples_f32.len() as f32).sqrt()
    } else {
        0.0
    };

    // 将 f32 转换为 i64 存储（乘以 1,000,000 保留精度）
    let rms_scaled = (rms * 1_000_000.0) as i64;
    CURRENT_RMS.store(rms_scaled, Ordering::Relaxed);
}