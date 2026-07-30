# Hito Firmware Zcash Milestone 2

Milestone 2 is complete.

The console-based Zcash signing engine delivered in Milestone 1 has been integrated into a user-facing workflow. Zcash transactions can now be created in an Android wallet, transferred to the Hito device, reviewed and signed offline, and imported back into the wallet without direct console interaction.

The implementation includes:

- An Android wallet UI for Zcash hardware accounts.
- Integration between the Android application and the Hito signing firmware.
- Hardware-wallet setup using the account's Unified Full Viewing Key (UFVK), Unified Address, seed fingerprint, and network.
- PCZT creation, export, offline signing, and signed-PCZT import.
- Transaction review and confirmation UI on the Hito device.
- Support for Transparent, Sapling, and Orchard transaction data through the signing flow.
- User-visible progress, confirmation, cancellation, and error states.
- Regression coverage for the integrated signing flow.

The Android application is based on a fork of [Unstoppable Wallet](https://github.com/horizontalsystems/unstoppable-wallet-android). The fork adds the Zcash hardware-wallet account type and the UI required to communicate with the Hito device.

## Milestone Objectives

| Objective | Status |
| --- | --- |
| Add a user interface on top of the existing signing system | Complete |
| Make the signing workflow usable without console interaction | Complete |
| Integrate the UI with the existing signing firmware and SDK | Complete |
| Implement the full `create → export → sign offline → import` flow | Complete |
| Provide basic documentation for the UI flow | Complete |

## User Flow

### 1. Link a Zcash Hardware Account

1. Open the **Link Hardware Wallet** screen in the Android application.
2. Select the **Zcash Unified Viewing Key** in Import By section.
3. Choose the Zcazh Network (Mainnet or Testnet) and desired account index.
4. Connect to the Hito Device.
5. Import the account data exported by Hito:
   - Unified Full Viewing Key;
   - Unified Address;
   - ZIP 32 seed fingerprint;
   - Mainnet or Testnet selection.
6. Confirm that the selected network is correct.
7. Complete account creation and allow the wallet to synchronize.

The UFVK lets the Android application observe the account and prepare transactions, but it does not provide spending authority.

### 2. Create and Export a Transaction

In the Android application:

1. Open the linked hardware account.
2. Select **Send**.
3. Enter or scan the recipient address.
4. Enter the amount.
5. Review the recipient, amount, balance, and network.
6. Continue to create the transaction.

The application creates the PCZT, generates Sapling or Orchard proofs when required, removes data that the offline signer does not need, and sends the signing PCZT to Hito over BLE.

The UI displays connection and transfer progress. If the device disconnects, the transfer times out, or an acknowledgement is invalid, the operation stops and an error is shown.

### 3. Review and Sign on Hito

After receiving the PCZT, Hito validates it and opens the transaction summary.

The device displays:

- Transaction **type**;
- **Network**;
- **Recipient(s)**;
- **Amount** sent to each recipient;
- Transaction **fee**;
- **Change** returned to the Hito account;
- **Expiry height**, when available.

The transaction type is determined from the PCZT:

- **Transparent** — transparent transaction components are used.
- **Shielded** — funds remain within shielded pools.
- **Deshielding** — shielded funds are sent to a transparent recipient.

The user can select:

- **Approve** — confirm the displayed transaction and create the required signatures;
- **Cancel** — reject the transaction without signing.

Signing starts only after explicit approval. When signing is complete, the device opens the signed-PCZT export screen.

### 4. Import the Signed PCZT

Hito displays the signed PCZT as an animated QR sequence encoded as BBQr.

In the Android application:

1. Press the **Scan** button on the transaction screen.
2. Point the camera at Hito.
3. Keep the QR code inside the camera frame.
4. Wait until all BBQr frames have been collected.
5. Confirm that the signed PCZT was imported successfully.

If scanning is interrupted, the user can restart the scanner.

## Device UI

The firmware UI guides the user through the signing process with dedicated states for:

- Waiting for a transaction.
- Receiving and parsing a PCZT.
- Displaying the transaction summary.
- Confirming or rejecting the transaction.
- Signing.
- Returning the signed PCZT.
- Reporting recoverable errors.

The transaction summary distinguishes recipient outputs from wallet-owned change so that the user can verify the effective transfer before approving it.

## Android Application

The Android fork adds:

- A dedicated Zcash hardware-wallet account type.
- Hardware-account onboarding.
- Storage of public pairing data required to reconstruct the watch-only account.
- Zcash network selection.
- Unified Address derivation from the UFVK.
- Unsigned PCZT generation.
- Transfer of PCZT data to and from the Hito device.
- Import of the signed PCZT into the wallet flow.
- QR scanning support for the hardware-wallet exchange flow.

The Android application does not receive or store the hardware wallet's seed or private spending keys.

## Firmware Integration

The Milestone 2 UI is integrated with the cross-platform signing implementation developed in Milestone 1. The same core logic is shared between the desktop simulator and the Zephyr-based Hito firmware.

The integrated flow covers:

- PCZT framing and transport.
- PCZT parsing and validation.
- Transparent, Sapling, and Orchard transaction components.
- Wallet ownership and change detection.
- Transaction-summary generation.
- User approval.
- Offline signature generation.
- Signed-PCZT serialization and return.

## Validation

Validation was performed across the complete user flow:

1. Create a Zcash transaction in the Android application.
2. Export the unsigned PCZT.
3. Transfer the PCZT to the Hito device.
4. Parse and display the transaction summary.
5. Confirm and sign the transaction offline.
6. Return the signed PCZT to the Android application.
7. Import and validate the signed transaction.

Regression tests from Milestone 1 remain in place for the core signing logic, with additional validation covering the UI and transport integration.

## Result

Milestone 2 turns the Milestone 1 signing engine into a complete user-facing hardware-wallet workflow. A Zcash transaction can be created, exported, reviewed, signed offline on the Hito device, and imported back into the Android wallet without console interaction.
