use ff::{Field, FromUniformBytes, PrimeField};
use pasta_curves::arithmetic::CurveExt;
use pasta_curves::group::{Group, GroupEncoding};
use pasta_curves::pallas;
use subtle::{Choice, ConstantTimeEq, CtOption};
use zeroize::Zeroize;

use crate::keys::derivation::{KeyScope, ZIP32_PURPOSE};
use crate::primitives::orchard_primitives::{commit_ivk, ivk_base_to_scalar};
use crate::primitives::redpallas::{self, SpendAuth};
use crate::spec::PrfExpand;
use crate::zip32::ChildIndex;
use crate::{Error, Result};

const ORCHARD_CKD_DOMAIN: u8 = 0x81;
const PRF_EXPAND_PERSONALIZATION: &[u8; 16] = b"Zcash_ExpandSeed";
pub const ZIP32_ORCHARD_PERSONALIZATION: &[u8; 16] = b"ZcashIP32Orchard";

pub fn derive_ask(
    seed: &[u8],
    coin_type: u32,
    account: u32,
) -> Result<redpallas::SigningKey<SpendAuth>> {
    let spending_key = OrchardSpendingKey::from_zip32_seed(seed, coin_type, account)?;
    let ask = OrchardSpendAuthorizingKey::from(&spending_key);

    Ok(ask.randomize(&pallas::Scalar::zero()))
}

pub use crate::keys::derivation::AccountId;

pub struct HardenedOnlyKey {
    sk: [u8; 32],
    chain_code: [u8; 32],
}

pub struct ExtendedSpendingKey {
    depth: u8,
    #[allow(dead_code)]
    parent_fvk_tag: [u8; 4],
    #[allow(dead_code)]
    child_index: Option<ChildIndex>,
    inner: HardenedOnlyKey,
}

impl HardenedOnlyKey {
    pub fn master(seed: &[u8]) -> Result<Self> {
        if seed.len() < 32 || seed.len() > 252 {
            return Err(Error::InvalidSeedLength);
        }

        let mut hash = libcrypt0_sys::blake2b::blake2b_512_personalized(
            ZIP32_ORCHARD_PERSONALIZATION,
            &[seed],
        );

        let mut sk = [0u8; 32];
        let mut chain_code = [0u8; 32];

        sk.copy_from_slice(&hash[..32]);
        chain_code.copy_from_slice(&hash[32..64]);
        hash.zeroize();

        Ok(Self { sk, chain_code })
    }

    pub fn from_bytes(bytes: &[u8; 64]) -> Self {
        let mut sk = [0u8; 32];
        let mut chain_code = [0u8; 32];

        sk.copy_from_slice(&bytes[..32]);
        chain_code.copy_from_slice(&bytes[32..64]);

        Self { sk, chain_code }
    }

    pub(crate) fn sk_bytes(&self) -> &[u8; 32] {
        &self.sk
    }

    pub fn derive_child(&self, index: &ChildIndex) -> Result<Self> {
        if !index.is_hardened() {
            return Err(Error::NonHardenedDerivationUnsupported);
        }

        let i = index.raw_index();

        let mut hash = libcrypt0_sys::blake2b::blake2b_512_personalized(
            PRF_EXPAND_PERSONALIZATION,
            &[
                self.chain_code.as_ref(),
                &[ORCHARD_CKD_DOMAIN],
                self.sk.as_ref(),
                &i.to_le_bytes(),
            ],
        );

        // let hash = state.finalize();
        // let bytes = hash.as_bytes();

        let mut child_sk = [0u8; 32];
        let mut child_chain_code = [0u8; 32];

        child_sk.copy_from_slice(&hash[..32]);
        child_chain_code.copy_from_slice(&hash[32..64]);
        hash.zeroize();

        let sk = OrchardSpendingKey::from_bytes(child_sk);
        if bool::from(sk.is_none()) {
            child_sk.zeroize();
            child_chain_code.zeroize();
            return Err(Error::InvalidSpendingKey);
        }

        Ok(Self {
            sk: child_sk,
            chain_code: child_chain_code,
        })
    }
}

