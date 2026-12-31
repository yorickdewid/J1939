//! SAE J1939-81 `no_std` Address Claiming state machine.
//!
//! Manages the 250 ms post-claim contention window, NAME-based arbitration
//! (lower 64-bit [`Name`] wins), Request-for-Address-Claimed responses,
//! automatic fallback through the arbitrary address range (`128..=247`), and
//! transition to Cannot Claim (`0xFE`) when no address is available.

use crate::{Frame, Name, PDU_ERROR, PDU_NOT_AVAILABLE, PGN, protocol};

/// SAE J1939-81 §4.5.2 contention wait period before transmitting non-network messages (250 ms).
pub const ADDRESS_CLAIM_WAIT_MS: u32 = 250;
/// First address in the SAE J1939-81 arbitrary address range.
pub const ARBITRARY_ADDRESS_MIN: u8 = 128;
/// Last address in the SAE J1939-81 arbitrary address range.
pub const ARBITRARY_ADDRESS_MAX: u8 = 247;

/// Lifecycle state of an SAE J1939-81 address claim session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AddressClaimState {
    /// Not started yet; call [`AddressClaimManager::start`] to transmit the initial claim.
    Idle,
    /// Address Claimed frame transmitted; waiting [`ADDRESS_CLAIM_WAIT_MS`] (250 ms) for contention.
    Claiming {
        /// Address currently being claimed.
        address: u8,
        /// Milliseconds elapsed since the claim frame was transmitted.
        elapsed_ms: u32,
    },
    /// Address successfully claimed and ready for normal J1939 communication.
    Claimed(u8),
    /// Could not claim any address; transmitted Cannot Claim (`SA = 0xFE`).
    CannotClaim,
}

/// Zero-allocation SAE J1939-81 Address Claiming state machine.
#[derive(Debug, Clone, Copy)]
pub struct AddressClaimManager {
    name: Name,
    preferred_address: u8,
    state: AddressClaimState,
    /// Bitmap of addresses in `128..=247` known to be occupied or previously lost (120 bits).
    used_arbitrary: [u8; 16],
}

impl AddressClaimManager {
    /// Create a new address claim manager for `name` targeting `preferred_address`.
    ///
    /// If `preferred_address` is `0xFE` (Null) or `0xFF` (Global), `start()` will either pick an
    /// arbitrary address (when `name.arbitrary_address` is `true`) or immediately emit Cannot Claim.
    #[must_use]
    pub const fn new(name: Name, preferred_address: u8) -> Self {
        Self {
            name,
            preferred_address,
            state: AddressClaimState::Idle,
            used_arbitrary: [0; 16],
        }
    }

    /// Returns this ECU's 64-bit [`Name`].
    #[inline]
    #[must_use]
    pub const fn name(&self) -> Name {
        self.name
    }

    /// Returns the current [`AddressClaimState`].
    #[inline]
    #[must_use]
    pub const fn state(&self) -> AddressClaimState {
        self.state
    }

    /// Returns the claimed source address once the 250 ms wait has elapsed.
    #[inline]
    #[must_use]
    pub const fn claimed_address(&self) -> Option<u8> {
        match self.state {
            AddressClaimState::Claimed(addr) => Some(addr),
            _ => None,
        }
    }

    /// Returns the currently held or pending source address, if any.
    #[inline]
    #[must_use]
    pub const fn current_address(&self) -> Option<u8> {
        match self.state {
            AddressClaimState::Claiming { address, .. } | AddressClaimState::Claimed(address) => {
                Some(address)
            }
            AddressClaimState::Idle | AddressClaimState::CannotClaim => None,
        }
    }

    /// Reset back to [`AddressClaimState::Idle`] and clear the observed arbitrary-address table.
    pub fn reset(&mut self) {
        self.state = AddressClaimState::Idle;
        self.used_arbitrary = [0; 16];
    }

