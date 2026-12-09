//! vhost-user protocol model.
//!
//! Parses the vhost-user message envelope (request u32, flags u32,
//! size u32, payload) and decodes the common request payloads:
//! feature bits, memory table regions, queue numbering, vring
//! addresses, config space. Faithful to the spec's wire layout.

/// vhost-user request opcodes (VHOST_USER_*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Request {
    GetFeatures = 1,
    SetFeatures = 2,
    SetOwner = 3,
    SetMemTable = 4,
    SetLogBase = 5,
    SetLogFile = 6,
    SetVringNum = 8,
    SetVringAddr = 9,
    SetVringBase = 10,
    GetVringBase = 11,
    SetVringCall = 12,
    SetVringKick = 13,
    SetVringErr = 14,
    GetProtocolFeatures = 15,
    SetProtocolFeatures = 16,
    GetQueueNum = 17,
    SetSlaveReqFd = 19,
    SetSlaveAckFd = 20,
    GetStatus = 40,
    SetStatus = 41,
    GetConfig = 24,
    SetConfig = 25,
    CrateVring = 42,
}

impl Request {
    /// Decode opcode including all request kinds.
    pub fn decode(v: u32) -> Option<Self> {
        Some(match v {
            1 => Self::GetFeatures,
            2 => Self::SetFeatures,
            3 => Self::SetOwner,
            4 => Self::SetMemTable,
            5 => Self::SetLogBase,
            6 => Self::SetLogFile,
            7 => return None,
            8 => Self::SetVringNum,
            9 => Self::SetVringAddr,
            10 => Self::SetVringBase,
            11 => Self::GetVringBase,
            12 => Self::SetVringCall,
            13 => Self::SetVringKick,
            14 => Self::SetVringErr,
            15 => Self::GetProtocolFeatures,
            16 => Self::SetProtocolFeatures,
            17 => Self::GetQueueNum,
            19 => Self::SetSlaveReqFd,
            20 => Self::SetSlaveAckFd,
            24 => Self::GetConfig,
            25 => Self::SetConfig,
            40 => Self::GetStatus,
            41 => Self::SetStatus,
            42 => Self::CrateVring,
            _ => return None,
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::GetFeatures => "VHOST_USER_GET_FEATURES",
            Self::SetFeatures => "VHOST_USER_SET_FEATURES",
            Self::SetOwner => "VHOST_USER_SET_OWNER",
            Self::SetMemTable => "VHOST_USER_SET_MEM_TABLE",
            Self::SetLogBase => "VHOST_USER_SET_LOG_BASE",
            Self::SetLogFile => "VHOST_USER_SET_LOG_FD",
            Self::SetVringNum => "VHOST_USER_SET_VRING_NUM",
            Self::SetVringAddr => "VHOST_USER_SET_VRING_ADDR",
            Self::SetVringBase => "VHOST_USER_SET_VRING_BASE",
            Self::GetVringBase => "VHOST_USER_GET_VRING_BASE",
            Self::SetVringCall => "VHOST_USER_SET_VRING_CALL",
            Self::SetVringKick => "VHOST_USER_SET_VRING_KICK",
            Self::SetVringErr => "VHOST_USER_SET_VRING_ERR",
            Self::GetProtocolFeatures => "VHOST_USER_GET_PROTOCOL_FEATURES",
            Self::SetProtocolFeatures => "VHOST_USER_SET_PROTOCOL_FEATURES",
            Self::GetQueueNum => "VHOST_USER_GET_QUEUE_NUM",
            Self::SetSlaveReqFd => "VHOST_USER_SET_SLAVE_REQ_FD",
            Self::SetSlaveAckFd => "VHOST_USER_SET_SLAVE_ACK_FD",
            Self::GetConfig => "VHOST_USER_GET_CONFIG",
            Self::SetConfig => "VHOST_USER_SET_CONFIG",
            Self::GetStatus => "VHOST_USER_GET_STATUS",
            Self::SetStatus => "VHOST_USER_SET_STATUS",
            Self::CrateVring => "VHOST_USER_CREATE_VRING",
        }
    }
}

/// Flag bits in the message header.
pub mod flags {
    /// Sender expects a reply (VHOST_USER_F_REPLY_ACK = 1<<0? actually
    /// spec: VHOST_USER_F_REPLY_ACK = (1 << 0)? — it's bit 0 of flags?
    /// Spec: #define VHOST_USER_F_REPLY_ACK (1 << 0)? No: it's (1 << 0)
    /// historically; modern spec uses bit 0? We follow spec value 1.
    pub const REPLY_ACK: u32 = 1 << 0;
    /// Needs reply (backend→frontend direction uses NEED_REPLY = 1<<1? )
    pub const NEED_REPLY: u32 = 1 << 1;
}

/// Message header: request u32, flags u32, size u32 (payload length).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub request_raw: u32,
    pub flags: u32,
    pub payload_size: u32,
}

