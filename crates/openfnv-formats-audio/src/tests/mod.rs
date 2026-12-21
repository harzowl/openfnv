//! Synthetic and retail audio decoder tests.

use std::fs;
use std::io::Cursor;

use openfnv_formats_bsa::{Archive, ArchivePath};

use crate::{AudioFormat, AudioFormatError, PcmBuffer};

fn spec(
    channels: u16,
    sample_rate: u32,
    bits_per_sample: u16,
    sample_format: hound::SampleFormat,
) -> hound::WavSpec {
    hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample,
        sample_format,
    }
}

fn wav_fixture(
    spec: hound::WavSpec,
    write: impl FnOnce(&mut hound::WavWriter<&mut Cursor<Vec<u8>>>),
) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());

    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("wav writer");
        write(&mut writer);
        writer.finalize().expect("finalize wav");
    }

    cursor.into_inner()
}

fn write_samples<T: hound::Sample + Copy>(
    writer: &mut hound::WavWriter<&mut Cursor<Vec<u8>>>,
    samples: &[T],
) {
    for sample in samples {
        writer.write_sample(*sample).expect("write sample");
    }
}

#[test]
fn decodes_sixteen_bit_pcm_wav_to_normalized_samples() {
    let bytes = wav_fixture(spec(1, 22_050, 16, hound::SampleFormat::Int), |writer| {
        write_samples(writer, &[0i16, i16::MAX / 2, i16::MIN, i16::MAX]);
    });
    let pcm = PcmBuffer::decode(&bytes).expect("decode wav");

    assert_eq!(pcm.format(), AudioFormat::new(22_050, 1).expect("format"));
    assert_eq!(pcm.frames(), 4);
    assert!(pcm.samples()[0].abs() < f32::EPSILON);
    assert!((pcm.samples()[1] - 0.5).abs() < 0.001);
    assert!((pcm.samples()[2] + 1.0).abs() < f32::EPSILON);
}

#[test]
fn decodes_float_wav_without_rescaling() {
    let bytes = wav_fixture(spec(2, 48_000, 32, hound::SampleFormat::Float), |writer| {
        write_samples(writer, &[0.25f32, -0.5, 0.75, -1.0]);
    });
    let pcm = PcmBuffer::decode(&bytes).expect("decode wav");

    assert_eq!(pcm.format().channels(), 2);
    assert_eq!(pcm.frames(), 2);
    assert_eq!(pcm.samples(), [0.25, -0.5, 0.75, -1.0]);
}

#[test]
fn trims_partial_frames_when_wrapping_pcm() {
    let format = AudioFormat::new(8_000, 3).expect("format");
    let pcm = PcmBuffer::builder()
        .format(format)
        .samples(vec![0.1, 0.2, 0.3, 0.4, 0.5])
        .build();

    assert_eq!(pcm.frames(), 1);
    assert_eq!(pcm.samples().len(), 3);
}

#[test]
fn rejects_zero_sample_rate_and_zero_channels() {
    assert!(matches!(
        AudioFormat::new(0, 2),
        Err(AudioFormatError::InvalidFormat { .. })
    ));
    assert!(matches!(
        AudioFormat::new(48_000, 0),
        Err(AudioFormatError::InvalidFormat { .. })
    ));
}

#[test]
fn rejects_unknown_and_truncated_containers_without_panicking() {
    assert!(matches!(
        PcmBuffer::decode(b"not audio"),
        Err(AudioFormatError::UnrecognisedFormat)
    ));
    assert!(matches!(
        PcmBuffer::decode(b"OggS"),
        Err(AudioFormatError::Ogg { .. })
    ));
    assert!(matches!(
        PcmBuffer::decode(b"RIFF\x04\x00\x00\x00WAVE"),
        Err(AudioFormatError::Wav { .. })
    ));
    assert!(matches!(
        PcmBuffer::decode(b"ID3\x04"),
        Err(AudioFormatError::Mp3 { .. })
    ));
}

#[test]
fn decodes_retail_voice_ogg_when_available() {
    let Some(directory) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let archive = Archive::open(std::path::PathBuf::from(directory).join("Fallout - Voices1.bsa"))
        .expect("voice archive");
    let path = ArchivePath::parse(
        r"sound\voice\falloutnv.esm\maleold01\vcg01_vcg01docmitchelltopi_00105562_1.ogg",
    )
    .expect("voice path");
    let bytes = archive.read(&path).expect("voice bytes");
    let pcm = PcmBuffer::decode(&bytes).expect("decode voice");

    assert!(pcm.format().sample_rate_hz() >= 22_050);
    assert!(pcm.format().channels() >= 1);
    assert!(pcm.frames() > 1_000, "decoded {} frames", pcm.frames());
}

#[test]
fn decodes_retail_mp3_track_when_available() {
    let Some(path) =
        openfnv_test_support::game_data_file("Sound/songs/radionv/MUS_Johnny_Guitar.mp3")
    else {
        return;
    };
    let bytes = fs::read(path).expect("read track");
    let pcm = PcmBuffer::decode(&bytes).expect("decode mp3");

    assert_eq!(pcm.format().sample_rate_hz(), 44_100);
    assert_eq!(pcm.format().channels(), 2);
    assert!(pcm.frames() > 44_100);
}
