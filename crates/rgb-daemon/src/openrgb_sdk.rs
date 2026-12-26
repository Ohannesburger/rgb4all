use rgb_core::{DeviceKind, DeviceSnapshot, RgbColor, RgbEngine};
use std::sync::{Arc, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

const ORGB_MAGIC: &[u8; 4] = b"ORGB";
const ORGB_BIND: &str = "127.0.0.1:6742";
const MAX_PACKET_LEN: usize = 1_048_576;

const PKT_REQUEST_CONTROLLER_COUNT: u32 = 0;
const PKT_REQUEST_CONTROLLER_DATA: u32 = 1;
const PKT_REQUEST_PROTOCOL_VERSION: u32 = 40;
const PKT_SET_CLIENT_NAME: u32 = 50;
const PKT_UPDATE_LEDS: u32 = 1050;
const PKT_UPDATE_ZONE_LEDS: u32 = 1051;
const PKT_UPDATE_SINGLE_LED: u32 = 1052;
const PKT_SET_CUSTOM_MODE: u32 = 1100;
const PKT_UPDATE_MODE: u32 = 1101;

pub struct OpenRgbSdkManager {
    clients: Arc<RwLock<Vec<String>>>,
    shutdown: Arc<Notify>,
    running: Arc<RwLock<bool>>,
}

impl OpenRgbSdkManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            clients: Arc::new(RwLock::new(Vec::new())),
            shutdown: Arc::new(Notify::new()),
            running: Arc::new(RwLock::new(false)),
        })
    }

    pub fn connected_clients(&self) -> Vec<String> {
        self.clients.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn sync(self: &Arc<Self>, engine: &Arc<RgbEngine>) {
        let want = engine.openrgb_sdk_enabled();
        let mut running = self.running.write().unwrap_or_else(|e| e.into_inner());
        if want && !*running {
            *running = true;
            let mgr = Arc::clone(self);
            let eng = Arc::clone(engine);
            tokio::spawn(async move {
                mgr.run_server(eng).await;
            });
        } else if !want && *running {
            *running = false;
            self.shutdown.notify_waiters();
            self.clients.write().unwrap_or_else(|e| e.into_inner()).clear();
        }
    }

    async fn run_server(self: Arc<Self>, engine: Arc<RgbEngine>) {
        let listener = match TcpListener::bind(ORGB_BIND).await {
            Ok(l) => l,
            Err(e) => {
                tracing::warn!("OpenRGB SDK server failed to bind {ORGB_BIND}: {e}");
                *self.running.write().unwrap_or_else(|e| e.into_inner()) = false;
                return;
            }
        };
        tracing::info!("OpenRGB SDK server listening on tcp://{ORGB_BIND}");

        loop {
            tokio::select! {
                _ = self.shutdown.notified() => {
                    tracing::info!("OpenRGB SDK server stopped");
                    break;
                }
                accepted = listener.accept() => {
                    match accepted {
                        Ok((stream, addr)) => {
                            let eng = Arc::clone(&engine);
                            let clients = Arc::clone(&self.clients);
                            let shutdown = Arc::clone(&self.shutdown);
                            tokio::spawn(async move {
                                handle_client(stream, addr.to_string(), eng, clients, shutdown).await;
                            });
                        }
                        Err(e) => {
                            tracing::debug!("OpenRGB SDK accept error: {e}");
                        }
                    }
                }
            }
        }
        *self.running.write().unwrap_or_else(|e| e.into_inner()) = false;
    }
}