impl ExtendedSpendingKey {
    pub fn from_path(seed: &[u8], path: &[ChildIndex]) -> Result<Self> {
        let mut xsk = Self::master(seed)?;

        for index in path {
            xsk = xsk.derive_child(index)?;
        }

        Ok(xsk)
    }

    pub fn master(seed: &[u8]) -> Result<Self> {
        if seed.len() < 32 || seed.len() > 252 {
            return Err(Error::InvalidSeedLength);
        }

        let inner = HardenedOnlyKey::master(seed)?;

        let sk = OrchardSpendingKey::from_bytes(*inner.sk_bytes());
        if bool::from(sk.is_none()) {
            return Err(Error::InvalidSpendingKey);
        }

        Ok(Self {
            depth: 0,
            parent_fvk_tag: [0; 4],
            child_index: None,
            inner,
        })
    }

    fn derive_child(&self, index: &ChildIndex) -> Result<Self> {
        let depth = self.depth.checked_add(1).ok_or(Error::MaxDerivationDepth)?;

        if !index.is_hardened() {
            return Err(Error::NonHardenedDerivationUnsupported);
        }

        let inner = self.inner.derive_child(index)?;

        let sk = OrchardSpendingKey::from_bytes(*inner.sk_bytes());
        if sk.is_none().into() {
            return Err(Error::InvalidSpendingKey);
        }

        Ok(Self {
            depth,
            // Для первого этапа можно оставить нули.
            // Это metadata, на подпись spend auth напрямую не влияет.
            parent_fvk_tag: [0; 4],
            child_index: Some(index.clone()),
            inner,
        })
    }

    pub fn sk(&self) -> OrchardSpendingKey {
        OrchardSpendingKey::from_bytes(*self.inner.sk_bytes())
            .expect("spending key was checked during derivation")
    }
}

impl Drop for HardenedOnlyKey {
    fn drop(&mut self) {
        self.sk.zeroize();
        self.chain_code.zeroize();
    }
}

fn to_scalar(mut x: [u8; 64]) -> pallas::Scalar {
    let scalar = pallas::Scalar::from_uniform_bytes(&x);
    x.zeroize();
    scalar
}

fn to_base(mut x: [u8; 64]) -> pallas::Base {
    let base = pallas::Base::from_uniform_bytes(&x);
    x.zeroize();
    base
}

pub struct OrchardSpendingKey([u8; 32]);

// pub type SpendingKey = OrchardSpendingKey;

impl Drop for OrchardSpendingKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ConstantTimeEq for OrchardSpendingKey {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.0.ct_eq(&other.0)
    }
}

impl OrchardSpendingKey {
    /// Constructs an Orchard spending key from uniformly-random bytes.
    ///
    /// Returns `None` if the bytes do not correspond to a valid Orchard spending key.
    pub fn from_bytes(sk: [u8; 32]) -> CtOption<Self> {
        let sk = OrchardSpendingKey(sk);
        // If ask = 0, discard this key. We call `derive_inner` rather than
        // `SpendAuthorizingKey::from` here because we only need to know
        // whether ask = 0; the adjustment to potentially negate ask is not
        // needed. Also, `from` would panic on ask = 0.
        let ask = OrchardSpendAuthorizingKey::derive_inner(&sk);
        // // If ivk is 0 or ⊥, discard this key.
        // let fvk = (&sk).into();
        // let external_ivk = KeyAgreementPrivateKey::derive_inner(&fvk);
        // let internal_ivk = KeyAgreementPrivateKey::derive_inner(&fvk.derive_internal());
        CtOption::new(sk, !(ask.is_zero()))
    }

