//! Synthetic plugin byte builders shared by loader tests.

pub(super) fn tag(signature: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(payload.len() + 6);
    bytes.extend_from_slice(signature);
    bytes.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    bytes.extend_from_slice(payload);

    bytes
}

pub(super) fn record(signature: &[u8; 4], form_id: u32, flags: u32, payload: Vec<u8>) -> Vec<u8> {
    let mut header = flags.to_le_bytes().to_vec();
    header.extend_from_slice(&form_id.to_le_bytes());
    header.extend_from_slice(&[0u8; 4]);
    header.extend_from_slice(&2u16.to_le_bytes());
    header.extend_from_slice(&[0u8; 2]);

    let mut bytes = Vec::with_capacity(payload.len() + 24);
    bytes.extend_from_slice(signature);
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&payload);

    bytes
}

pub(super) fn group(kind: i32, label: u32, children: Vec<u8>) -> Vec<u8> {
    let size = children.len() + 24;
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(b"GRUP");
    bytes.extend_from_slice(&(size as u32).to_le_bytes());
    bytes.extend_from_slice(&label.to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 8]);
    bytes.extend_from_slice(&children);

    bytes
}

pub(super) fn header() -> Vec<u8> {
    let mut hed = 1.0f32.to_le_bytes().to_vec();
    hed.extend_from_slice(&0u32.to_le_bytes());
    hed.extend_from_slice(&0x1000u32.to_le_bytes());

    record(b"TES4", 0, 0, tag(b"HEDR", &hed))
}

pub(super) fn xclc(x: i32, y: i32) -> Vec<u8> {
    let mut data = x.to_le_bytes().to_vec();
    data.extend_from_slice(&y.to_le_bytes());

    tag(b"XCLC", &data)
}
