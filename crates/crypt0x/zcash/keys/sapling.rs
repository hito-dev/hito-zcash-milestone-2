use crate::spec::PrfExpand;
use crate::{
    primitives::sapling_primitives::{
        sapling_ask_to_ak, sapling_crh_ivk, sapling_nsk_to_nk,
        sapling_pkd_from_ivk_and_diversifier, validate_sapling_payment_address_parts,
    },
    zip32::{parse_zip32_path, ChildIndex, Zip32Derivation},
    Error, Result,
};
use alloc::vec::Vec;
use ff::Field;
use jubjub::Scalar;
use pasta_curves::group::GroupEncoding;
use redjubjub::{SigningKey, SpendAuth};
use zeroize::Zeroize;

use crate::keys::derivation::{KeyScope, ShieldedAccountPath};

const SAPLING_MASTER_PERSONALIZATION: &[u8; 16] = b"ZcashIP32Sapling";
const PRF_EXPAND_PERSONALIZATION: &[u8; 16] = b"Zcash_ExpandSeed";
const SAPLING_FVFP_PERSONALIZATION: &[u8; 16] = b"ZcashSaplingFVFP";
const SAPLING_INTERNAL_PERSONALIZATION: &[u8; 16] = b"Zcash_SaplingInt";

pub(crate) fn parse_sapling_ask(bytes: [u8; 32]) -> Result<SigningKey<SpendAuth>> {
    SigningKey::<SpendAuth>::try_from(bytes).map_err(|_| Error::InvalidSpendingKey)
}

