//! PTY Bridge - Spawn and manage shell processes

use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::io::{BufRead, BufReader};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

pub struct PtyBridge {
    receiver: Receiver<String>,
    writer: Box<dyn std::io::Write + Send>,
}

impl PtyBridge {
    pub fn spawn_shell() -> Option<Self> {
        let pty_system = NativePtySystem::default();
        
        let pair = pty_system.openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        }).ok()?;

        // Spawn shell (cmd on Windows, bash on Unix)
        let mut cmd = CommandBuilder::new(if cfg!(windows) { "cmd" } else { "bash" });
        let _child = pair.slave.spawn_command(cmd).ok()?;
        
        let reader = pair.master.try_clone_reader().ok()?;
        let writer = pair.master.take_writer().ok()?;
        
        let (tx, rx) = channel();
        
        // Background thread reads PTY output
        thread::spawn(move || {
            let buf_reader = BufReader::new(reader);
            for line in buf_reader.lines().flatten() {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        
        Some(Self { receiver: rx, writer })
    }
    
    pub fn try_recv(&self) -> Option<String> {
        match self.receiver.try_recv() {
            Ok(line) => Some(line),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => None,
        }
    }
    
    pub fn send(&mut self, input: &str) -> std::io::Result<()> {
        use std::io::Write;
        self.writer.write_all(input.as_bytes())?;
        self.writer.flush()
    }
}