    /// Begin claiming the preferred address (or an arbitrary address if preferred is invalid and
    /// arbitrary addressing is enabled) and return the initial Address Claimed / Cannot Claim frame.
    #[must_use]
    pub fn start(&mut self) -> Frame {
        if self.preferred_address < PDU_ERROR {
            self.mark_used(self.preferred_address);
            self.state = AddressClaimState::Claiming {
                address: self.preferred_address,
                elapsed_ms: 0,
            };
            return protocol::address_claimed(self.preferred_address, &self.name);
        }

        if let Some(addr) = self.next_arbitrary_address() {
            self.state = AddressClaimState::Claiming {
                address: addr,
                elapsed_ms: 0,
            };
            return protocol::address_claimed(addr, &self.name);
        }

        self.state = AddressClaimState::CannotClaim;
        protocol::cannot_claim_address(&self.name)
    }

    /// Advance the 250 ms address-claim contention timer by `elapsed_ms` milliseconds.
    ///
    /// Returns `true` on the transition from [`AddressClaimState::Claiming`] to
    /// [`AddressClaimState::Claimed`].
    pub fn tick(&mut self, elapsed_ms: u32) -> bool {
        if let AddressClaimState::Claiming {
            address,
            elapsed_ms: current,
        } = self.state
        {
            let next = current.saturating_add(elapsed_ms);
            if next >= ADDRESS_CLAIM_WAIT_MS {
                self.state = AddressClaimState::Claimed(address);
                return true;
            }
            self.state = AddressClaimState::Claiming {
                address,
                elapsed_ms: next,
            };
        }
        false
    }

    /// Process an incoming CAN frame (`Request` for `AddressClaimed`, or peer `AddressClaimed`).
    ///
    /// Returns `Some(frame)` when SAE J1939-81 requires transmitting a response (re-asserting our
    /// claim, claiming a new arbitrary address, or transmitting Cannot Claim).
    pub fn on_frame(&mut self, frame: &Frame) -> Option<Frame> {
        match frame.id().pgn() {
            PGN::Request => self.handle_request(frame),
            PGN::AddressClaimed => self.handle_address_claimed(frame),
            _ => None,
        }
    }

    fn handle_request(&self, frame: &Frame) -> Option<Frame> {
        let requested = protocol::try_request_from_pdu(frame.pdu()).ok()?;
        if requested != PGN::AddressClaimed {
            return None;
        }
        let da = frame.id().destination_address()?;
        match self.state {
            AddressClaimState::Idle => None,
            AddressClaimState::Claiming { address, .. } | AddressClaimState::Claimed(address) => {
                if da == PDU_NOT_AVAILABLE || da == address {
                    Some(protocol::address_claimed(address, &self.name))
                } else {
                    None
                }
            }
            AddressClaimState::CannotClaim => {
                if da == PDU_NOT_AVAILABLE {
                    Some(protocol::cannot_claim_address(&self.name))
                } else {
                    None
                }
            }
        }
    }

    fn handle_address_claimed(&mut self, frame: &Frame) -> Option<Frame> {
        let other_sa = frame.id().source_address();
        let other_name = Name::try_from_bytes(frame.pdu()).ok()?;

        // Record observed occupied addresses in the arbitrary range for smarter fallback.
        if other_sa < PDU_ERROR {
            self.mark_used(other_sa);
        }

        let our_sa = self.current_address()?;
        if other_sa != our_sa {
            return None;
        }

        // Contention on our active address: lower 64-bit NAME wins per SAE J1939-81.
        if self.name < other_name {
            return Some(protocol::address_claimed(our_sa, &self.name));
        }

        // We lost contention (or identical NAME collision): pick next arbitrary address or fail.
        if let Some(next_addr) = self.next_arbitrary_address() {
            self.state = AddressClaimState::Claiming {
                address: next_addr,
                elapsed_ms: 0,
            };
            Some(protocol::address_claimed(next_addr, &self.name))
        } else {
            self.state = AddressClaimState::CannotClaim;
            Some(protocol::cannot_claim_address(&self.name))
        }
    }