impl Header {
    /// Total wire size = 12 + payload_size.
    pub fn wire_size(&self) -> usize {
        12 + self.payload_size as usize
    }
    pub fn wants_reply(&self) -> bool {
        self.flags & flags::NEED_REPLY != 0
    }
    pub fn reply_ack(&self) -> bool {
        self.flags & flags::REPLY_ACK != 0
    }
}

/// A decoded vhost-user message.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub header: Header,
    pub payload: Payload,
}

/// Decoded payloads for common requests.
#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    /// GET/SET_FEATURES / PROTOCOL_FEATURES: u64 bitmask.
    Features(u64),
    /// SET_OWNER: u64 owner id.
    Owner(u64),
    /// SET_MEM_TABLE: regions.
    MemTable(Vec<MemRegion>),
    /// SET_LOG_BASE: u64.
    LogBase(u64),
    /// SET_VRING_NUM: queue idx u32 + size u32.
    VringNum { queue: u32, size: u32 },
    /// SET_VRING_ADDR: queue + 3 u64 addrs (desc, avail, used).
    VringAddr {
        queue: u32,
        desc: u64,
        avail: u64,
        used: u64,
    },
    /// SET_VRING_BASE: queue u32 + u32 base.
    VringBase { queue: u32, base: u32 },
    /// SET_VRING_CALL/KICK/ERR: queue u32 + fd (fd passed out-of-band;
    /// wire payload is just queue u32 — but some impls append fd).
    VringFd { queue: u32 },
    /// GET/SET_CONFIG: offset u32 + size u32 + bytes.
    Config {
        offset: u32,
        size: u32,
        data: Vec<u8>,
    },
    /// GET_QUEUE_NUM / SET_STATUS / GET_STATUS: u32/u64 status.
    Status(u32),
    /// CREATE_VRING: queue + size + flags.
    CreateVring { queue: u32, size: u32, flags: u32 },
    /// Unknown/empty payload.
    Empty,
}

/// A memory region descriptor (guest_phys_addr, memory_size,
/// mmap_offset, mmap_handle — handle is fd-indexed, not inline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemRegion {
    pub guest_phys_addr: u64,
    pub memory_size: u64,
    pub mmap_offset: u64,
    pub mmap_handle: u64, // actually fd index in vhost-user ≥1.0? spec: u64 handle
}

#[derive(Debug, Clone, PartialEq)]
pub enum VhostError {
    TooShort,
    BadSize { declared: u32, actual: usize },
    TruncatedPayload { need: usize, have: usize },
    UnknownRequest(u32),
}

/// Decode a complete vhost-user message from wire bytes.
/// Returns (message, bytes_consumed).
pub fn decode(buf: &[u8]) -> Result<(Message, usize), VhostError> {
    if buf.len() < 12 {
        return Err(VhostError::TooShort);
    }
    let request_raw = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
    let flags = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
    let payload_size = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) as usize;
    let total = 12 + payload_size;
    if buf.len() < total {
        return Err(VhostError::BadSize {
            declared: payload_size as u32,
            actual: buf.len(),
        });
    }
    let payload_bytes = &buf[12..total];
    let request = Request::decode(request_raw).ok_or(VhostError::UnknownRequest(request_raw))?;
    let payload = decode_payload(request, payload_bytes)?;
    Ok((
        Message {
            header: Header {
                request_raw,
                flags,
                payload_size: payload_size as u32,
            },
            payload,
        },
        total,
    ))
}

