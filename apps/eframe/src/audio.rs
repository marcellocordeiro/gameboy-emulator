use std::sync::mpsc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device,
    FromSample,
    Host,
    I24,
    Sample,
    SampleFormat,
    SizedSample,
    Stream,
    StreamConfig,
    SupportedStreamConfig,
    U24,
};
use gb_core::constants::{AUDIO_BUFFER_SIZE, AUDIO_SAMPLE_RATE};
use gb_core::types::{AudioBufferSender, StereoSample};
use tracing::{error, info};

type Sender = mpsc::SyncSender<StereoSample>;
type Receiver = mpsc::Receiver<StereoSample>;

pub struct Audio {
    _stream: Stream,
    sender: Sender,
}

impl Audio {
    pub fn new() -> Self {
        let (stream, sender) = stream_setup_for();
        stream.play().unwrap();

        Self {
            _stream: stream,
            sender,
        }
    }

    pub fn get_callback(&self) -> Box<AudioBufferSender> {
        let sender = self.sender.clone();

        Box::new(move |buffer| {
            let (chunks, _) = buffer.as_chunks::<2>();

            for chunk in chunks.iter().copied() {
                #[cfg(not(target_arch = "wasm32"))]
                let _ = sender.send(chunk);

                // Bad
                #[cfg(target_arch = "wasm32")]
                let _ = sender.try_send(chunk);
            }
        })
    }
}

fn stream_setup_for() -> (Stream, Sender) {
    let (_host, device, config) = host_device_setup();

    let (stream, sender) = match config.sample_format() {
        SampleFormat::I8 => make_stream::<i8>(&device, config.into()),
        SampleFormat::I16 => make_stream::<i16>(&device, config.into()),
        SampleFormat::I24 => make_stream::<I24>(&device, config.into()),
        SampleFormat::I32 => make_stream::<i32>(&device, config.into()),
        SampleFormat::I64 => make_stream::<i64>(&device, config.into()),
        SampleFormat::U8 => make_stream::<u8>(&device, config.into()),
        SampleFormat::U16 => make_stream::<u16>(&device, config.into()),
        SampleFormat::U24 => make_stream::<U24>(&device, config.into()),
        SampleFormat::U32 => make_stream::<u32>(&device, config.into()),
        SampleFormat::U64 => make_stream::<u64>(&device, config.into()),
        SampleFormat::F32 => make_stream::<f32>(&device, config.into()),
        SampleFormat::F64 => make_stream::<f64>(&device, config.into()),
        sample_format => panic!("Unsupported sample format '{sample_format}'"),
    };

    (stream, sender)
}

fn host_device_setup() -> (Host, Device, SupportedStreamConfig) {
    let host = cpal::default_host();

    let device = host.default_output_device().unwrap();
    info!("Output device : {}", device.id().unwrap());

    let config = device
        .supported_output_configs()
        .unwrap()
        .filter(|r| r.channels() == 2)
        .find_map(|r| r.try_with_sample_rate(AUDIO_SAMPLE_RATE as u32))
        .expect("device does not support 44.1 kHz");

    info!("Output config : {config:?}");

    (host, device, config)
}

fn make_stream<T>(device: &Device, config: StreamConfig) -> (Stream, Sender)
where
    T: SizedSample + FromSample<f32>,
{
    let num_channels = config.channels as usize;

    let (sender, receiver) = mpsc::sync_channel::<StereoSample>(AUDIO_BUFFER_SIZE);

    let stream = device
        .build_output_stream(
            config,
            move |output: &mut [T], _| process_frame(output, num_channels, &receiver),
            |err| error!("Unable to build output sound stream: {err}"),
            None,
        )
        .unwrap();

    (stream, sender)
}

fn process_frame<SampleType>(output: &mut [SampleType], num_channels: usize, receiver: &Receiver)
where
    SampleType: Sample + FromSample<f32>,
{
    for frame in output.chunks_mut(num_channels) {
        if let Ok(stereo_sample) = receiver.try_recv() {
            let min_supported_channels = num_channels.min(stereo_sample.len());

            for (i, sample) in stereo_sample
                .into_iter()
                .take(min_supported_channels)
                .enumerate()
            {
                frame[i] = SampleType::from_sample(sample);
            }
        } else {
            frame.fill(SampleType::from_sample(0.0));
        }
    }
}
