pub fn err_callback(err: cpal::StreamError) {
    eprintln!("Audio stream error: {}", err);
}