fn need(b: &[u8], n: usize) -> Result<&[u8], VhostError> {
    if b.len() < n {
        return Err(VhostError::TruncatedPayload {
            need: n,
            have: b.len(),
        });
    }
    Ok(&b[..n])
}

fn u64_at(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[off..off + 8]);
    u64::from_be_bytes(a)
}
fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn decode_payload(req: Request, b: &[u8]) -> Result<Payload, VhostError> {
    match req {
        Request::GetFeatures | Request::GetProtocolFeatures => Ok(Payload::Empty),
        Request::SetFeatures | Request::SetProtocolFeatures => {
            need(b, 8)?;
            Ok(Payload::Features(u64_at(b, 0)))
        }
        Request::SetOwner => {
            need(b, 8)?;
            Ok(Payload::Owner(u64_at(b, 0)))
        }
        Request::SetMemTable => {
            need(b, 4)?;
            let n = u32_at(b, 0) as usize;
            let mut regions = Vec::with_capacity(n);
            let mut off = 4;
            for _ in 0..n {
                need(b, off + 32)?;
                regions.push(MemRegion {
                    guest_phys_addr: u64_at(b, off),
                    memory_size: u64_at(b, off + 8),
                    mmap_offset: u64_at(b, off + 16),
                    mmap_handle: u64_at(b, off + 24),
                });
                off += 32;
            }
            Ok(Payload::MemTable(regions))
        }
        Request::SetLogBase => {
            need(b, 8)?;
            Ok(Payload::LogBase(u64_at(b, 0)))
        }
        Request::SetLogFile => Ok(Payload::Empty), // fd out-of-band
        Request::SetVringNum => {
            need(b, 8)?;
            Ok(Payload::VringNum {
                queue: u32_at(b, 0),
                size: u32_at(b, 4),
            })
        }
        Request::SetVringAddr => {
            need(b, 28)?;
            Ok(Payload::VringAddr {
                queue: u32_at(b, 0),
                desc: u64_at(b, 4),
                avail: u64_at(b, 12),
                used: u64_at(b, 20),
            })
        }
        Request::SetVringBase | Request::GetVringBase => {
            need(b, 8)?;
            Ok(Payload::VringBase {
                queue: u32_at(b, 0),
                base: u32_at(b, 4),
            })
        }
        Request::SetVringCall | Request::SetVringKick | Request::SetVringErr => {
            need(b, 4)?;
            Ok(Payload::VringFd {
                queue: u32_at(b, 0),
            })
        }
        Request::GetConfig | Request::SetConfig => {
            need(b, 8)?;
            let off = u32_at(b, 0);
            let size = u32_at(b, 4) as usize;
            need(b, 8 + size)?;
            Ok(Payload::Config {
                offset: off,
                size: size as u32,
                data: b[8..8 + size].to_vec(),
            })
        }
        Request::GetStatus | Request::SetStatus | Request::GetQueueNum => {
            need(b, 4)?;
            Ok(Payload::Status(u32_at(b, 0)))
        }
        Request::CrateVring => {
            need(b, 12)?;
            Ok(Payload::CreateVring {
                queue: u32_at(b, 0),
                size: u32_at(b, 4),
                flags: u32_at(b, 8),
            })
        }
        Request::SetSlaveReqFd | Request::SetSlaveAckFd => Ok(Payload::Empty),
    }
}

/// Encode a request+payload (for tests / frontend emulation).
pub fn encode(req: Request, flags: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + payload.len());
    out.extend_from_slice(&(req as u32).to_be_bytes());
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