async fn handle_client(
    mut stream: TcpStream,
    peer_addr: String,
    engine: Arc<RgbEngine>,
    clients: Arc<RwLock<Vec<String>>>,
    shutdown: Arc<Notify>,
) {
    let mut client_name = peer_addr;
    let mut proto_ver: u32 = 0;

    let mut header = [0u8; 16];
    loop {
        let read_res = tokio::select! {
            _ = shutdown.notified() => break,
            r = stream.read_exact(&mut header) => r,
        };
        if read_res.is_err() {
            break;
        }
        let Some((dev_idx, pkt_id, data_len)) = decode_header(&header) else {
            break;
        };
        if data_len > MAX_PACKET_LEN {
            break;
        }
        let mut payload = vec![0u8; data_len];
        if data_len > 0 && stream.read_exact(&mut payload).await.is_err() {
            break;
        }

        match pkt_id {
            PKT_REQUEST_PROTOCOL_VERSION => {
                let req_ver = if payload.len() >= 4 {
                    u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]])
                } else {
                    0
                };
                proto_ver = req_ver.min(4);
                let reply = proto_ver.to_le_bytes();
                if write_packet(&mut stream, 0, PKT_REQUEST_PROTOCOL_VERSION, &reply)
                    .await
                    .is_err()
                {
                    break;
                }
            }
            PKT_SET_CLIENT_NAME => {
                let name = String::from_utf8_lossy(&payload)
                    .trim_end_matches('\0')
                    .trim()
                    .to_string();
                if !name.is_empty() {
                    remove_client_name(&clients, &client_name);
                    client_name = name;
                    let mut g = clients.write().unwrap_or_else(|e| e.into_inner());
                    if !g.contains(&client_name) {
                        g.push(client_name.clone());
                    }
                }
            }
            PKT_REQUEST_CONTROLLER_COUNT => {
                let count = rgb_snapshots(&engine).len() as u32;
                if write_packet(&mut stream, 0, PKT_REQUEST_CONTROLLER_COUNT, &count.to_le_bytes())
                    .await
                    .is_err()
                {
                    break;
                }
            }
            PKT_REQUEST_CONTROLLER_DATA => {
                let snaps = rgb_snapshots(&engine);
                if let Some(snap) = snaps.get(dev_idx as usize) {
                    let body = encode_controller_data(snap, proto_ver);
                    if write_packet(&mut stream, dev_idx, PKT_REQUEST_CONTROLLER_DATA, &body)
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
            PKT_UPDATE_LEDS => {
                if let Some(color) = extract_update_leds_color(&payload) {
                    let snaps = rgb_snapshots(&engine);
                    if let Some(snap) = snaps.get(dev_idx as usize) {
                        engine.set_device_direct_color(&snap.info.id, color);
                    }
                }
            }
            PKT_UPDATE_ZONE_LEDS => {
                // zone_idx (u32) + data_size (u32) + count (u16) + colors...
                if payload.len() >= 14 {
                    let color = RgbColor::new(payload[10], payload[11], payload[12]);
                    let snaps = rgb_snapshots(&engine);
                    if let Some(snap) = snaps.get(dev_idx as usize) {
                        engine.set_device_direct_color(&snap.info.id, color);
                    }
                }
            }
            PKT_UPDATE_SINGLE_LED => {
                // led_idx (i32) + R,G,B,0
                if payload.len() >= 8 {
                    let color = RgbColor::new(payload[4], payload[5], payload[6]);
                    let snaps = rgb_snapshots(&engine);
                    if let Some(snap) = snaps.get(dev_idx as usize) {
                        engine.set_device_direct_color(&snap.info.id, color);
                    }
                }
            }
            PKT_SET_CUSTOM_MODE | PKT_UPDATE_MODE => {
                // Acknowledge silently; rgb4all keeps Direct mode active.
            }
            _ => {}
        }
    }

    remove_client_name(&clients, &client_name);
}

fn remove_client_name(clients: &Arc<RwLock<Vec<String>>>, name: &str) {
    let mut g = clients.write().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = g.iter().position(|n| n == name) {
        g.remove(pos);
    }
}

fn rgb_snapshots(engine: &RgbEngine) -> Vec<DeviceSnapshot> {
    engine
        .snapshots()
        .into_iter()
        .filter(|d| !d.info.zones.is_empty())
        .collect()
}

pub fn decode_header(header: &[u8; 16]) -> Option<(u32, u32, usize)> {
    if &header[0..4] != ORGB_MAGIC {
        return None;
    }
    let dev_idx = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    let pkt_id = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
    let data_len = u32::from_le_bytes([header[12], header[13], header[14], header[15]]) as usize;
    Some((dev_idx, pkt_id, data_len))
}

pub fn encode_header(dev_idx: u32, pkt_id: u32, data_len: usize) -> [u8; 16] {
    let mut hdr = [0u8; 16];
    hdr[0..4].copy_from_slice(ORGB_MAGIC);
    hdr[4..8].copy_from_slice(&dev_idx.to_le_bytes());
    hdr[8..12].copy_from_slice(&pkt_id.to_le_bytes());
    hdr[12..16].copy_from_slice(&(data_len as u32).to_le_bytes());
    hdr
}

async fn write_packet(
    stream: &mut TcpStream,
    dev_idx: u32,
    pkt_id: u32,
    payload: &[u8],
) -> std::io::Result<()> {
    let hdr = encode_header(dev_idx, pkt_id, payload.len());
    stream.write_all(&hdr).await?;
    if !payload.is_empty() {
        stream.write_all(payload).await?;
    }
    Ok(())
}

pub fn extract_update_leds_color(payload: &[u8]) -> Option<RgbColor> {
    // OpenRGB UPDATE_LEDS: data_size (u32) + num_colors (u16) + [R,G,B,0]...
    if payload.len() < 10 {
        return None;
    }
    let num = u16::from_le_bytes([payload[4], payload[5]]);
    if num == 0 {
        return None;
    }
    Some(RgbColor::new(payload[6], payload[7], payload[8]))
}

fn push_str(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = (bytes.len() + 1) as u16;
    buf.extend_from_slice(&len.to_le_bytes());
    buf.extend_from_slice(bytes);
    buf.push(0);
}

