use std::sync::{Arc};
use std::sync::atomic::{AtomicBool, Ordering};
use cpal::{SampleFormat, Stream, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crate::util::error_util::err_callback;
use crate::util::input_util::input_data_callback;

pub struct AudioMonitor{
    /// 是否在运行
    pub is_running: Arc<AtomicBool>,
    /// 音频流（保持存活）
    _stream: Option<Stream>,
}

impl AudioMonitor{
    pub fn new() -> Self{
        Self{
            is_running: Arc::new(AtomicBool::new(true)),
            _stream: None,
        }
    }

    pub fn start(mut self) -> anyhow::Result<Self>{
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or(anyhow::anyhow!("No default input device"))?;
        let config = device.default_input_config()?;

        let sample_format = config.sample_format();
        // to StreamConfig
        let config: StreamConfig = config.into();

        // Build Input Stream
        let stream = match sample_format {
            SampleFormat::F32 => {
                device.build_input_stream(&config, input_data_callback::<f32>, err_callback, None)
            }
            SampleFormat::I16 => {
                device.build_input_stream(&config, input_data_callback::<i16>, err_callback, None)
            }
            SampleFormat::U16 => {
                device.build_input_stream(&config, input_data_callback::<u16>, err_callback, None)
            }
            _ => return Err(anyhow::anyhow!("Unsupported sample format")),
        }?;

        // 启动音频流
        stream.play()?;
        
        self._stream = Some(stream);
        Ok(self)
    }

    #[allow(dead_code)] //或许以后用得上呢(
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::Relaxed);
    }
}