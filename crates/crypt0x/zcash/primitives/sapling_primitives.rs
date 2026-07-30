use crate::{Error, Result};
use ff::{Field, PrimeField};
use jubjub::{Fq, Scalar, SubgroupPoint};
use pasta_curves::group::{Group, GroupEncoding};
use redjubjub::{SigningKey, SpendAuth, VerificationKey};

const RANDOMNESS_BEACON_URS: &[u8; 64] =
    b"096b36a5804bfacef1691e173c366a47ff5ba84a44f26ddd7e8d9f79d5b42df0";

fn diversify_hash(d: &[u8; 11]) -> Option<jubjub::ExtendedPoint> {
    jubjub_group_hash(*b"Zcash_gd", d)
}

fn jubjub_group_hash(d: [u8; 8], m: &[u8]) -> Option<jubjub::ExtendedPoint> {
    let hash = libcrypt0_sys::blake2s::blake2s_256_personalized(&d, &[RANDOMNESS_BEACON_URS, m]);

    let ct_option = jubjub::AffinePoint::from_bytes(hash);

    if ct_option.is_some().unwrap_u8() == 1 {
        let extended_point = ct_option.unwrap().mul_by_cofactor();

        if extended_point != jubjub::ExtendedPoint::identity() {
            Some(extended_point)
        } else {
            None
        }
    } else {
        None
    }
}

pub const PROOF_GENERATION_KEY_GENERATOR: SubgroupPoint = SubgroupPoint::from_raw_unchecked(
    Fq::from_raw([
        0x3af2_dbef_b96e_2571,
        0xadf2_d038_f2fb_b820,
        0x7043_03f1_e890_6081,
        0x1457_a502_31cd_e2df,
    ]),
    Fq::from_raw([
        0x467a_f9f7_e05d_e8e7,
        0x50df_51ea_f5a1_49d2,
        0xdec9_0184_0f49_48cc,
        0x54b6_d107_18df_2a7a,
    ]),
);

pub const SPENDING_KEY_GENERATOR: SubgroupPoint = SubgroupPoint::from_raw_unchecked(
    Fq::from_raw([
        0x47bf_4692_0a95_a753,
        0xd5b9_a7d3_ef8e_2827,
        0xd418_a7ff_2675_3b6a,
        0x0926_d4f3_2059_c712,
    ]),
    Fq::from_raw([
        0x3056_32ad_aaf2_b530,
        0x6d65_674d_cedb_ddbc,
        0x53bb_37d0_c21c_fd05,
        0x57a1_019e_6de9_b675,
    ]),
);

pub fn sapling_pkd_from_ivk_and_diversifier(
    ivk: &[u8; 32],
    diversifier: &[u8; 11],
) -> Result<[u8; 32]> {
    let ivk = Option::<Scalar>::from(Scalar::from_repr(*ivk)).ok_or(Error::InvalidViewingKey)?;

    if bool::from(ivk.is_zero()) {
        return Err(Error::InvalidViewingKey);
    }

    let g_d = diversify_hash(diversifier).ok_or(Error::InvalidDiversifier)?;

    let pk_d = g_d * ivk;

    if bool::from(pk_d.is_identity()) {
        return Err(Error::InvalidSaplingRecipient);
    }

    Ok(pk_d.to_bytes())
}

pub fn validate_sapling_payment_address_parts(
    diversifier: &[u8; 11],
    pk_d: &[u8; 32],
) -> Result<()> {
    let _g_d = diversify_hash(diversifier).ok_or(Error::InvalidDiversifier)?;

    let pk_d = Option::<jubjub::SubgroupPoint>::from(jubjub::SubgroupPoint::from_bytes(pk_d))
        .ok_or(Error::InvalidSaplingRecipient)?;

    if bool::from(pk_d.is_identity()) {
        return Err(Error::InvalidSaplingRecipient);
    }

    Ok(())
}

pub fn sapling_ask_to_ak(ask: &Scalar) -> Result<[u8; 32]> {
    if bool::from(ask.is_zero()) {
        return Err(Error::InvalidSpendingKey);
    }

    let ask_bytes = ask.to_bytes();

    let signing_key =
        SigningKey::<SpendAuth>::try_from(ask_bytes).map_err(|_| Error::InvalidSpendingKey)?;

    let verification_key = VerificationKey::from(&signing_key);

    Ok(<[u8; 32]>::from(verification_key))
}

pub fn sapling_nsk_to_nk(nsk: &Scalar) -> Result<[u8; 32]> {
    let nk = PROOF_GENERATION_KEY_GENERATOR * nsk;
    Ok(nk.to_bytes())
}

pub fn sapling_crh_ivk(ak: &[u8; 32], nk: &[u8; 32]) -> Result<[u8; 32]> {
    let mut ivk = libcrypt0_sys::blake2s::blake2s_256_personalized(b"Zcashivk", &[ak, nk]);

    ivk[31] &= 0b0000_0111;

    Ok(ivk)
}