fn map_device_type(kind: DeviceKind) -> i32 {
    match kind {
        DeviceKind::Motherboard => 0,
        DeviceKind::Memory => 1,
        DeviceKind::Gpu => 2,
        DeviceKind::Cooler => 3,
        DeviceKind::Keyboard => 5,
        DeviceKind::Mouse => 6,
        DeviceKind::Headset => 8,
        DeviceKind::Gamepad => 11,
        DeviceKind::Other => 13,
    }
}

fn encode_controller_data(snap: &DeviceSnapshot, proto_ver: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(256);
    body.extend_from_slice(&map_device_type(snap.info.kind).to_le_bytes());
    push_str(&mut body, &snap.info.name);
    if proto_ver >= 1 {
        push_str(&mut body, &format!("{:?}", snap.info.brand));
    }
    push_str(&mut body, "rgb4all OpenRGB SDK Bridge");
    push_str(&mut body, env!("CARGO_PKG_VERSION"));
    push_str(&mut body, &snap.info.id);
    push_str(&mut body, "rgb4all-local");

    // Modes: 2 modes ("Direct", "Static")
    let num_modes: u16 = 2;
    body.extend_from_slice(&num_modes.to_le_bytes());
    let active_mode: i32 = 0;
    body.extend_from_slice(&active_mode.to_le_bytes());

    for mode_name in ["Direct", "Static"] {
        push_str(&mut body, mode_name);
        body.extend_from_slice(&0i32.to_le_bytes()); // mode_value
        body.extend_from_slice(&0x20u32.to_le_bytes()); // MODE_FLAG_HAS_PER_LED_COLOR
        body.extend_from_slice(&0u32.to_le_bytes()); // speed_min
        body.extend_from_slice(&0u32.to_le_bytes()); // speed_max
        if proto_ver >= 3 {
            body.extend_from_slice(&0u32.to_le_bytes()); // brightness_min
            body.extend_from_slice(&100u32.to_le_bytes()); // brightness_max
        }
        body.extend_from_slice(&0u32.to_le_bytes()); // colors_min
        body.extend_from_slice(&0u32.to_le_bytes()); // colors_max
        body.extend_from_slice(&0u32.to_le_bytes()); // speed
        if proto_ver >= 3 {
            body.extend_from_slice(&(snap.state.brightness as u32).to_le_bytes()); // brightness
        }
        body.extend_from_slice(&0u32.to_le_bytes()); // direction
        body.extend_from_slice(&1u32.to_le_bytes()); // color_mode = PER_LED
        body.extend_from_slice(&0u16.to_le_bytes()); // num_colors
    }

    // Zones
    let total_leds: usize = snap.info.zones.iter().map(|z| z.led_count.max(1)).sum();
    body.extend_from_slice(&(snap.info.zones.len() as u16).to_le_bytes());
    for z in &snap.info.zones {
        let count = z.led_count.max(1) as u32;
        push_str(&mut body, &z.name);
        body.extend_from_slice(&1i32.to_le_bytes()); // ZONE_TYPE_LINEAR
        body.extend_from_slice(&count.to_le_bytes()); // leds_min
        body.extend_from_slice(&count.to_le_bytes()); // leds_max
        body.extend_from_slice(&count.to_le_bytes()); // leds_count
        body.extend_from_slice(&0u16.to_le_bytes()); // matrix_len
    }

    // LEDs
    body.extend_from_slice(&(total_leds as u16).to_le_bytes());
    for z in &snap.info.zones {
        let count = z.led_count.max(1);
        for i in 0..count {
            push_str(&mut body, &format!("{} #{}", z.name, i + 1));
            body.extend_from_slice(&0u32.to_le_bytes());
        }
    }

    // Colors
    body.extend_from_slice(&(total_leds as u16).to_le_bytes());
    let c = snap.current_color;
    for _ in 0..total_leds {
        body.extend_from_slice(&[c.r, c.g, c.b, 0]);
    }

    // Prepend data_size (u32 including itself)
    let total_size = (body.len() + 4) as u32;
    let mut out = Vec::with_capacity(total_size as usize);
    out.extend_from_slice(&total_size.to_le_bytes());
    out.extend_from_slice(&body);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_roundtrip_and_magic_check() {
        let hdr = encode_header(3, PKT_REQUEST_CONTROLLER_DATA, 128);
        assert_eq!(decode_header(&hdr), Some((3, PKT_REQUEST_CONTROLLER_DATA, 128)));
        let bad = [0u8; 16];
        assert_eq!(decode_header(&bad), None);
    }

    #[test]
    fn extracts_update_leds_color() {
        let mut payload = Vec::new();
        payload.extend_from_slice(&10u32.to_le_bytes());
        payload.extend_from_slice(&1u16.to_le_bytes());
        payload.extend_from_slice(&[0xFF, 0x40, 0x10, 0x00]);
        assert_eq!(
            extract_update_leds_color(&payload),
            Some(RgbColor::new(0xFF, 0x40, 0x10))
        );
    }
}
