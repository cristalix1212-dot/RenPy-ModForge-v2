use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

pub struct AudioEngine {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    available: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => {
                let sink = Sink::try_new(&handle).ok();
                let available = sink.is_some();
                if !available {
                    log::warn!("audio output handle is unavailable");
                }
                Self {
                    _stream: Some(stream),
                    handle: Some(handle),
                    sink,
                    available,
                }
            }
            Err(err) => {
                log::warn!("audio output is unavailable: {err}");
                Self {
                    _stream: None,
                    handle: None,
                    sink: None,
                    available: false,
                }
            }
        }
    }

    pub fn available(&self) -> bool {
        self.available
    }

    pub fn play_music(&mut self, path: &Path, looped: bool) -> Result<(), String> {
        if !self.available {
            return Err("Аудиоустройство недоступно".to_owned());
        }
        self.stop();

        let handle = self
            .handle
            .as_ref()
            .ok_or_else(|| "Аудиоустройство недоступно".to_owned())?;
        let sink = Sink::try_new(handle).map_err(|err| format!("Не удалось создать аудиопоток: {err}"))?;
        let file = File::open(path)
            .map_err(|err| format!("Не удалось открыть аудио: {err}"))?;
        let decoder = Decoder::new(BufReader::new(file))
            .map_err(|err| format!("Не удалось декодировать аудио: {err}"))?;

        if looped {
            sink.append(decoder.repeat_infinite());
        } else {
            sink.append(decoder);
        }
        sink.play();
        self.sink = Some(sink);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
    }
}
