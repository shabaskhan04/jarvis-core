//! Minimal platform boundary for Stage 00.
use std::{
    collections::HashMap,
    fmt,
    fs::File,
    io::Read,
    net::{SocketAddr, TcpStream},
    path::PathBuf,
    time::{Duration, Instant},
};

pub struct Secret<T>(T);
impl<T> Secret<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
    pub fn expose(&self) -> &T {
        &self.0
    }
}
impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}
impl<T> fmt::Display for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unavailable,
    TooLarge,
    InvalidPcm,
}
const MAX_BYTES: usize = 65536;
pub const MAX_SAMPLES: usize = MAX_BYTES / 2;

pub trait Clock {
    fn elapsed_ms(&self) -> u128;
}
pub trait Proc {
    fn pid(&self) -> u32;
}
pub trait Net {
    fn reachable(&self, addr: SocketAddr) -> bool;
}
pub trait Fs {
    fn read(&self, path: &str) -> Result<Vec<u8>, Error>;
}
pub trait Audio {
    /// Read one completed signed 16-bit little-endian PCM recording.
    fn capture(&self) -> Result<Vec<i16>, Error>;
}

pub struct System {
    start: Instant,
    pcm: PathBuf,
}
impl System {
    pub fn new(pcm: PathBuf) -> Self {
        Self {
            start: Instant::now(),
            pcm,
        }
    }
}
impl Clock for System {
    fn elapsed_ms(&self) -> u128 {
        self.start.elapsed().as_millis()
    }
}
impl Proc for System {
    fn pid(&self) -> u32 {
        std::process::id()
    }
}
impl Net for System {
    fn reachable(&self, addr: SocketAddr) -> bool {
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok()
    }
}
impl Fs for System {
    fn read(&self, path: &str) -> Result<Vec<u8>, Error> {
        if !std::fs::metadata(path)
            .map_err(|_| Error::Unavailable)?
            .is_file()
        {
            return Err(Error::Unavailable);
        }
        let file = File::open(path).map_err(|_| Error::Unavailable)?;
        let mut bytes = Vec::new();
        file.take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Unavailable)?;
        if bytes.len() > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        Ok(bytes)
    }
}
impl Audio for System {
    fn capture(&self) -> Result<Vec<i16>, Error> {
        let bytes = self.read(self.pcm.to_str().ok_or(Error::Unavailable)?)?;
        let (samples, tail) = bytes.as_chunks::<2>();
        if !tail.is_empty() {
            return Err(Error::InvalidPcm);
        }
        Ok(samples.iter().copied().map(i16::from_le_bytes).collect())
    }
}

#[derive(Default)]
pub struct Fake {
    pub elapsed_ms: u128,
    pub pid: u32,
    pub online: bool,
    pub files: HashMap<String, Vec<u8>>,
    pub samples: Vec<i16>,
}
impl Clock for Fake {
    fn elapsed_ms(&self) -> u128 {
        self.elapsed_ms
    }
}
impl Proc for Fake {
    fn pid(&self) -> u32 {
        self.pid
    }
}
impl Net for Fake {
    fn reachable(&self, _: SocketAddr) -> bool {
        self.online
    }
}
impl Fs for Fake {
    fn read(&self, path: &str) -> Result<Vec<u8>, Error> {
        let bytes = self.files.get(path).ok_or(Error::Unavailable)?;
        if bytes.len() > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        Ok(bytes.clone())
    }
}
impl Audio for Fake {
    fn capture(&self) -> Result<Vec<i16>, Error> {
        if self.samples.len() > MAX_SAMPLES {
            return Err(Error::TooLarge);
        }
        Ok(self.samples.clone())
    }
}
