use core::iter;

use ff::{Field, PrimeField};
use pasta_curves::pallas;
use sinsemilla::CommitDomain;
use subtle::CtOption;

const L_ORCHARD_BASE: usize = 255;
const COMMIT_IVK_PERSONALIZATION: &str = "z.cash:Orchard-CommitIvk";

fn field_bits_le(value: pallas::Base) -> impl Iterator<Item = bool> {
    value
        .to_repr()
        .into_iter()
        .flat_map(|byte| (0..8).map(move |bit| ((byte >> bit) & 1) != 0))
        .take(L_ORCHARD_BASE)
}

pub fn commit_ivk(
    ak: pallas::Base,
    nk: pallas::Base,
    rivk: pallas::Scalar,
) -> CtOption<pallas::Base> {
    CommitDomain::new(COMMIT_IVK_PERSONALIZATION).short_commit(
        iter::empty()
            .chain(field_bits_le(ak))
            .chain(field_bits_le(nk)),
        &rivk,
    )
}

pub fn ivk_base_to_scalar(ivk: pallas::Base) -> Option<pallas::Scalar> {
    if bool::from(ivk.is_zero()) {
        return None;
    }

    Option::from(pallas::Scalar::from_repr(ivk.to_repr()))
}
