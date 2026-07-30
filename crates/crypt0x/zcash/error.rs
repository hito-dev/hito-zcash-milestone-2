use core::fmt;

pub type Result<T> = core::result::Result<T, Error>;

extern crate libcrypt0_sys;
use alloc::format;
use libcrypt0_sys::Crypt0Error;

#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum Error {
    EndOfInput {
        needed: usize,
        remaining: usize,
    },
    TrailingData {
        remaining: usize,
    },
    ExpectedPcztFormat,
    UnsupportedPcztVersion(u32),
    InvalidPcztEncoding,
    NonCanonicalCompactSize,
    CompactSizeOverflow,
    LengthOverflow,
    InvalidDiversifier,
    InvalidSaplingRecipient,
    Invalid(&'static str),
    InvalidCoinType(u32),
    InvalidViewingKey,
    Unsupported(&'static str),
    Missing(&'static str),
    InvalidDerivationPath,
    InvalidAccountId(u32),
    InvalidSeedLength,
    InvalidSpendingKey,
    MaxDerivationDepth,
    NonHardenedDerivationUnsupported,
    FailedDerivation,
    InvalidChildIndex(u32),
    UnsupportedTransactionVersion(u32),
    UnsupportedSighashType(u8),
    TransparentInputIndexOutOfBounds {
        index: usize,
        input_count: usize,
    },
    SaplingSpendIndexOutOfBounds {
        index: usize,
        spend_count: usize,
    },
    OrchardActionIndexOutOfBounds {
        index: usize,
        action_count: usize,
    },
    MissingTransparentDerivation,
    AmountOutOfRange(u64),
    ValueSumOutOfRange {
        pool: &'static str,
        value: i128,
    },
    InvalidCiphertextLength {
        pool: &'static str,
        field: &'static str,
        expected: usize,
        actual: usize,
    },
    InvalidTransparentBundle,
    InvalidTransparentOwnership,
    InvalidOrchardRecipient,
    TransparentSignatureInvalid,
    MissingSaplingDerivation,
    MissingSaplingRecipient,
    MissingOrchardRecipient,
    MissingSaplingRandomizer,
    MissingSaplingRk,
    InvalidSaplingOwnership,
    MissingOrchardDerivation,
    MissingOrchardRandomizer,
    InvalidOrchardOwnership,
    InvalidSeedFingerprint,
    InvalidOrchardUserAddress,
    UnsupportedShieldedOwnershipValidation,
    AmbiguousTransparentOwnership,
    OrchardRecipientMismatch,
    InvalidUnifiedAddress,
    UnifiedFullViewingKeyNeedsShieldedComponent,
    AmountOverflow,
    Libcrypt0Error(Crypt0Error),
}

// impl fmt::Display for Error {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             Error::EndOfInput { needed, remaining } => {
//                 write!(
//                     f,
//                     "Unexpected End Of Input: Needed {needed}, Remaining {remaining}"
//                 )
//             }
//             Error::InvalidOrchardUserAddress => f.write_str("Invalid Orchard User Address"),
//             Error::OrchardRecipientMismatch => {
//                 f.write_str("Orchard Recipient Does Not Match User Address")
//             }
//             Error::TrailingData { remaining } => write!(f, "Trailing Data: {remaining} Bytes"),
//             Error::ExpectedPcztFormat => f.write_str("Input Is Not a PCZT"),
//             Error::UnsupportedPcztVersion(version) => {
//                 write!(f, "Unsupported PCZT Version: {version}")
//             }
//             Error::AmountOverflow => f.write_str("Amount Overflow"),
//             Error::InvalidCoinType(coin_type) => {
//                 write!(f, "Invalid Coin Type: {coin_type}")
//             }
//             Error::InvalidUnifiedAddress => f.write_str("Invalid Unified Address"),
//             Error::UnifiedFullViewingKeyNeedsShieldedComponent => {
//                 f.write_str("Unified Full Viewing Key Needs A Shielded Component")
//             }
//             Error::InvalidOrchardRecipient => f.write_str("Invalid Orchard Recipient"),
//             Error::MissingOrchardRecipient => f.write_str("Missing Orchard Recipient"),
//             Error::InvalidPcztEncoding => f.write_str("Invalid PCZT Encoding"),
//             Error::NonCanonicalCompactSize => f.write_str("Non-Canonical CompactSize Encoding"),
//             Error::CompactSizeOverflow => f.write_str("CompactSize Value Is Too Large"),
//             Error::LengthOverflow => f.write_str("Length Value Does Not Fit This Platform"),
//             Error::Invalid(message) => f.write_str(message),
//             Error::Unsupported(message) => f.write_str(message),
//             Error::Missing(message) => f.write_str(message),
//             Error::InvalidDerivationPath => f.write_str("Invalid Derivation Path"),
//             Error::InvalidAccountId(id) => write!(f, "Invalid Account ID: {id}"),
//             Error::InvalidSeedLength => f.write_str("Invalid Seed Length"),
//             Error::InvalidSpendingKey => f.write_str("Invalid Spending Key"),
//             Error::InvalidViewingKey => f.write_str("Invalid Viewing Key"),
//             Error::MaxDerivationDepth => f.write_str("Maximum Derivation Depth Exceeded"),
//             Error::NonHardenedDerivationUnsupported => {
//                 f.write_str("Non-Hardened Derivation Is Not Supported")
//             }
//             Error::MissingSaplingRecipient => f.write_str("Missing Sapling Recipient"),
//             Error::FailedDerivation => f.write_str("Key Derivation Failed"),
//             Error::InvalidDiversifier => f.write_str("Invalid Diversifier"),
//             Error::InvalidSaplingRecipient => f.write_str("Invalid Sapling Recipient"),
//             Error::InvalidChildIndex(index) => {
//                 write!(f, "Invalid Child Index: {index}")
//             }
//             Error::UnsupportedTransactionVersion(version) => {
//                 write!(f, "Unsupported Transaction Version: {version}")
//             }
//             Error::UnsupportedSighashType(sighash_type) => {
//                 write!(f, "Unsupported Sighash Type: {sighash_type:#04x}")
//             }
//             Error::TransparentInputIndexOutOfBounds { index, input_count } => write!(
//                 f,
//                 "Transparent Input Index {index} Is Out Of Bounds For {input_count} Inputs"
//             ),
//             Error::SaplingSpendIndexOutOfBounds { index, spend_count } => write!(
//                 f,
//                 "Sapling Spend Index {index} Is Out Of Bounds For {spend_count} Spends"
//             ),
//             Error::OrchardActionIndexOutOfBounds {
//                 index,
//                 action_count,
//             } => write!(
//                 f,
//                 "Orchard Action Index {index} Is Out Of Bounds For {action_count} Actions"
//             ),
//             Error::MissingTransparentDerivation => {
//                 f.write_str("Missing Transparent BIP32 Derivation")
//             }
//             Error::AmountOutOfRange(value) => {
//                 write!(f, "Amount Is Outside The Supported Range: {value}")
//             }
//             Error::ValueSumOutOfRange { pool, value } => {
//                 write!(
//                     f,
//                     "{pool} Value Sum Is Outside The Supported Range: {value}"
//                 )
//             }
//             Error::InvalidCiphertextLength {
//                 pool,
//                 field,
//                 expected,
//                 actual,
//             } => write!(
//                 f,
//                 "Invalid {pool} {field} Length: Expected {expected}, Got {actual}"
//             ),
//             Error::InvalidTransparentBundle => f.write_str("Invalid Transparent Bundle In PCZT"),
//             Error::InvalidTransparentOwnership => f.write_str("Invalid Transparent Ownership"),
//             Error::TransparentSignatureInvalid => f.write_str("Invalid Transparent Signature"),
//             Error::MissingSaplingDerivation => f.write_str("Missing Sapling Derivation"),
//             Error::MissingSaplingRandomizer => f.write_str("Missing Sapling Randomizer"),
//             Error::MissingSaplingRk => f.write_str("Missing Sapling Rk"),
//             Error::InvalidSaplingOwnership => f.write_str("Invalid Sapling Ownership"),
//             Error::MissingOrchardDerivation => f.write_str("Missing Orchard Derivation"),
//             Error::MissingOrchardRandomizer => f.write_str("Missing Orchard Randomizer"),
//             Error::InvalidOrchardOwnership => f.write_str("Invalid Orchard Ownership"),
//             Error::InvalidSeedFingerprint => f.write_str("Invalid Seed Fingerprint"),
//             Error::AmbiguousTransparentOwnership => f.write_str("Ambiguous Transparent Ownership"),
//             Error::UnsupportedShieldedOwnershipValidation => {
//                 f.write_str("Unsupported Shielded Ownership Validation")
//             }
//             Error::Libcrypt0Error(e) => f.write_str(&format!("{}", e)),
//         }
//     }
// }