    /// Returns the raw bytes of the spending key.
    pub fn to_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Derives the Orchard spending key for the given seed, coin type, and account.
    pub fn from_zip32_seed(seed: &[u8], coin_type: u32, account: u32) -> Result<Self> {
        if coin_type >= (1 << 31) {
            return Err(crate::zcash::Error::InvalidDerivationPath);
        }

        // Call zip32 logic
        let path = [
            ChildIndex::hardened(ZIP32_PURPOSE).unwrap(),
            ChildIndex::hardened(coin_type).unwrap(),
            ChildIndex::hardened(account).unwrap(),
        ];
        ExtendedSpendingKey::from_path(seed, &path).map(|esk| esk.sk())
    }

    pub fn to_full_viewing_key(&self) -> OrchardFullViewingKey {
        OrchardFullViewingKey::from(self)
    }
}

pub struct OrchardSpendAuthorizingKey(redpallas::SigningKey<SpendAuth>);

// pub type SpendAuthorizingKey = OrchardSpendAuthorizingKey;

impl OrchardSpendAuthorizingKey {
    fn derive_inner(sk: &OrchardSpendingKey) -> pallas::Scalar {
        to_scalar(PrfExpand::ORCHARD_ASK.with(&sk.0))
    }

    pub fn randomize(&self, randomizer: &pallas::Scalar) -> redpallas::SigningKey<SpendAuth> {
        self.0.randomize(randomizer)
    }
}

impl From<&OrchardSpendingKey> for OrchardSpendAuthorizingKey {
    fn from(sk: &OrchardSpendingKey) -> Self {
        let ask = Self::derive_inner(sk);
        assert!(!bool::from(ask.is_zero()));

        let candidate = Self(
            ask.to_repr()
                .try_into()
                .expect("scalar encoding is 32 bytes"),
        );
        if (<[u8; 32]>::from(OrchardSpendValidatingKey::from(&candidate).0)[31] >> 7) == 1 {
            Self(
                (-ask)
                    .to_repr()
                    .try_into()
                    .expect("scalar encoding is 32 bytes"),
            )
        } else {
            candidate
        }
    }
}

pub struct OrchardSpendValidatingKey(redpallas::VerificationKey<SpendAuth>);

// pub type SpendValidatingKey = OrchardSpendValidatingKey;

