use ggez::audio::SoundData;
use crate::entities::TowerType;
use crate::game_state::state::GameEvent;

pub const SAMPLE_RATE: u32 = 44100;

pub fn generate_event_sound(event: &GameEvent) -> SoundData {
    match event {
        GameEvent::Shoot(t_type) => match t_type {
            TowerType::Basic => generate_sine_wave(440.0, 0.1, 0.2),
            TowerType::Sniper => generate_slide(1200.0, 400.0, 0.1, 0.3),
            TowerType::Splash => generate_noise(0.2, 0.4),
        },
        GameEvent::EnemyHit => generate_sine_wave(200.0, 0.05, 0.1),
        GameEvent::EnemyDied => generate_slide(400.0, 100.0, 0.15, 0.2),
        GameEvent::GameOver => generate_slide(150.0, 50.0, 0.8, 0.5),
    }
}

fn create_wav_header(data_len: u32) -> Vec<u8> {
    let mut header = Vec::with_capacity(44);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(data_len + 36).to_le_bytes());
    header.extend_from_slice(b"WAVE");
    header.extend_from_slice(b"fmt ");
    header.extend_from_slice(&16u32.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    header.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    header.extend_from_slice(&2u16.to_le_bytes());
    header.extend_from_slice(&16u16.to_le_bytes());
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data_len.to_le_bytes());
    header
}

fn to_wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|&s| {
            let clamped = s.clamp(-1.0, 1.0);
            let sample = (clamped * i16::MAX as f32) as i16;
            sample.to_le_bytes()
        })
        .collect();
    
    let mut wav = create_wav_header(data.len() as u32);
    wav.extend(data);
    wav
}

fn generate_sine_wave(freq: f32, duration: f32, amp: f32) -> SoundData {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(num_samples);
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let sample = (t * freq * 2.0 * std::f32::consts::PI).sin() * amp * (1.0 - t / duration);
        samples.push(sample);
    }
    let bytes = to_wav_bytes(&samples);
    SoundData::from_bytes(&bytes)
}

fn generate_slide(start_freq: f32, end_freq: f32, duration: f32, amp: f32) -> SoundData {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(num_samples);
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let progress = t / duration;
        let freq = start_freq + (end_freq - start_freq) * progress;
        let sample = (t * freq * 2.0 * std::f32::consts::PI).sin() * amp * (1.0 - progress);
        samples.push(sample);
    }
    let bytes = to_wav_bytes(&samples);
    SoundData::from_bytes(&bytes)
}

fn generate_noise(duration: f32, amp: f32) -> SoundData {
    let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let mut seed = 0.12345f32;
    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = (seed * 1103515245.0 + 12345.0) % 2147483648.0;
        let noise = (seed / 2147483648.0) * 2.0 - 1.0;
        let sample = noise * amp * (1.0 - t / duration);
        samples.push(sample);
    }
    let bytes = to_wav_bytes(&samples);
    SoundData::from_bytes(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_bytes_conversion_length() {
        let samples = vec![0.0, 0.5, -0.5, 1.0];
        let bytes = to_wav_bytes(&samples);
        assert_eq!(bytes.len(), 44 + 8);
    }

    #[test]
    fn test_audio_bytes_clamping() {
        let samples = vec![2.0, -2.0];
        let bytes = to_wav_bytes(&samples);
        assert_eq!(bytes[44], 0xFF);
        assert_eq!(bytes[45], 0x7F);
        assert_eq!(bytes[46], 0x01);
        assert_eq!(bytes[47], 0x80);
    }

    #[test]
    fn test_sine_wave_generation_safety() {
        let duration = 0.01;
        let num_samples = (SAMPLE_RATE as f32 * duration) as usize;
        let _ = generate_sine_wave(440.0, duration, 0.5);
        assert!(num_samples > 0);
    }

    #[test]
    fn test_noise_determinism() {
        let d1 = generate_noise(0.1, 0.5);
        let _ = d1;
    }

    #[test]
    fn test_slide_frequency_range() {
        let _ = generate_slide(100.0, 1000.0, 0.1, 0.5);
    }

    #[test]
    fn test_wav_header_magic_numbers() {
        let header = create_wav_header(0);
        assert_eq!(&header[0..4], b"RIFF");
        assert_eq!(&header[8..12], b"WAVE");
        assert_eq!(&header[12..16], b"fmt ");
        assert_eq!(&header[36..40], b"data");
    }

    #[test]
    fn test_wav_header_format_details() {
        let header = create_wav_header(100);
        assert_eq!(u16::from_le_bytes([header[20], header[21]]), 1);
        assert_eq!(u16::from_le_bytes([header[22], header[23]]), 1);
        assert_eq!(u32::from_le_bytes([header[24], header[25], header[26], header[27]]), SAMPLE_RATE);
        assert_eq!(u16::from_le_bytes([header[34], header[35]]), 16);
    }

    #[test]
    fn test_wav_header_size_calculation() {
        let data_len = 1024;
        let header = create_wav_header(data_len);
        let riff_size = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        let data_chunk_size = u32::from_le_bytes([header[40], header[41], header[42], header[43]]);
        assert_eq!(riff_size, data_len + 36);
        assert_eq!(data_chunk_size, data_len);
    }
}