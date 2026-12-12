//! Capability-scoped AI Intent Protocol (`INV-AI-1`, `INV-ADAPT-1`).

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

pub mod apps;
pub mod experience;
pub mod spatial;

use certivva_cap::{CapHandle, CapTable};

/// Kind of intent proposed by an optional AI assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentKind {
    QueryObject,
    OpenWorkspaceView,
    ModifySecurityPolicy,
}

/// Provenance of an AI intent (`Gate 7`: `UntrustedContent` can never be auto-approved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionProvenance {
    User,
    UntrustedContent,
}

/// Intent request bound to an explicit capability handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntentRequest {
    pub kind: IntentKind,
    pub target_cap: CapHandle,
    pub human_confirmed: bool,
    pub provenance: InstructionProvenance,
    pub expires_at: u64,
}

/// Errors returned by `IntentGate::validate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentError {
    CapabilityDenied,
    HumanConfirmationRequired,
    UntrustedProvenance,
    Expired,
}

/// Validates AI intents against capability bounds (`INV-AI-1`) and human-confirmation rules (`INV-ADAPT-1`).
pub struct IntentGate;

impl IntentGate {
    /// Validates `req` against `caps` at timestamp `now`.
    pub fn validate<const N: usize>(
        caps: &CapTable<N>,
        req: &IntentRequest,
        now: u64,
    ) -> Result<(), IntentError> {
        if now >= req.expires_at {
            return Err(IntentError::Expired);
        }
        if req.provenance == InstructionProvenance::UntrustedContent && !req.human_confirmed {
            return Err(IntentError::UntrustedProvenance);
        }
        if caps.lookup(req.target_cap).is_none() {
            return Err(IntentError::CapabilityDenied);
        }
        if req.kind == IntentKind::ModifySecurityPolicy && !req.human_confirmed {
            return Err(IntentError::HumanConfirmationRequired);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use certivva_cap::{ObjectKind, ObjectRef, Rights};

    #[test]
    fn valid_scoped_intent_succeeds() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let req = IntentRequest {
            kind: IntentKind::QueryObject,
            target_cap: cap,
            human_confirmed: false,
            provenance: InstructionProvenance::User,
            expires_at: 100,
        };
        assert_eq!(IntentGate::validate(&caps, &req, 10), Ok(()));
    }

    #[test]
    fn unconfirmed_security_change_rejected() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 2,
                    kind: ObjectKind::Endpoint,
                },
                Rights::ALL,
                0,
            )
            .unwrap();
        let req = IntentRequest {
            kind: IntentKind::ModifySecurityPolicy,
            target_cap: cap,
            human_confirmed: false,
            provenance: InstructionProvenance::User,
            expires_at: 100,
        };
        assert_eq!(
            IntentGate::validate(&caps, &req, 10),
            Err(IntentError::HumanConfirmationRequired)
        );
    }

    #[test]
    fn revoked_cap_intent_denied() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 3,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        assert!(caps.revoke(cap));
        let req = IntentRequest {
            kind: IntentKind::OpenWorkspaceView,
            target_cap: cap,
            human_confirmed: true,
            provenance: InstructionProvenance::User,
            expires_at: 100,
        };
        assert_eq!(
            IntentGate::validate(&caps, &req, 10),
            Err(IntentError::CapabilityDenied)
        );
    }

    #[test]
    fn untrusted_content_prompt_injection_rejected() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 4,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let req = IntentRequest {
            kind: IntentKind::QueryObject,
            target_cap: cap,
            human_confirmed: false,
            provenance: InstructionProvenance::UntrustedContent,
            expires_at: 100,
        };
        assert_eq!(
            IntentGate::validate(&caps, &req, 10),
            Err(IntentError::UntrustedProvenance)
        );
    }

    #[test]
    fn expired_intent_rejected() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 5,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let req = IntentRequest {
            kind: IntentKind::QueryObject,
            target_cap: cap,
            human_confirmed: true,
            provenance: InstructionProvenance::User,
            expires_at: 50,
        };
        assert_eq!(
            IntentGate::validate(&caps, &req, 50),
            Err(IntentError::Expired)
        );
    }
}
