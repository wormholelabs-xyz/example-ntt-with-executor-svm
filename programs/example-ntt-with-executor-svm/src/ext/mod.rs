// https://github.com/wormholelabs-xyz/example-messaging-executor?tab=readme-ov-file#ntt-v1-request
const REQ_NTT_V1: &[u8; 4] = b"ERN1";

pub fn make_ntt_v1_request(
    source_chain: u16,
    source_manager: &[u8; 32],
    message_id: &[u8; 32],
) -> Vec<u8> {
    let mut out = Vec::with_capacity({
        4 // type
        + 2 // source chain
        + 32 // source_manager
        + 32 // message_id
    });
    out.extend_from_slice(REQ_NTT_V1);
    out.extend_from_slice(&source_chain.to_be_bytes());
    out.extend_from_slice(source_manager);
    out.extend_from_slice(message_id);
    out
}