    fn mark_used(&mut self, addr: u8) {
        if (ARBITRARY_ADDRESS_MIN..=ARBITRARY_ADDRESS_MAX).contains(&addr) {
            let idx = usize::from(addr - ARBITRARY_ADDRESS_MIN);
            if let Some(slot) = self.used_arbitrary.get_mut(idx / 8) {
                *slot |= 1 << (idx % 8);
            }
        }
    }

    fn is_used(&self, addr: u8) -> bool {
        if !(ARBITRARY_ADDRESS_MIN..=ARBITRARY_ADDRESS_MAX).contains(&addr) {
            return true;
        }
        let idx = usize::from(addr - ARBITRARY_ADDRESS_MIN);
        self.used_arbitrary
            .get(idx / 8)
            .is_some_and(|&slot| (slot & (1 << (idx % 8))) != 0)
    }

    fn next_arbitrary_address(&mut self) -> Option<u8> {
        if !self.name.arbitrary_address {
            return None;
        }
        for addr in ARBITRARY_ADDRESS_MIN..=ARBITRARY_ADDRESS_MAX {
            if !self.is_used(addr) {
                self.mark_used(addr);
                return Some(addr);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NameBuilder;

    #[test]
    fn address_claim_250ms_and_request_response() {
        let name = NameBuilder::default()
            .identity_number(100)
            .manufacturer_code(42)
            .arbitrary_address(false)
            .build();
        let mut mgr = AddressClaimManager::new(name, 0x28);
        assert_eq!(mgr.state(), AddressClaimState::Idle);
        assert_eq!(mgr.claimed_address(), None);

        let claim = mgr.start();
        assert_eq!(claim.id().pgn(), PGN::AddressClaimed);
        assert_eq!(claim.id().source_address(), 0x28);
        assert_eq!(claim.pdu(), &name.to_bytes());
        assert_eq!(
            mgr.state(),
            AddressClaimState::Claiming {
                address: 0x28,
                elapsed_ms: 0
            }
        );

        // Request while claiming must still be answered
        let req = protocol::request(PDU_NOT_AVAILABLE, 0xF9, PGN::AddressClaimed);
        let resp = mgr.on_frame(&req).expect("AC response");
        assert_eq!(resp.id().source_address(), 0x28);

        assert!(!mgr.tick(249));
        assert_eq!(mgr.claimed_address(), None);
        assert!(mgr.tick(1));
        assert_eq!(mgr.claimed_address(), Some(0x28));
    }

    #[test]
    fn address_claim_contention_win_and_loss_with_arbitrary_fallback() {
        let low_name = NameBuilder::default()
            .identity_number(10)
            .arbitrary_address(true)
            .build();
        let high_name = NameBuilder::default()
            .identity_number(20)
            .arbitrary_address(true)
            .build();

        // Higher-priority ECU (lower NAME) wins and re-asserts
        let mut winner = AddressClaimManager::new(low_name, 0x28);
        let _ = winner.start();
        let challenger = protocol::address_claimed(0x28, &high_name);
        let reassert = winner.on_frame(&challenger).expect("reassert claim");
        assert_eq!(reassert.id().source_address(), 0x28);
        assert_eq!(reassert.pdu(), &low_name.to_bytes());

        // Lower-priority ECU (higher NAME) loses and falls back to 128, skipping already-observed 128
        let mut loser = AddressClaimManager::new(high_name, 0x28);
        let _ = loser.start();
        let occupied_128 = protocol::address_claimed(128, &Name::from_u64(1));
        assert!(loser.on_frame(&occupied_128).is_none());

        let stronger = protocol::address_claimed(0x28, &low_name);
        let fallback = loser.on_frame(&stronger).expect("fallback claim");
        assert_eq!(fallback.id().source_address(), 129);
        assert_eq!(
            loser.state(),
            AddressClaimState::Claiming {
                address: 129,
                elapsed_ms: 0
            }
        );
    }

    #[test]
    fn address_claim_non_arbitrary_loses_and_emits_cannot_claim() {
        let weak_name = NameBuilder::default()
            .identity_number(500)
            .arbitrary_address(false)
            .build();
        let strong_name = NameBuilder::default()
            .identity_number(1)
            .arbitrary_address(false)
            .build();

        let mut mgr = AddressClaimManager::new(weak_name, 0x28);
        let _ = mgr.start();
        assert!(mgr.tick(ADDRESS_CLAIM_WAIT_MS));
        assert_eq!(mgr.claimed_address(), Some(0x28));

        let cannot = mgr
            .on_frame(&protocol::address_claimed(0x28, &strong_name))
            .expect("Cannot Claim frame");
        assert_eq!(mgr.state(), AddressClaimState::CannotClaim);
        assert!(cannot.id().is_null_source());
        assert_eq!(cannot.pdu(), &weak_name.to_bytes());

        // Global Request for AddressClaimed while CannotClaim must still reply with Cannot Claim
        let req = protocol::request(PDU_NOT_AVAILABLE, 0xF9, PGN::AddressClaimed);
        let resp = mgr.on_frame(&req).expect("Cannot Claim reply");
        assert!(resp.id().is_null_source());

        // Specific-DA Request while CannotClaim should not be answered
        let targeted = protocol::request(0x28, 0xF9, PGN::AddressClaimed);
        assert!(mgr.on_frame(&targeted).is_none());
    }

    #[test]
    fn address_claim_invalid_preferred_and_arbitrary_pool_exhaustion() {
        let arb_name = NameBuilder::default()
            .identity_number(99)
            .arbitrary_address(true)
            .build();
        let stronger = NameBuilder::default()
            .identity_number(1)
            .arbitrary_address(true)
            .build();

        // Preferred address 0xFE (Null) falls back to 128 when arbitrary addressing is enabled
        let mut mgr = AddressClaimManager::new(arb_name, PDU_ERROR);
        let first = mgr.start();
        assert_eq!(first.id().source_address(), ARBITRARY_ADDRESS_MIN);

        // Exhaust every remaining arbitrary address (129..=247)
        for expected_next in (ARBITRARY_ADDRESS_MIN + 1)..=ARBITRARY_ADDRESS_MAX {
            let cur = mgr.current_address().expect("claiming address");
            let reply = mgr
                .on_frame(&protocol::address_claimed(cur, &stronger))
                .expect("fallback claim");
            assert_eq!(reply.id().source_address(), expected_next);
        }

        // Losing the last arbitrary address (247) transitions to CannotClaim
        let final_reply = mgr
            .on_frame(&protocol::address_claimed(ARBITRARY_ADDRESS_MAX, &stronger))
            .expect("Cannot Claim");
        assert_eq!(mgr.state(), AddressClaimState::CannotClaim);
        assert!(final_reply.id().is_null_source());

        // Reset clears observed table and allows restarting cleanly
        mgr.reset();
        assert_eq!(mgr.state(), AddressClaimState::Idle);
        assert_eq!(mgr.start().id().source_address(), ARBITRARY_ADDRESS_MIN);

        // Non-arbitrary ECU with invalid preferred address (0xFF) immediately CannotClaim
        let fixed_name = NameBuilder::default()
            .identity_number(5)
            .arbitrary_address(false)
            .build();
        let mut fixed_mgr = AddressClaimManager::new(fixed_name, PDU_NOT_AVAILABLE);
        let frame = fixed_mgr.start();
        assert_eq!(fixed_mgr.state(), AddressClaimState::CannotClaim);
        assert!(frame.id().is_null_source());
    }
}
