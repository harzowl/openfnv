//! Deterministic mixer and playback-host tests.

use std::io::Cursor;

use openfnv_formats_audio::{AudioFormat, PcmBuffer};

use crate::{AudioHost, Mixer, SoundCategory};

fn pcm(rate: u32, channels: u16, samples: &[f32]) -> PcmBuffer {
    PcmBuffer::builder()
        .format(AudioFormat::new(rate, channels).expect("format"))
        .samples(samples.to_vec())
        .build()
}

#[test]
fn mixes_voices_with_category_gains_and_removes_finished_ones() {
    let format = AudioFormat::new(8_000, 2).expect("format");
    let mut mixer = Mixer::new(format);
    mixer.add_voice(
        pcm(8_000, 2, &[0.5, -0.5, 0.5, -0.5]),
        SoundCategory::Voice,
        false,
    );
    mixer.set_category_gain(SoundCategory::Voice, 0.5);

    let mut output = [0.0f32; 8];

    mixer.mix_into(&mut output);

    assert!((output[0] - 0.25).abs() < 0.0001);
    assert!((output[1] + 0.25).abs() < 0.0001);
    assert!((output[2] - 0.25).abs() < 0.0001);
    assert!((output[3] + 0.25).abs() < 0.0001);
    assert_eq!(&output[4..], &[0.0, 0.0, 0.0, 0.0]);
    assert_eq!(mixer.active_voices(), 0);
    assert!(mixer.is_silent());
}

#[test]
fn combines_primary_and_secondary_category_gains() {
    let format = AudioFormat::new(8_000, 1).expect("format");
    let mut mixer = Mixer::new(format);
    mixer.set_category_gain(SoundCategory::Voice, 0.8);
    mixer.set_category_secondary_gain(SoundCategory::Voice, 0.5);

    assert!((mixer.category_gain(SoundCategory::Voice) - 0.4).abs() < 0.0001);
}

#[test]
fn stops_one_voice_without_disturbing_another() {
    let format = AudioFormat::new(8_000, 1).expect("format");
    let mut mixer = Mixer::new(format);
    let first = mixer.add_voice(pcm(8_000, 1, &[1.0, 1.0]), SoundCategory::Voice, false);
    mixer.add_voice(pcm(8_000, 1, &[0.25, 0.25]), SoundCategory::Effects, false);
    mixer.stop_voice(first);

    let mut output = [0.0f32; 1];

    mixer.mix_into(&mut output);

    assert!((output[0] - 0.25).abs() < 0.0001);
    assert_eq!(mixer.active_voices(), 1);
}

#[test]
fn resamples_between_source_and_output_rates_linearly() {
    let format = AudioFormat::new(8_000, 2).expect("format");
    let mut mixer = Mixer::new(format);
    mixer.add_voice(
        pcm(4_000, 1, &[0.0, 1.0, 0.0, -1.0]),
        SoundCategory::Voice,
        false,
    );

    let mut output = [0.0f32; 12];

    mixer.mix_into(&mut output);

    let left: Vec<f32> = output
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| frame[0])
        .collect();
    let expected = [0.0, 0.5, 1.0, 0.5, 0.0, -0.5];

    for (actual, expected) in left.iter().zip(expected) {
        assert!((actual - expected).abs() < 0.0001, "{actual} != {expected}");
    }

    assert!(
        output
            .as_chunks::<2>()
            .0
            .iter()
            .all(|frame| frame[0] == frame[1])
    );
}

#[test]
fn loops_a_buffer_while_requested() {
    let format = AudioFormat::new(8_000, 1).expect("format");
    let mut mixer = Mixer::new(format);
    mixer.add_voice(pcm(8_000, 1, &[0.25, 0.5]), SoundCategory::Music, true);

    let mut output = [0.0f32; 6];

    mixer.mix_into(&mut output);

    assert_eq!(output, [0.25, 0.5, 0.25, 0.5, 0.25, 0.5]);
    assert_eq!(mixer.active_voices(), 1);
}

#[test]
fn null_host_plays_replaces_and_stops_one_decoded_wav_voice() {
    let mut cursor = Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("writer");
        writer.write_sample(1000i16).expect("sample");
        writer.finalize().expect("finalize");
    }

    let wav = cursor.into_inner();
    let mut host = AudioHost::null();

    host.play_voice_bytes(&wav).expect("first voice");
    assert_eq!(host.active_voices(), 1);
    host.play_voice_bytes(&wav).expect("replacement voice");
    assert_eq!(host.active_voices(), 1);
    host.stop_active();
    assert_eq!(host.active_voices(), 0);
}