impl From<&OrchardSpendAuthorizingKey> for OrchardSpendValidatingKey {
    fn from(ask: &OrchardSpendAuthorizingKey) -> Self {
        Self((&ask.0).into())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrchardFullViewingKey {
    ak: pallas::Base,
    nk: pallas::Base,
    rivk: pallas::Scalar,
}

impl OrchardFullViewingKey {
    pub fn to_bytes(&self) -> [u8; 96] {
        let mut bytes = [0; 96];
        bytes[..32].copy_from_slice(&self.ak.to_repr());
        bytes[32..64].copy_from_slice(&self.nk.to_repr());
        bytes[64..].copy_from_slice(&self.rivk.to_repr());
        bytes
    }

    pub fn derive_internal(&self) -> Self {
        let rivk = pallas::Scalar::from_uniform_bytes(&PrfExpand::ORCHARD_RIVK_INTERNAL.with(
            &self.rivk.to_repr(),
            &self.ak.to_repr(),
            &self.nk.to_repr(),
        ));
        Self {
            ak: self.ak,
            nk: self.nk,
            rivk,
        }
    }

    pub fn incoming_viewing_key(&self, scope: KeyScope) -> Result<OrchardIncomingViewingKey> {
        let scoped = match scope {
            KeyScope::External => self.clone(),
            KeyScope::Internal => self.derive_internal(),
        };
        let ivk =
            Option::<pallas::Scalar>::from(derive_ivk(&scoped)).ok_or(Error::InvalidViewingKey)?;
        let expanded = PrfExpand::ORCHARD_DK_OVK.with(
            &scoped.rivk.to_repr(),
            &scoped.ak.to_repr(),
            &scoped.nk.to_repr(),
        );
        let mut dk = [0; 32];
        dk.copy_from_slice(&expanded[..32]);
        Ok(OrchardIncomingViewingKey { dk, ivk })
    }
}

fn derive_ivk(fvk: &OrchardFullViewingKey) -> CtOption<pallas::Scalar> {
    match Option::<pallas::Base>::from(commit_ivk(fvk.ak, fvk.nk, fvk.rivk))
        .and_then(ivk_base_to_scalar)
    {
        Some(ivk) => CtOption::new(ivk, !ivk.is_zero()),
        None => CtOption::new(pallas::Scalar::zero(), Choice::from(0)),
    }
}

impl From<&OrchardSpendingKey> for OrchardFullViewingKey {
    fn from(sk: &OrchardSpendingKey) -> Self {
        let ask = OrchardSpendAuthorizingKey::from(sk);
        let ak_bytes: [u8; 32] = (&OrchardSpendValidatingKey::from(&ask).0).into();
        let ak = Option::<pallas::Base>::from(pallas::Base::from_repr(ak_bytes))
            .expect("normalized Orchard ak is a base-field encoding");
        let nk = to_base(PrfExpand::ORCHARD_NK.with(&sk.0));
        let rivk = to_scalar(PrfExpand::ORCHARD_RIVK.with(&sk.0));
        Self { ak, nk, rivk }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrchardIncomingViewingKey {
    dk: [u8; 32],
    ivk: pallas::Scalar,
}

impl OrchardIncomingViewingKey {
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        bytes[..32].copy_from_slice(&self.dk);
        bytes[32..].copy_from_slice(&self.ivk.to_repr());
        bytes
    }

    pub fn receiver(&self, diversifier: [u8; 11]) -> Result<OrchardReceiver> {
        let hasher = pallas::Point::hash_to_curve("z.cash:Orchard-gd");
        let candidate = hasher(&diversifier);
        let g_d = if bool::from(candidate.is_identity()) {
            hasher(&[])
        } else {
            candidate
        };
        let pk_d = (g_d * self.ivk).to_bytes();
        let mut bytes = [0; 43];
        bytes[..11].copy_from_slice(&diversifier);
        bytes[11..].copy_from_slice(&pk_d);
        Ok(OrchardReceiver(bytes))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrchardReceiver([u8; 43]);

impl OrchardReceiver {
    pub const fn to_bytes(self) -> [u8; 43] {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::derivation::{KeyScope, ZCASH_MAINNET_COIN_TYPE};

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
    fn account_fvk_and_scoped_receivers_match_orchard_crate() {
        let spending_key = OrchardSpendingKey::from_zip32_seed(
            &[0; 64],
            ZCASH_MAINNET_COIN_TYPE,
            AccountId::ZERO.value(),
        )
        .unwrap();
        let fvk = spending_key.to_full_viewing_key();

        assert_eq!(
            fvk.to_bytes(),
            decode_hex("377c0599c801e4fc607706f7d0d58c723e9741725e4d6411a056290ac573ad293c4ee11d347271420e859339c8944bfea1631523a45b00f132e29eb76c53f639589501a92b1436fa4239db926a7458994ca0fd0d12722113c9dfb30e48e2553c")
        );

        let external = fvk
            .incoming_viewing_key(KeyScope::External)
            .unwrap()
            .receiver([0; 11])
            .unwrap();
        let internal = fvk
            .incoming_viewing_key(KeyScope::Internal)
            .unwrap()
            .receiver([0; 11])
            .unwrap();

        assert_eq!(
            external.to_bytes(),
            decode_hex("0000000000000000000000c346e4e5ff642f647c203e72618e5df5f85cc18bfb93e06a353f0f3f0d3487bc")
        );
        assert_eq!(
            internal.to_bytes(),
            decode_hex("000000000000000000000017c9eb5fb7a91601e5cec487c79319eab78a5dd9381ba0353778ed9c66442eb6")
        );
    }
}