pub fn derive_ask(derivation: &Zip32Derivation, seed: &[u8]) -> Result<SigningKey<SpendAuth>> {
    let path = parse_zip32_path(derivation)?;
    let spending_key = ExtendedSpendingKey::from_path(&seed, &path)?;

    spending_key.spend_authorizing_key()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiversifiableFullViewingKey {
    fvk: FullViewingKey,
    dk: [u8; 32],
}

impl ExtendedSpendingKey {
    pub fn to_diversifiable_full_viewing_key(&self) -> Result<DiversifiableFullViewingKey> {
        Ok(DiversifiableFullViewingKey {
            fvk: self.to_full_viewing_key()?,
            dk: self.dk,
        })
    }
}

impl DiversifiableFullViewingKey {
    pub fn to_bytes(&self) -> [u8; 128] {
        let mut out = [0u8; 128];

        out[..96].copy_from_slice(&self.fvk.to_bytes());
        out[96..].copy_from_slice(&self.dk);

        out
    }

    pub fn external_ivk(&self) -> Result<SaplingIvk> {
        self.incoming_viewing_key(KeyScope::External)
    }

    pub fn incoming_viewing_key(&self, scope: KeyScope) -> Result<SaplingIvk> {
        if scope == KeyScope::External {
            return self.fvk.ivk();
        }

        let i = libcrypt0_sys::blake2b::blake2b_256_personalized(
            SAPLING_INTERNAL_PERSONALIZATION,
            &[&self.fvk.to_bytes(), &self.dk],
        );
        let i_nsk = to_scalar_sapling(PrfExpand::SAPLING_ZIP32_INTERNAL_NSK.with(&i));
        let external_nk = Option::<jubjub::SubgroupPoint>::from(jubjub::SubgroupPoint::from_bytes(
            &self.fvk.vk.nk,
        ))
        .ok_or(Error::InvalidViewingKey)?;
        let internal_nk = external_nk
            + crate::primitives::sapling_primitives::PROOF_GENERATION_KEY_GENERATOR * i_nsk;

        ViewingKey {
            ak: self.fvk.vk.ak,
            nk: internal_nk.to_bytes(),
        }
        .ivk()
    }
}

pub struct ExpandedSpendingKey {
    ask: Scalar,
    nsk: Scalar,
    ovk: [u8; 32],
}

pub struct ExtendedSpendingKey {
    depth: u8,
    parent_fvk_tag: [u8; 4],
    #[allow(dead_code)]
    child_index: Option<ChildIndex>,

    expsk: ExpandedSpendingKey,
    dk: [u8; 32],
    chain_code: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewingKey {
    ak: [u8; 32],
    nk: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FullViewingKey {
    vk: ViewingKey,
    ovk: [u8; 32],
}

impl ExtendedSpendingKey {
    pub fn from_account(seed: &[u8], path: ShieldedAccountPath) -> Result<Self> {
        Self::from_path(seed, &path.child_indices()?)
    }

    pub(crate) fn spend_authorizing_key(&self) -> Result<SigningKey<SpendAuth>> {
        parse_sapling_ask(self.expsk.ask.to_bytes())
    }

    pub fn to_full_viewing_key(&self) -> Result<FullViewingKey> {
        FullViewingKey::from_expanded_spending_key(&self.expsk)
    }
}

impl FullViewingKey {
    pub fn from_expanded_spending_key(expsk: &ExpandedSpendingKey) -> Result<Self> {
        let ak = sapling_ask_to_ak(&expsk.ask)?;
        let nk = sapling_nsk_to_nk(&expsk.nsk)?;

        Ok(Self {
            vk: ViewingKey { ak, nk },
            ovk: expsk.ovk,
        })
    }

    pub fn to_bytes(&self) -> [u8; 96] {
        let mut out = [0u8; 96];
        out[0..32].copy_from_slice(&self.vk.ak);
        out[32..64].copy_from_slice(&self.vk.nk);
        out[64..96].copy_from_slice(&self.ovk);
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaplingIvk {
    bytes: [u8; 32],
}

impl ViewingKey {
    pub fn ivk(&self) -> Result<SaplingIvk> {
        let ivk = sapling_crh_ivk(&self.ak, &self.nk)?;

        if ivk.iter().all(|b| *b == 0) {
            return Err(Error::InvalidViewingKey);
        }

        Ok(SaplingIvk { bytes: ivk })
    }
}

impl FullViewingKey {
    pub fn ivk(&self) -> Result<SaplingIvk> {
        self.vk.ivk()
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Diversifier(pub [u8; 11]);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PaymentAddress {
    diversifier: [u8; 11],
    pk_d: [u8; 32],
}

impl PaymentAddress {
    pub fn from_bytes(bytes: &[u8; 43]) -> Result<Self> {
        let mut diversifier = [0u8; 11];
        let mut pk_d = [0u8; 32];

        diversifier.copy_from_slice(&bytes[..11]);
        pk_d.copy_from_slice(&bytes[11..]);

        // This must reject invalid diversifier or invalid pk_d.
        validate_sapling_payment_address_parts(&diversifier, &pk_d)?;

        Ok(Self { diversifier, pk_d })
    }

    pub fn to_bytes(&self) -> [u8; 43] {
        let mut out = [0u8; 43];
        out[..11].copy_from_slice(&self.diversifier);
        out[11..].copy_from_slice(&self.pk_d);
        out
    }
}

impl SaplingIvk {
    pub fn to_payment_address(&self, diversifier: Diversifier) -> Result<PaymentAddress> {
        let pk_d = sapling_pkd_from_ivk_and_diversifier(&self.bytes, &diversifier.0)?;

        Ok(PaymentAddress {
            diversifier: diversifier.0,
            pk_d,
        })
    }
}

impl ExtendedSpendingKey {
    pub fn owns_raw_payment_address(&self, recipient: &[u8; 43]) -> Result<bool> {
        let address = PaymentAddress::from_bytes(recipient)?;
        let fvk = self.to_full_viewing_key()?;
        let ivk = fvk.ivk()?;

        let expected = ivk.to_payment_address(Diversifier(address.diversifier))?;

        Ok(expected.to_bytes() == *recipient)
    }

    pub(crate) fn owns_raw_internal_payment_address(&self, recipient: &[u8; 43]) -> Result<bool> {
        let address = PaymentAddress::from_bytes(recipient)?;
        let expected = self.raw_payment_address(address.diversifier, true)?;

        Ok(expected == *recipient)
    }

    pub(crate) fn raw_payment_address(
        &self,
        diversifier: [u8; 11],
        internal: bool,
    ) -> Result<[u8; 43]> {
        let external_fvk = self.to_full_viewing_key()?;
        let ivk = if internal {
            self.internal_ivk(&external_fvk)?
        } else {
            external_fvk.ivk()?
        };

        Ok(ivk.to_payment_address(Diversifier(diversifier))?.to_bytes())
    }

    fn internal_ivk(&self, external_fvk: &FullViewingKey) -> Result<SaplingIvk> {
        let dfvk = DiversifiableFullViewingKey {
            fvk: external_fvk.clone(),
            dk: self.dk,
        };
        dfvk.incoming_viewing_key(KeyScope::Internal)
    }
}

impl Drop for ExpandedSpendingKey {
    fn drop(&mut self) {
        self.ask = Scalar::zero();
        self.nsk = Scalar::zero();
        self.ovk.zeroize();
    }
}

impl Drop for ExtendedSpendingKey {
    fn drop(&mut self) {
        self.dk.zeroize();
        self.chain_code.zeroize();
        self.parent_fvk_tag.zeroize();
    }
}

fn full_viewing_key_tag(fvk: &FullViewingKey) -> [u8; 4] {
    let hash = libcrypt0_sys::blake2b::blake2b_256_personalized(
        SAPLING_FVFP_PERSONALIZATION,
        &[&fvk.to_bytes()],
    );

    let mut tag = [0u8; 4];
    tag.copy_from_slice(&hash[..4]);
    tag
}

impl ExtendedSpendingKey {
    pub fn from_path(seed: &[u8], path: &[ChildIndex]) -> Result<Self> {
        let mut xsk = Self::master(seed)?;

        for index in path {
            xsk = xsk.derive_child(index.clone())?;
        }

        Ok(xsk)
    }

    pub fn master(seed: &[u8]) -> Result<Self> {
        if seed.len() < 32 || seed.len() > 252 {
            return Err(Error::InvalidSeedLength);
        }

        let mut i = libcrypt0_sys::blake2b::blake2b_512_personalized(
            SAPLING_MASTER_PERSONALIZATION,
            &[seed],
        );

        let mut sk_m = [0u8; 32];
        let mut chain_code = [0u8; 32];

        sk_m.copy_from_slice(&i[..32]);
        chain_code.copy_from_slice(&i[32..]);

        let expsk = ExpandedSpendingKey {
            ask: to_scalar_sapling(prf_expand(&sk_m, &[&[0x00]])),
            nsk: to_scalar_sapling(prf_expand(&sk_m, &[&[0x01]])),
            ovk: truncate_32(prf_expand(&sk_m, &[&[0x02]])),
        };

        let dk = truncate_32(prf_expand(&sk_m, &[&[0x10]]));
        sk_m.zeroize();
        i.zeroize();

        if bool::from(expsk.ask.is_zero()) {
            return Err(Error::InvalidSpendingKey);
        }

        // Minimal version: does not check ivk != 0.
        Ok(Self {
            depth: 0,
            parent_fvk_tag: [0; 4],
            child_index: None,
            expsk,
            dk,
            chain_code,
        })
    }

    pub fn derive_child(&self, index: ChildIndex) -> Result<Self> {
        if !index.is_hardened() {
            return Err(Error::NonHardenedDerivationUnsupported);
        }

        let depth = self.depth.checked_add(1).ok_or(Error::MaxDerivationDepth)?;

        let parent_fvk = self.to_full_viewing_key()?;
        let raw_index = index.raw_index();
        let mut encoded_parent = self.encode_extsk_parts();

        let mut i = prf_expand(
            &self.chain_code,
            &[&[0x11], &encoded_parent, &raw_index.to_le_bytes()],
        );

        let mut i_l = [0u8; 32];
        let mut i_r = [0u8; 32];

        i_l.copy_from_slice(&i[..32]);
        i_r.copy_from_slice(&i[32..]);

        let i_ask = to_scalar_sapling(prf_expand(&i_l, &[&[0x13]]));
        let i_nsk = to_scalar_sapling(prf_expand(&i_l, &[&[0x14]]));

        let ask = self.expsk.ask + i_ask;
        let nsk = self.expsk.nsk + i_nsk;

        let ovk = truncate_32(prf_expand(&i_l, &[&[0x15], &self.expsk.ovk]));

        let dk = truncate_32(prf_expand(&i_l, &[&[0x16], &self.dk]));
        encoded_parent.zeroize();
        i.zeroize();
        i_l.zeroize();

        if bool::from(ask.is_zero()) {
            i_r.zeroize();
            return Err(Error::InvalidSpendingKey);
        }

        Ok(Self {
            depth,
            parent_fvk_tag: full_viewing_key_tag(&parent_fvk),
            child_index: Some(index),
            expsk: ExpandedSpendingKey { ask, nsk, ovk },
            dk,
            chain_code: i_r,
        })
    }

    fn encode_extsk_parts(&self) -> [u8; 128] {
        let mut out = [0u8; 128];

        out[0..32].copy_from_slice(&self.expsk.ask.to_bytes());
        out[32..64].copy_from_slice(&self.expsk.nsk.to_bytes());
        out[64..96].copy_from_slice(&self.expsk.ovk);
        out[96..128].copy_from_slice(&self.dk);

        out
    }
}

fn prf_expand(key: &[u8; 32], parts: &[&[u8]]) -> [u8; 64] {
    // let mut state = Blake2bParams::new()
    //     .hash_length(64)
    //     .personal(PRF_EXPAND_PERSONALIZATION)
    //     .to_state();

    // state.update(key);

    // for part in parts {
    //     state.update(part);
    // }

    let mut inputs = Vec::with_capacity(parts.len() + 1);
    inputs.push(key.as_slice());
    inputs.extend_from_slice(parts);
    let hash =
        libcrypt0_sys::blake2b::blake2b_512_personalized(PRF_EXPAND_PERSONALIZATION, &inputs);

    // let hash = state.finalize();

    let mut out = [0u8; 64];
    out.copy_from_slice(&hash);
    out
}

fn truncate_32(mut bytes: [u8; 64]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes[..32]);
    bytes.zeroize();
    out
}

fn to_scalar_sapling(mut bytes: [u8; 64]) -> Scalar {
    let scalar = Scalar::from_bytes_wide(&bytes);
    bytes.zeroize();
    scalar
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::derivation::{AccountId, KeyScope, ZCASH_MAINNET_COIN_TYPE};

    fn decode_hex<const N: usize>(hex: &str) -> [u8; N] {
        assert_eq!(hex.len(), N * 2);
        let mut output = [0; N];
        for (index, byte) in output.iter_mut().enumerate() {
            let start = index * 2;
            *byte = u8::from_str_radix(&hex[start..start + 2], 16).unwrap();
        }
        output
    }

    #[test]
    fn account_dfvk_and_scoped_receivers_match_sapling_crypto() {
        let path = ShieldedAccountPath::new(ZCASH_MAINNET_COIN_TYPE, AccountId::ZERO).unwrap();
        let spending_key = ExtendedSpendingKey::from_account(&[0; 64], path).unwrap();
        let dfvk = spending_key.to_diversifiable_full_viewing_key().unwrap();

        assert_eq!(
            dfvk.to_bytes(),
            decode_hex("2fb546718513969e3d9fc66fc0b80e8fb92e58a2a5d18d66c71da02eea7b6f91cc5a68b10896a3b460f10b8b1213b43592904a8c8616938194888ad6daeb87b04c721eeaf39703d0ea7a789de38c24d6cf272bce8e5eb0db369a6f4b2d0ba9f989d83f784fd5d891bfa9c59a5d21bcd14330e4ec2545d01921cf13ecda143859")
        );

        let external = dfvk
            .incoming_viewing_key(KeyScope::External)
            .unwrap()
            .to_payment_address(Diversifier([0; 11]))
            .unwrap();
        let internal = dfvk
            .incoming_viewing_key(KeyScope::Internal)
            .unwrap()
            .to_payment_address(Diversifier([0; 11]))
            .unwrap();

        assert_eq!(
            external.to_bytes(),
            decode_hex("00000000000000000000006c40b3e5ed8212f4ab1bd4a97e9f974def8af05d94934f25d27dc2ba22fc04d9")
        );
        assert_eq!(
            internal.to_bytes(),
            decode_hex("0000000000000000000000f08a2d42c073ac966e37b0d176d24fb634ccb2a9baf098c584d851fae21b4d5b")
        );
    }
}
