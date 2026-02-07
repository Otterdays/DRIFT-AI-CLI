//! Wire client - TCP connection to agent host

use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

#[derive(Debug)]
pub struct WireMessage {
    pub msg_type: String,
    pub payload: String,
    pub seq: u64,
}

pub struct WireClient {
    receiver: Receiver<WireMessage>,
}

impl WireClient {
    pub fn connect(addr: &str) -> Option<Self> {
        let stream = TcpStream::connect(addr).ok()?;
        let (tx, rx) = channel();
        
        thread::spawn(move || {
            let reader = BufReader::new(stream);
            for line in reader.lines().flatten() {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&line) {
                    let msg = WireMessage {
                        msg_type: json["type"].as_str().unwrap_or("").to_string(),
                        payload: json["payload"].as_str().unwrap_or("").to_string(),
                        seq: json["seq"].as_u64().unwrap_or(0),
                    };
                    if tx.send(msg).is_err() {
                        break;
                    }
                }
            }
        });
        
        Some(Self { receiver: rx })
    }
    
    pub fn try_recv(&self) -> Option<WireMessage> {
        match self.receiver.try_recv() {
            Ok(msg) => Some(msg),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => None,
        }
    }
}
