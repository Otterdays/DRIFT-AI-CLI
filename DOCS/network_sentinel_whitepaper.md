# NetSentinel: LAN Security Monitoring Tool
## Technical Architecture Whitepaper

> **Version:** 1.0.0  
> **Date:** January 31, 2026  
> **Classification:** Internal Architecture Document

---

## Table of Contents

1. [Executive Summary](#executive-summary)
2. [Project Vision & Goals](#project-vision--goals)
3. [Technology Stack Selection](#technology-stack-selection)
4. [System Architecture](#system-architecture)
5. [Core Modules](#core-modules)
6. [Data Flow Architecture](#data-flow-architecture)
7. [Storage Strategy](#storage-strategy)
8. [Detection Engine](#detection-engine)
9. [User Interface](#user-interface)
10. [Deployment Architecture](#deployment-architecture)
11. [Security Considerations](#security-considerations)
12. [Performance Targets](#performance-targets)
13. [Development Roadmap](#development-roadmap)
14. [Appendix: Rust Crate Dependencies](#appendix-rust-crate-dependencies)

---

## Executive Summary

**NetSentinel** is a high-performance, Windows-native network traffic monitoring tool designed for comprehensive LAN security analysis. Built with a "finetooth comb" philosophy, it provides deep packet inspection, real-time threat detection, and historical traffic analysis for home and small business networks.

### Key Differentiators

| Feature | NetSentinel Approach |
|---------|---------------------|
| **Performance** | Rust-based engine with zero-copy packet processing |
| **Accuracy** | Deep Packet Inspection (DPI) with 170+ protocol detection |
| **Usability** | Modern native desktop UI (not a web console) |
| **Detection** | Hybrid: signature-based + statistical anomaly detection |
| **Deployment** | Passive monitoring (no impact on network traffic) |

---

## Project Vision & Goals

### Primary Objectives

1. **Complete Visibility** — Capture and analyze 100% of LAN traffic with packet-level granularity
2. **Real-Time Detection** — Identify threats, anomalies, and suspicious behavior as they occur
3. **Historical Analysis** — Retain traffic metadata for forensic investigation and trend analysis
4. **Device Intelligence** — Automatic discovery and fingerprinting of all LAN devices
5. **Actionable Alerts** — Clear, prioritized notifications with context for decision-making

### Target Use Cases

- **Home Network Security** — Monitor IoT devices, detect unauthorized access, identify data exfiltration
- **Small Business LAN** — Compliance monitoring, employee activity visibility, intrusion detection
- **LAN Server Deployment** — Centralized monitoring station with port mirroring/TAP integration
- **Incident Response** — Forensic packet capture and timeline reconstruction

---

## Technology Stack Selection

### Primary Language: **Rust**

After extensive analysis of performance benchmarks, ecosystem maturity, and Windows compatibility, **Rust** was selected as the primary implementation language.

#### Decision Rationale

| Criterion | Rust | Go | C++ | Python |
|-----------|------|-----|-----|--------|
| **Raw Performance** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐ |
| **Memory Safety** | ⭐⭐⭐⭐⭐ (compile-time) | ⭐⭐⭐⭐ (GC) | ⭐⭐ (manual) | ⭐⭐⭐⭐ (GC) |
| **GC Pauses** | None | Yes | None | Yes |
| **Network Libraries** | Excellent | Excellent | Excellent | Good |
| **Windows Support** | Good | Excellent | Excellent | Good |
| **Development Speed** | Moderate | Fast | Slow | Fast |

#### Key Evidence

- **Sniffnet** (Rust-based network monitor) processes PCAP files **2x faster than Wireshark**
- Rust's ownership model prevents entire classes of security vulnerabilities
- No garbage collector means predictable, low-latency packet processing
- Mature ecosystem: `pcap`, `pnet`, `tokio`, `rayon` crates

### Desktop UI Framework: **Tauri v2**

| Criterion | Tauri | Electron | Native (Win32) |
|-----------|-------|----------|----------------|
| **Bundle Size** | ~5 MB | ~150 MB | ~2 MB |
| **Memory Usage** | Low | High | Low |
| **Rust Integration** | Native | FFI | FFI |
| **Cross-Platform** | Yes | Yes | No |

Tauri v2 provides:
- Native Windows performance via system WebView2
- Direct Rust backend integration
- Serialization-free IPC for large data transfers
- Capability-based security model

### Packet Capture: **Npcap + pcap-rs**

- **Npcap**: Industry-standard Windows packet capture driver (Wireshark's engine)
- **pcap-rs**: Rust bindings with safe abstractions
- **pnet**: Low-level packet construction and parsing

### Deep Packet Inspection: **nDPI**

- Open-source DPI library from ntop
- Detects **170+ protocols** including encrypted traffic fingerprinting
- Handles non-standard ports and protocol tunneling
- Rust FFI bindings via `ndpi-rs` or custom wrapper

### Concurrency: **Tokio + Rayon**

```
┌─────────────────────────────────────────────────────────┐
│                    Concurrency Model                     │
├─────────────────────────────────────────────────────────┤
│  Tokio (async I/O)          │  Rayon (parallelism)      │
│  ─────────────────          │  ──────────────────       │
│  • Network I/O              │  • Packet batch processing│
│  • Database queries         │  • Protocol dissection    │
│  • UI event handling        │  • Signature matching     │
│  • Alert notifications      │  • Statistical analysis   │
└─────────────────────────────────────────────────────────┘
```

---

## System Architecture

### High-Level Architecture

```
┌──────────────────────────────────────────────────────────────────────────┐
│                           NetSentinel System                              │
├──────────────────────────────────────────────────────────────────────────┤
│                                                                           │
│   ┌─────────────┐    ┌─────────────────────────────────────────────┐     │
│   │   Npcap     │───▶│            CAPTURE ENGINE                   │     │
│   │   Driver    │    │  • Ring buffer (lock-free)                  │     │
│   └─────────────┘    │  • BPF pre-filtering                        │     │
│                      │  • Interface abstraction                     │     │
│                      └────────────────┬────────────────────────────┘     │
│                                       │                                   │
│                                       ▼                                   │
│                      ┌─────────────────────────────────────────────┐     │
│                      │          PROTOCOL ANALYZER                   │     │
│                      │  • L2-L4 header parsing                     │     │
│                      │  • nDPI protocol detection                  │     │
│                      │  • Flow reassembly                          │     │
│                      │  • JA3/JA4 TLS fingerprinting               │     │
│                      └────────────────┬────────────────────────────┘     │
│                                       │                                   │
│                      ┌────────────────┴────────────────┐                 │
│                      ▼                                  ▼                 │
│   ┌─────────────────────────────┐    ┌─────────────────────────────┐    │
│   │     STORAGE MANAGER         │    │     DETECTION ENGINE        │    │
│   │  • QuestDB (metrics)        │    │  • Suricata-compatible rules│    │
│   │  • SQLite (inventory)       │    │  • Anomaly detection        │    │
│   │  • PCAP (forensics)         │    │  • Threat intel feeds       │    │
│   └─────────────────────────────┘    └──────────────┬──────────────┘    │
│                      │                               │                   │
│                      │         ┌────────────────────┘                   │
│                      ▼         ▼                                         │
│                      ┌─────────────────────────────────────────────┐    │
│                      │          ALERT MANAGER                       │    │
│                      │  • Deduplication & correlation              │    │
│                      │  • Severity classification                  │    │
│                      │  • Desktop notifications                    │    │
│                      └────────────────┬────────────────────────────┘    │
│                                       │                                  │
│                                       ▼                                  │
│                      ┌─────────────────────────────────────────────┐    │
│                      │          DASHBOARD UI (Tauri)               │    │
│                      │  • Real-time traffic visualization          │    │
│                      │  • Device map & inventory                   │    │
│                      │  • Alert panel & history                    │    │
│                      │  • Historical analysis                      │    │
│                      └─────────────────────────────────────────────┘    │
│                                                                          │
└──────────────────────────────────────────────────────────────────────────┘
```

### Process Architecture

```
┌────────────────────────────────────────────────────────────────┐
│                    Process Separation                           │
├────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌───────────────────────┐    ┌───────────────────────┐        │
│  │  Capture Service      │    │  UI Process           │        │
│  │  (ELEVATED)           │    │  (USER)               │        │
│  │  ──────────────────   │    │  ──────────────────   │        │
│  │  • Packet capture     │◀──▶│  • Dashboard          │        │
│  │  • Protocol analysis  │IPC │  • Configuration      │        │
│  │  • Detection engine   │    │  • Alert management   │        │
│  │  • Storage writes     │    │  • Visualization      │        │
│  └───────────────────────┘    └───────────────────────┘        │
│                                                                 │
│  Principle of Least Privilege:                                  │
│  Only capture service requires admin rights                     │
│                                                                 │
└────────────────────────────────────────────────────────────────┘
```

---

## Core Modules

### 1. Capture Engine (`capture/`)

**Purpose**: Interface with network hardware to capture raw packets.

```rust
// Conceptual API
pub struct CaptureEngine {
    interface: NetworkInterface,
    buffer: RingBuffer<Packet>,
    filter: Option<BpfFilter>,
}

impl CaptureEngine {
    pub fn start(&self) -> Result<PacketStream>;
    pub fn set_filter(&mut self, filter: &str) -> Result<()>;
    pub fn list_interfaces() -> Vec<NetworkInterface>;
}
```

**Key Features**:
- Lock-free ring buffer for zero-copy packet handling
- BPF filter support for high-performance pre-filtering
- Promiscuous mode for complete LAN visibility
- Interface hot-swap support

### 2. Protocol Analyzer (`analyzer/`)

**Purpose**: Parse and classify network traffic.

**Layer Processing**:

| Layer | Parsing | Output |
|-------|---------|--------|
| L2 (Ethernet) | Source/Dest MAC, VLAN tags | Device identification |
| L3 (Network) | IP addresses, TTL, fragmentation | Connection mapping |
| L4 (Transport) | TCP/UDP ports, flags, sequence | Flow tracking |
| L7 (Application) | nDPI protocol detection | Application classification |

**Special Capabilities**:
- **TCP Stream Reassembly**: Reconstruct application-layer data from TCP segments
- **TLS Fingerprinting**: JA3/JA4 hashes for encrypted connection profiling
- **DNS Analysis**: Extract queried domains for reputation checking
- **HTTP Metadata**: URLs, User-Agents, response codes (unencrypted only)

### 3. Storage Manager (`storage/`)

**Purpose**: Persist traffic data for analysis and compliance.

**Storage Tiers**:

```
┌─────────────────────────────────────────────────────────────┐
│                     Storage Architecture                     │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  HOT TIER (Real-time)                                       │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  QuestDB                                             │   │
│  │  • Per-second traffic metrics                       │   │
│  │  • Protocol distribution                            │   │
│  │  • Bandwidth by device                              │   │
│  │  • Retention: 30 days                               │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                              │
│  WARM TIER (Queryable)                                      │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  SQLite                                              │   │
│  │  • Device inventory                                  │   │
│  │  • Connection logs (5-tuple)                        │   │
│  │  • Alert history                                    │   │
│  │  • Configuration                                    │   │
│  │  • Retention: 90 days                               │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                              │
│  COLD TIER (Forensics)                                      │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  PCAP Files                                          │   │
│  │  • Triggered by alerts or manual                    │   │
│  │  • Full packet capture with payloads                │   │
│  │  • Retention: 7 days (space-limited)                │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### 4. Detection Engine (`detection/`)

**Purpose**: Identify threats, anomalies, and policy violations.

**Detection Methods**:

#### A. Signature-Based Detection

Suricata-compatible rule format for interoperability with existing threat intelligence:

```suricata
# Example: Detect potential C2 beacon
alert tcp $HOME_NET any -> $EXTERNAL_NET any (
    msg:"Possible C2 Beacon - Regular Interval";
    flow:established,to_server;
    dsize:<100;
    detection_filter:track by_src, count 10, seconds 60;
    classtype:trojan-activity;
    sid:1000001; rev:1;
)

# Example: Detect DNS tunneling
alert dns $HOME_NET any -> any 53 (
    msg:"Possible DNS Tunneling - Long Query";
    dns.query; content:"|00|"; offset:50;
    classtype:policy-violation;
    sid:1000002; rev:1;
)
```

**Built-in Rule Categories**:
- Port scanning detection
- ARP spoofing/MITM detection
- DNS anomalies (tunneling, DGA domains)
- Malware C2 patterns
- Data exfiltration indicators
- Brute force attempts

#### B. Statistical Anomaly Detection

Inspired by Arize observability patterns:

```
┌────────────────────────────────────────────────────────────┐
│            Anomaly Detection Framework                      │
├────────────────────────────────────────────────────────────┤
│                                                             │
│  1. Baseline Establishment (Learning Period)                │
│     • Collect 14 days of normal traffic patterns           │
│     • Calculate per-device, per-hour baselines             │
│     • Store mean and standard deviation for each metric    │
│                                                             │
│  2. Real-time Comparison                                    │
│     • Compare current values against baseline              │
│     • Flag if > N standard deviations from mean            │
│     • Configurable sensitivity (1.0 - 3.0 σ)               │
│                                                             │
│  3. Adaptive Thresholds                                     │
│     • Auto-adjust based on time of day                     │
│     • Weekday vs. weekend profiles                         │
│     • Decay old baseline data over time                    │
│                                                             │
│  Monitored Metrics:                                         │
│  ─────────────────                                          │
│  • Bytes/sec (inbound, outbound, per device)               │
│  • Connection rate (new connections per minute)            │
│  • Protocol distribution shifts                            │
│  • Geographic destination changes                          │
│  • DNS query volume                                        │
│  • Failed connection attempts                              │
│                                                             │
└────────────────────────────────────────────────────────────┘
```

### 5. Device Tracker (`inventory/`)

**Purpose**: Maintain an accurate inventory of all LAN devices.

**Discovery Methods**:
- **Passive**: Learn devices from observed traffic
- **Active** (optional): ARP scans, mDNS queries, NetBIOS lookups

**Device Record**:

```rust
pub struct Device {
    mac_address: MacAddr,
    ip_addresses: Vec<IpAddr>,        // May have multiple
    hostname: Option<String>,
    vendor: Option<String>,           // OUI lookup
    device_type: Option<DeviceType>,  // Fingerprinted
    first_seen: DateTime<Utc>,
    last_seen: DateTime<Utc>,
    traffic_stats: TrafficStats,
    risk_score: u8,                   // 0-100
}
```

### 6. Alert Manager (`alerts/`)

**Purpose**: Process, deduplicate, and deliver alerts.

**Alert Pipeline**:

```
Raw Event → Deduplication → Correlation → Severity → Notification
                                            │
                                            ▼
                                    ┌───────────────┐
                                    │ Alert Record  │
                                    ├───────────────┤
                                    │ • Timestamp   │
                                    │ • Severity    │
                                    │ • Category    │
                                    │ • Source IP   │
                                    │ • Dest IP     │
                                    │ • Rule/Reason │
                                    │ • Evidence    │
                                    │ • Status      │
                                    └───────────────┘
```

**Severity Levels**:

| Level | Meaning | Examples |
|-------|---------|----------|
| 🔴 Critical | Active attack, immediate action needed | Ransomware signature, active exfiltration |
| 🟠 High | Significant threat, investigate promptly | Port scan, C2 communication |
| 🟡 Medium | Suspicious activity, review when possible | Unusual destination, new device |
| 🟢 Low | Informational, policy awareness | Protocol anomaly, bandwidth spike |

---

## Data Flow Architecture

### Packet Processing Pipeline

```
┌─────────────────────────────────────────────────────────────────────┐
│                        Data Flow Pipeline                            │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  ┌──────────┐                                                        │
│  │   NIC    │  Raw Ethernet Frames                                   │
│  └────┬─────┘                                                        │
│       │                                                              │
│       ▼ BPF Filter (kernel space)                                    │
│  ┌──────────┐                                                        │
│  │  Npcap   │  Filtered Packets                                      │
│  └────┬─────┘                                                        │
│       │                                                              │
│       ▼ Memory-mapped ring buffer                                    │
│  ┌──────────────────────────────────────────────────┐               │
│  │            Capture Thread (1 per interface)       │               │
│  │  • Read packets from ring buffer                  │               │
│  │  • Batch into chunks (e.g., 1000 packets)        │               │
│  │  • Send to analyzer channel                       │               │
│  └────────────────────────┬─────────────────────────┘               │
│                           │                                          │
│                           ▼ MPSC Channel                             │
│  ┌──────────────────────────────────────────────────┐               │
│  │            Analyzer Thread Pool (Rayon)           │               │
│  │  • Parse headers (L2-L4)                         │               │
│  │  • Protocol detection (nDPI)                     │               │
│  │  • Flow tracking                                 │               │
│  │  • Produce: FlowRecord, Metrics                  │               │
│  └────────────────────────┬─────────────────────────┘               │
│                           │                                          │
│            ┌──────────────┼──────────────┐                          │
│            ▼              ▼              ▼                          │
│     ┌──────────┐   ┌──────────┐   ┌──────────┐                      │
│     │ QuestDB  │   │  SQLite  │   │ Detection│                      │
│     │ (metrics)│   │  (flows) │   │  Engine  │                      │
│     └──────────┘   └──────────┘   └────┬─────┘                      │
│                                        │                             │
│                                        ▼                             │
│                                 ┌──────────┐                         │
│                                 │  Alerts  │                         │
│                                 └────┬─────┘                         │
│                                      │                               │
│                                      ▼ Tauri Event                   │
│                                 ┌──────────┐                         │
│                                 │ Dashboard│                         │
│                                 └──────────┘                         │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Storage Strategy

### QuestDB Schema (Time-Series Metrics)

```sql
-- Traffic metrics (per second)
CREATE TABLE traffic_metrics (
    timestamp TIMESTAMP,
    interface STRING,
    bytes_in LONG,
    bytes_out LONG,
    packets_in LONG,
    packets_out LONG,
    connections_new INT,
    connections_active INT
) TIMESTAMP(timestamp) PARTITION BY DAY;

-- Per-device metrics
CREATE TABLE device_metrics (
    timestamp TIMESTAMP,
    mac_address STRING,
    ip_address STRING,
    bytes_in LONG,
    bytes_out LONG,
    protocol STRING,
    dest_port INT
) TIMESTAMP(timestamp) PARTITION BY DAY;

-- Protocol distribution
CREATE TABLE protocol_stats (
    timestamp TIMESTAMP,
    protocol STRING,
    bytes LONG,
    packets LONG
) TIMESTAMP(timestamp) PARTITION BY DAY;
```

### SQLite Schema (Relational Data)

```sql
-- Device inventory
CREATE TABLE devices (
    id INTEGER PRIMARY KEY,
    mac_address TEXT UNIQUE NOT NULL,
    hostname TEXT,
    vendor TEXT,
    device_type TEXT,
    first_seen DATETIME NOT NULL,
    last_seen DATETIME NOT NULL,
    risk_score INTEGER DEFAULT 0
);

-- Connection log
CREATE TABLE connections (
    id INTEGER PRIMARY KEY,
    timestamp DATETIME NOT NULL,
    src_mac TEXT NOT NULL,
    src_ip TEXT NOT NULL,
    src_port INTEGER,
    dst_ip TEXT NOT NULL,
    dst_port INTEGER NOT NULL,
    protocol TEXT NOT NULL,
    bytes_sent INTEGER,
    bytes_recv INTEGER,
    duration_ms INTEGER,
    application TEXT,
    FOREIGN KEY (src_mac) REFERENCES devices(mac_address)
);

-- Alert history
CREATE TABLE alerts (
    id INTEGER PRIMARY KEY,
    timestamp DATETIME NOT NULL,
    severity TEXT NOT NULL,
    category TEXT NOT NULL,
    rule_id TEXT,
    src_ip TEXT,
    dst_ip TEXT,
    message TEXT NOT NULL,
    evidence TEXT,
    status TEXT DEFAULT 'new',
    acknowledged_at DATETIME,
    acknowledged_by TEXT
);

-- Detection rules
CREATE TABLE rules (
    id INTEGER PRIMARY KEY,
    sid INTEGER UNIQUE NOT NULL,
    enabled BOOLEAN DEFAULT TRUE,
    rule_text TEXT NOT NULL,
    category TEXT,
    description TEXT,
    created_at DATETIME,
    updated_at DATETIME
);
```

---

## User Interface

### Dashboard Layout

```
┌────────────────────────────────────────────────────────────────────────┐
│  NetSentinel                                    ⚙️ Settings  🔔 Alerts │
├────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐  │
│  │                    REAL-TIME TRAFFIC GRAPH                       │  │
│  │  ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█████▓▓▓▓▓▓▓▓▓▓▓▓▓ │  │
│  │  ───────────────────────────────────────────────────────────── │  │
│  │  50 Mbps ─────────────────────────────────────────── Inbound   │  │
│  │  30 Mbps ─────────────────────────────────────────── Outbound  │  │
│  └─────────────────────────────────────────────────────────────────┘  │
│                                                                         │
│  ┌─────────────────────────┐  ┌─────────────────────────────────────┐ │
│  │      DEVICE MAP         │  │           ACTIVE ALERTS              │ │
│  │                         │  │                                      │ │
│  │    🖥️ Server           │  │  🔴 Possible port scan detected     │ │
│  │      │                  │  │     Source: 192.168.1.45            │ │
│  │    ──┼──                │  │     Time: 2 minutes ago             │ │
│  │   │  │  │               │  │                                      │ │
│  │  📱 💻 📺             │  │  🟡 New device joined network       │ │
│  │                         │  │     MAC: AA:BB:CC:DD:EE:FF          │ │
│  │  12 devices online      │  │     Time: 15 minutes ago            │ │
│  └─────────────────────────┘  └─────────────────────────────────────┘ │
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐  │
│  │  TOP TALKERS              │  PROTOCOL DISTRIBUTION               │  │
│  │  ────────────             │  ─────────────────────               │  │
│  │  1. 192.168.1.10 (45 GB)  │  ████████████ HTTPS (72%)           │  │
│  │  2. 192.168.1.25 (12 GB)  │  ████ DNS (15%)                     │  │
│  │  3. 192.168.1.42 (8 GB)   │  ██ QUIC (8%)                       │  │
│  │  4. 192.168.1.5  (3 GB)   │  █ Other (5%)                       │  │
│  └─────────────────────────────────────────────────────────────────┘  │
│                                                                         │
└────────────────────────────────────────────────────────────────────────┘
```

### UI Technology

- **Framework**: Tauri v2 + SvelteKit (or React)
- **Styling**: TailwindCSS with dark mode default
- **Charts**: Chart.js or D3.js for visualizations
- **Real-time**: Tauri events for live updates

---

## Deployment Architecture

### Recommended: Passive Monitoring with Port Mirroring

```
┌─────────────────────────────────────────────────────────────────────┐
│                    LAN Deployment Architecture                       │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│                        ┌─────────────┐                               │
│                        │   Router    │                               │
│                        │  (Gateway)  │                               │
│                        └──────┬──────┘                               │
│                               │                                      │
│                        ┌──────┴──────┐                               │
│                        │   Managed   │                               │
│                        │   Switch    │◀── Port Mirror Configuration │
│                        └┬───┬───┬───┬┘     (all ports → mirror port)│
│                         │   │   │   │                                │
│            ┌────────────┘   │   │   └────────────┐                  │
│            │                │   │                │                   │
│       ┌────┴────┐     ┌────┴────┐     ┌────┴────┐                   │
│       │   PC    │     │  Phone  │     │   IoT   │                   │
│       └─────────┘     └─────────┘     └─────────┘                   │
│            │                                                         │
│            │ Mirror Port                                             │
│            ▼                                                         │
│       ┌─────────────────────────────────┐                           │
│       │      NetSentinel Server         │                            │
│       │  ─────────────────────────      │                            │
│       │  • Dedicated NIC for capture    │                            │
│       │  • Promiscuous mode enabled     │                            │
│       │  • No IP address (stealth)      │                            │
│       │  • Second NIC for management    │                            │
│       └─────────────────────────────────┘                           │
│                                                                      │
│  Advantages:                                                         │
│  ✓ See ALL traffic (not just to/from monitor)                       │
│  ✓ No impact on network performance                                 │
│  ✓ No single point of failure                                       │
│  ✓ Invisible to attackers                                           │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

### Alternative: Inline Gateway Mode

For maximum control (can block traffic):

```
Internet ─── Router ─── [NetSentinel] ─── Switch ─── Devices
                              │
                        (Inline Mode)
                        • Can DROP malicious packets
                        • Adds latency (minimal with Rust)
                        • Single point of failure risk
```

---

## Security Considerations

### Tool Security

| Risk | Mitigation |
|------|------------|
| **Elevated Privileges** | Separate capture service (admin) from UI (user) |
| **Sensitive Data in Captures** | Encrypt PCAP files at rest, limit retention |
| **Rule File Tampering** | Integrity checking, signed rule updates |
| **Dashboard Access** | Local-only binding, optional authentication |
| **Self-Targeting** | Resistance to evasion techniques |

### Data Privacy

- **Explicit Consent**: Clear indication that monitoring is active
- **Exclusion Lists**: Ability to exclude certain IPs/MACs from logging
- **Data Minimization**: Configurable detail level (metadata vs. payload)
- **Secure Deletion**: Proper data wiping on retention expiry

### Windows-Specific

- Run capture service as LocalSystem with minimal permissions
- Use Windows Firewall to restrict dashboard access
- Integrate with Windows Security Center if possible
- Support Windows Event Log for enterprise integration

---

## Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| **Throughput** | 1 Gbps sustained | Full packet capture at line rate |
| **Latency** | < 1ms per packet | From capture to analysis complete |
| **Memory** | < 500 MB typical | With 10K flow table |
| **CPU** | < 20% idle, < 60% peak | On modern quad-core |
| **Disk I/O** | < 50 MB/s avg | Metrics + flow logging |
| **Dashboard Refresh** | < 100ms | Real-time feel |
| **Alert Latency** | < 500ms | From event to notification |

### Optimization Strategies

1. **Zero-Copy Packet Handling**: Use memory-mapped buffers
2. **Batch Processing**: Process packets in chunks (1000+)
3. **Lock-Free Data Structures**: Ring buffers, atomic counters
4. **SIMD Acceleration**: For signature matching where available
5. **Connection Pooling**: For database writes
6. **Lazy Parsing**: Only parse headers needed for current analysis

---

## Development Roadmap

### Phase 1: Foundation (Weeks 1-4)

- [ ] Project scaffolding (Cargo workspace)
- [ ] Npcap integration with pcap-rs
- [ ] Basic packet capture and display
- [ ] Ethernet/IP/TCP/UDP parsing
- [ ] Simple Tauri dashboard shell

### Phase 2: Core Features (Weeks 5-8)

- [ ] nDPI integration for protocol detection
- [ ] Flow tracking and reassembly
- [ ] QuestDB metrics storage
- [ ] SQLite device inventory
- [ ] Real-time dashboard with charts

### Phase 3: Detection (Weeks 9-12)

- [ ] Suricata rule parser
- [ ] Signature matching engine
- [ ] Baseline learning (14-day)
- [ ] Anomaly detection
- [ ] Alert generation and notification

### Phase 4: Polish (Weeks 13-16)

- [ ] Device fingerprinting
- [ ] JA3/JA4 TLS fingerprinting
- [ ] PCAP forensic capture
- [ ] Advanced visualizations
- [ ] Configuration UI
- [ ] Windows installer

### Phase 5: Advanced (Future)

- [ ] Threat intelligence feed integration
- [ ] Machine learning anomaly models
- [ ] Report generation
- [ ] API for external integration
- [ ] Multi-instance coordination

---

## Appendix: Rust Crate Dependencies

```toml
[dependencies]
# Core
tokio = { version = "1.35", features = ["full"] }
rayon = "1.8"
tracing = "0.1"
tracing-subscriber = "0.3"
thiserror = "1.0"
anyhow = "1.0"

# Packet Capture
pcap = "1.1"
pnet = "0.34"

# Protocol Analysis
etherparse = "0.14"
# ndpi-sys = "0.1" # Custom FFI bindings

# Storage
sqlx = { version = "0.7", features = ["runtime-tokio", "sqlite"] }
questdb-rs = "0.4" # Or custom ILP client

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"

# UI Framework
tauri = "2.0"

# Utilities
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1.6", features = ["v4"] }
dashmap = "5.5"  # Concurrent HashMap
crossbeam-channel = "0.5"
parking_lot = "0.12"

# Network Utilities  
mac_address = "1.1"
oui = "0.5"  # MAC vendor lookup
dns-lookup = "2.0"
```

---

## Conclusion

NetSentinel represents a modern approach to LAN security monitoring, combining:

- **Performance**: Rust's zero-cost abstractions and memory safety
- **Accuracy**: Deep packet inspection with 170+ protocol support
- **Usability**: Native Windows desktop experience with real-time dashboards
- **Extensibility**: Suricata-compatible rules and modular architecture

This architecture provides the "finetooth comb" accuracy required for comprehensive network visibility while maintaining the performance necessary for real-time threat detection.

---

*Document generated with assistance from:*
- *Sequential thinking analysis*
- *Web research on network monitoring tools and architectures*
- *Arize observability patterns for anomaly detection*
- *Industry best practices for IDS/IPS systems*
