#![no_main]

use j1939::transport::{BroadcastTransport, ConnectionManagementMessage, PeerTransport};
use j1939::{Frame, Id, PGN};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = ConnectionManagementMessage::try_from_pdu(data);

    let mut bam = BroadcastTransport::<64>::new_with_capacity(0x00, PGN::Other(0));
    let mut peer_rx = PeerTransport::<64>::new_receiver_with_capacity(0xF9, 0x00);

    let mut offset = 0usize;
    while offset + 13 <= data.len() {
        let raw_id = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);
        let len = (data[offset + 4] as usize).min(8);
        let pdu_bytes = &data[offset + 5..offset + 5 + len];
        let id = Id::new(raw_id);
        if let Ok(frame) = Frame::try_from_slice(id, pdu_bytes) {
            let _ = bam.from_frame(&frame);
            let _ = peer_rx.on_frame(&frame);
        }
        let _ = bam.tick(50);
        let _ = peer_rx.tick(50);
        offset += 13;
    }
});
