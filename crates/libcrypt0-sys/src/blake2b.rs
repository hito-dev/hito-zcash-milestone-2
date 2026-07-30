use blake2b_simd::Params;

pub fn blake2b_256_personalized(
    personal: &[u8; 16],
    chunks: &[&[u8]],
) -> [u8; 32] {
    let mut state = Params::new()
        .hash_length(32)
        .personal(personal)
        .to_state();

    for chunk in chunks {
        state.update(chunk);
    }

    let hash = state.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(hash.as_bytes());
    out
}

pub fn blake2b_512_personalized(
    personal: &[u8; 16],
    chunks: &[&[u8]],
) -> [u8; 64] {
    let mut state = Params::new()
        .hash_length(64)
        .personal(personal)
        .to_state();

    for chunk in chunks {
        state.update(chunk);
    }

    let hash = state.finalize();

    let mut out = [0u8; 64];
    out.copy_from_slice(hash.as_bytes());
    out
}