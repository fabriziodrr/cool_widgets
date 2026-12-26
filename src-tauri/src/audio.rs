#[cfg(windows)]
use std::f32::consts::PI;
#[cfg(windows)]
use std::sync::atomic::Ordering;
use std::sync::{atomic::AtomicBool, Arc};
#[cfg(windows)]
use std::time::Duration;
#[cfg(windows)]
use tauri::Emitter;
use tauri::AppHandle;

/// Starts a lightweight WASAPI loopback audio analyzer that ONLY captures
/// when `is_playing` is true. Emits 5 normalized frequency energy bands
/// (`[f32; 5]`) at ~30fps for a live Dynamic Island waveform visualizer.
#[cfg(windows)]
pub fn start_audio_visualizer(app: AppHandle, is_playing: Arc<AtomicBool>) {
    std::thread::Builder::new()
        .name("wasapi-visualizer".into())
        .spawn(move || {
            use windows::Win32::Media::Audio::{
                eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
                MMDeviceEnumerator, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
                WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVE_FORMAT_PCM,
            };
            use windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE;
            use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
            use windows::Win32::System::Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
                COINIT_MULTITHREADED,
            };

            // KSDATAFORMAT_SUBTYPE_IEEE_FLOAT GUID
            const SUBTYPE_IEEE_FLOAT: windows::core::GUID =
                windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }

            let mut smoothed = [0.0f32; 5];

            loop {
                // Sleep completely idle when nothing is playing (0% CPU)
                if !is_playing.load(Ordering::Relaxed) {
                    if smoothed.iter().any(|&v| v > 0.01) {
                        smoothed = [0.0; 5];
                        let _ = app.emit("audio-levels", smoothed);
                    }
                    std::thread::sleep(Duration::from_millis(120));
                    continue;
                }

                // Attempt to open default output device in loopback mode
                let session_result: windows::core::Result<()> = (|| unsafe {
                    let enumerator: IMMDeviceEnumerator =
                        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                    let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
                    let audio_client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
                    let mix_format_ptr = audio_client.GetMixFormat()?;
                    if mix_format_ptr.is_null() {
                        return Ok(());
                    }

                    let fmt: WAVEFORMATEX = *mix_format_ptr;
                    let channels = fmt.nChannels.max(1) as usize;
                    let sample_rate = fmt.nSamplesPerSec.max(8000) as f32;
                    let bits = fmt.wBitsPerSample;

                    let is_float = if fmt.wFormatTag as u32 == WAVE_FORMAT_IEEE_FLOAT {
                        true
                    } else if fmt.wFormatTag as u32 == WAVE_FORMAT_EXTENSIBLE {
                        let ext = *(mix_format_ptr as *const WAVEFORMATEXTENSIBLE);
                        let sub = ext.SubFormat;
                        sub == SUBTYPE_IEEE_FLOAT
                    } else {
                        false
                    };
                    let is_pcm16 = !is_float && fmt.wFormatTag as u32 == WAVE_FORMAT_PCM && bits == 16;

                    // 100ms buffer duration in 100-ns units
                    let hns_buffer: i64 = 1_000_000;
                    audio_client.Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        AUDCLNT_STREAMFLAGS_LOOPBACK,
                        hns_buffer,
                        0,
                        mix_format_ptr,
                        None,
                    )?;
                    CoTaskMemFree(Some(mix_format_ptr as *const core::ffi::c_void));

                    let capture: IAudioCaptureClient = audio_client.GetService()?;
                    audio_client.Start()?;

                    let mut mono_ring: Vec<f32> = Vec::with_capacity(2048);
                    // Target frequencies for 5 musical bands (Hz)
                    let freqs = [80.0f32, 220.0, 620.0, 1800.0, 5200.0];
                    let gains = [2.6f32, 3.0, 3.6, 4.4, 5.2];

                    while is_playing.load(Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_millis(30));

                        mono_ring.clear();
                        loop {
                            let packet_len = capture.GetNextPacketSize()?;
                            if packet_len == 0 {
                                break;
                            }

                            let mut data_ptr = std::ptr::null_mut();
                            let mut num_frames = 0u32;
                            let mut flags = 0u32;
                            capture.GetBuffer(
                                &mut data_ptr,
                                &mut num_frames,
                                &mut flags,
                                None,
                                None,
                            )?;

                            if !data_ptr.is_null() && num_frames > 0 {
                                // AUDCLNT_BUFFERFLAGS_SILENT = 0x2
                                let is_silent = (flags & 0x2) != 0;
                                if !is_silent {
                                    let frame_count = num_frames as usize;
                                    if is_float {
                                        let slice = std::slice::from_raw_parts(
                                            data_ptr as *const f32,
                                            frame_count * channels,
                                        );
                                        for f in 0..frame_count {
                                            let mut acc = 0.0f32;
                                            for c in 0..channels {
                                                acc += slice[f * channels + c];
                                            }
                                            mono_ring.push(acc / channels as f32);
                                        }
                                    } else if is_pcm16 {
                                        let slice = std::slice::from_raw_parts(
                                            data_ptr as *const i16,
                                            frame_count * channels,
                                        );
                                        for f in 0..frame_count {
                                            let mut acc = 0.0f32;
                                            for c in 0..channels {
                                                acc += slice[f * channels + c] as f32 / 32768.0;
                                            }
                                            mono_ring.push(acc / channels as f32);
                                        }
                                    }
                                }
                            }
                            capture.ReleaseBuffer(num_frames)?;
                        }

                        if mono_ring.len() >= 128 {
                            let n = mono_ring.len().min(512);
                            let slice = &mono_ring[mono_ring.len() - n..];

                            for b in 0..5 {
                                let mag = goertzel_magnitude(slice, sample_rate, freqs[b]);
                                let level = (mag * gains[b]).sqrt().clamp(0.06, 1.0);
                                // Snappy attack, smooth release
                                if level > smoothed[b] {
                                    smoothed[b] = smoothed[b] * 0.35 + level * 0.65;
                                } else {
                                    smoothed[b] = smoothed[b] * 0.72 + level * 0.28;
                                }
                            }
                        } else {
                            // Gentle decay on silence packets
                            for s in &mut smoothed {
                                *s *= 0.78;
                            }
                        }

                        let _ = app.emit("audio-levels", smoothed);
                    }

                    let _ = audio_client.Stop();
                    Ok(())
                })();

                if session_result.is_err() {
                    // Wait before retrying (e.g. audio device switched)
                    std::thread::sleep(Duration::from_secs(1));
                }
            }

            #[allow(unreachable_code)]
            unsafe {
                CoUninitialize();
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_audio_visualizer(_app: AppHandle, _is_playing: Arc<AtomicBool>) {}

/// Fast single-frequency DFT magnitude using Goertzel algorithm with Hann window.
#[cfg(windows)]
fn goertzel_magnitude(samples: &[f32], sample_rate: f32, target_freq: f32) -> f32 {
    let n = samples.len();
    if n == 0 {
        return 0.0;
    }
    let omega = 2.0 * PI * target_freq / sample_rate;
    let coeff = 2.0 * omega.cos();

    let mut q0;
    let mut q1 = 0.0f32;
    let mut q2 = 0.0f32;
    let inv_n = 1.0 / (n as f32);

    for (i, &s) in samples.iter().enumerate() {
        // Hann window prevents spectral leakage
        let w = 0.5 * (1.0 - (2.0 * PI * i as f32 * inv_n).cos());
        q0 = coeff * q1 - q2 + s * w;
        q2 = q1;
        q1 = q0;
    }

    let power = (q1 * q1 + q2 * q2 - q1 * q2 * coeff).max(0.0);
    (power.sqrt() * 2.0 * inv_n).min(1.0)
}