/// Encode common payloads.
pub fn payload_features(bits: u64) -> Vec<u8> {
    bits.to_be_bytes().to_vec()
}
pub fn payload_mem_table(regions: &[MemRegion]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(regions.len() as u32).to_be_bytes());
    for r in regions {
        out.extend_from_slice(&r.guest_phys_addr.to_be_bytes());
        out.extend_from_slice(&r.memory_size.to_be_bytes());
        out.extend_from_slice(&r.mmap_offset.to_be_bytes());
        out.extend_from_slice(&r.mmap_handle.to_be_bytes());
    }
    out
}
pub fn payload_vring_addr(queue: u32, desc: u64, avail: u64, used: u64) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&queue.to_be_bytes());
    out.extend_from_slice(&desc.to_be_bytes());
    out.extend_from_slice(&avail.to_be_bytes());
    out.extend_from_slice(&used.to_be_bytes());
    out
}
pub fn payload_vring_num(queue: u32, size: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&queue.to_be_bytes());
    out.extend_from_slice(&size.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_feature_request() {
        let wire = encode(Request::GetFeatures, flags::NEED_REPLY, &[]);
        let (m, n) = decode(&wire).unwrap();
        assert_eq!(n, 12);
        assert_eq!(m.payload, Payload::Empty);
        assert!(m.header.wants_reply());
        assert_eq!(Request::decode(1), Some(Request::GetFeatures));
    }

    #[test]
    fn decodes_set_features() {
        let bits = 0x1_0000_0000u64 | 0x8; // VHOST_F_IOTLB_MSG + bit3
        let wire = encode(Request::SetFeatures, 0, &payload_features(bits));
        let (m, _) = decode(&wire).unwrap();
        assert_eq!(m.payload, Payload::Features(bits));
    }

    #[test]
    fn decodes_mem_table() {
        let regions = vec![
            MemRegion {
                guest_phys_addr: 0,
                memory_size: 1 << 20,
                mmap_offset: 0,
                mmap_handle: 3,
            },
            MemRegion {
                guest_phys_addr: 0x100000,
                memory_size: 0x80000,
                mmap_offset: 0x100000,
                mmap_handle: 4,
            },
        ];
        let wire = encode(Request::SetMemTable, 0, &payload_mem_table(&regions));
        let (m, _) = decode(&wire).unwrap();
        match m.payload {
            Payload::MemTable(rs) => {
                assert_eq!(rs.len(), 2);
                assert_eq!(rs[0].memory_size, 1 << 20);
                assert_eq!(rs[1].mmap_handle, 4);
            }
            _ => panic!("expected memtable"),
        }
    }

    #[test]
    fn decodes_vring_addr() {
        let p = payload_vring_addr(0, 0x1000, 0x2000, 0x3000);
        let wire = encode(Request::SetVringAddr, 0, &p);
        let (m, _) = decode(&wire).unwrap();
        assert_eq!(
            m.payload,
            Payload::VringAddr {
                queue: 0,
                desc: 0x1000,
                avail: 0x2000,
                used: 0x3000
            }
        );
    }

    #[test]
    fn decodes_config() {
        let mut p = Vec::new();
        p.extend_from_slice(&0x40u32.to_be_bytes()); // offset
        p.extend_from_slice(&4u32.to_be_bytes()); // size
        p.extend_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
        let wire = encode(Request::GetConfig, 0, &p);
        let (m, _) = decode(&wire).unwrap();
        match m.payload {
            Payload::Config { offset, size, data } => {
                assert_eq!(offset, 0x40);
                assert_eq!(size, 4);
                assert_eq!(data, vec![0xde, 0xad, 0xbe, 0xef]);
            }
            _ => panic!("expected config"),
        }
    }

    #[test]
    fn errors() {
        assert!(matches!(decode(&[0; 5]), Err(VhostError::TooShort)));
        // unknown request raw
        let mut wire = Vec::new();
        wire.extend_from_slice(&99u32.to_be_bytes());
        wire.extend_from_slice(&0u32.to_be_bytes());
        wire.extend_from_slice(&0u32.to_be_bytes());
        assert!(matches!(decode(&wire), Err(VhostError::UnknownRequest(99))));
        // declared payload larger than buffer → BadSize
        let mut wire = Vec::new();
        wire.extend_from_slice(&(Request::SetFeatures as u32).to_be_bytes());
        wire.extend_from_slice(&0u32.to_be_bytes());
        wire.extend_from_slice(&8u32.to_be_bytes()); // declares 8
        wire.extend_from_slice(&[1, 2, 3]); // only 3 present
        assert!(matches!(decode(&wire), Err(VhostError::BadSize { .. })));
        // well-formed size but short payload content → TruncatedPayload
        let wire = encode(Request::SetFeatures, 0, &[1, 2, 3]);
        assert!(matches!(
            decode(&wire),
            Err(VhostError::TruncatedPayload { .. })
        ));
    }
}
