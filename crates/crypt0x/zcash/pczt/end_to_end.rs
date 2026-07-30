#[cfg(test)]
mod tests {
    use crate::{pczt::Pczt, signer::sign_pczt};

    fn assert_has_transparent_signatures(pczt: &Pczt) {
        let count = pczt
            .transparent
            .inputs
            .iter()
            .filter(|input| !input.partial_signatures.is_empty())
            .count();

        assert!(count > 0, "signed PCZT should contain transparent signatures");
    }

    fn assert_has_sapling_signatures(pczt: &Pczt) {
        let count = pczt
            .sapling
            .spends
            .iter()
            .filter(|spend| spend.spend_auth_sig.is_some())
            .count();

        assert!(count > 0, "signed PCZT should contain Sapling spend-auth signatures");
    }

    fn assert_has_orchard_signatures(pczt: &Pczt) {
        let count = pczt
            .orchard
            .actions
            .iter()
            .filter(|action| action.spend.spend_auth_sig.is_some())
            .count();

        assert!(count > 0, "signed PCZT should contain Orchard spend-auth signatures");
    }
    #[test]
    fn test_transparent_to_orchard_e2e() {
        let payload_bytes = include_bytes!("test-data/transparent_to_orchard_unsigned.pczt");
        let seed = [0u8; 64];

        let mut pczt = Pczt::parse_and_validate(payload_bytes, &seed).unwrap();

        sign_pczt(&mut pczt, &seed).expect("signing should succeed for valid PCZT");

        let signed_bytes = pczt.serialize();

        let reparsed =
            Pczt::parse_and_validate(&signed_bytes, &seed).expect("serialized signed PCZT should parse again");
        
        assert_has_transparent_signatures(&reparsed);
    }

    #[test]
    fn test_sapling_to_orchard_e2e() {
        let payload_bytes = include_bytes!("test-data/sapling_to_orchard_unsigned.pczt");
        let seed = [0u8; 64];

        let mut pczt = Pczt::parse_and_validate(payload_bytes, &seed).unwrap();

        sign_pczt(&mut pczt, &seed).expect("signing should succeed for valid PCZT");

        let signed_bytes = pczt.serialize();

        let reparsed = Pczt::parse_and_validate(&signed_bytes, &seed).expect("serialized signed PCZT should parse again");
        assert_has_sapling_signatures(&reparsed);
    }

    #[test]
    fn test_orchard_to_orchard_e2e() {
        let payload_bytes = include_bytes!("test-data/orchard_to_orchard_unsigned.pczt");
        let seed = [0u8; 64];

        let mut pczt = Pczt::parse_and_validate(payload_bytes, &seed).unwrap();

        sign_pczt(&mut pczt, &seed).expect("signing should succeed for valid PCZT");

        let signed_bytes = pczt.serialize();

        let reparsed =
            Pczt::parse_and_validate(&signed_bytes, &seed).expect("serialized signed PCZT should parse again");
        
        assert_has_orchard_signatures(&reparsed);
    }
}