//! Bounded `no_std` actor scheduler with CPU budgets (`INV-SCHED-1`)
//! and fault isolation (`INV-FAULT-1`).

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

/// Unique actor identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorId(pub u64);

/// Execution state of an actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorState {
    Ready,
    Running,
    Blocked,
    Faulted,
}

/// Fault record routed to a supervisor (`INV-FAULT-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultInfo {
    pub actor: ActorId,
    pub vector: u8,
    pub rip: u64,
    pub err_code: u64,
}

#[derive(Debug, Clone, Copy)]
struct ActorSlot {
    id: ActorId,
    state: ActorState,
    quantum_ticks: u64,
    remaining_ticks: u64,
}

/// Bounded round-robin actor scheduler with CPU budgets and fault isolation.
pub struct Scheduler<const N: usize> {
    slots: [Option<ActorSlot>; N],
    current: Option<usize>,
    cursor: usize,
}

impl<const N: usize> Default for Scheduler<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Scheduler<N> {
    /// Creates an empty scheduler.
    pub const fn new() -> Self {
        Self {
            slots: [None; N],
            current: None,
            cursor: 0,
        }
    }

    /// Spawns a new `Ready` actor with `quantum_ticks` CPU budget.
    pub fn spawn(&mut self, id: ActorId, quantum_ticks: u64) -> Option<usize> {
        let quantum = if quantum_ticks == 0 { 1 } else { quantum_ticks };
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(ActorSlot {
                    id,
                    state: ActorState::Ready,
                    quantum_ticks: quantum,
                    remaining_ticks: quantum,
                });
                return Some(idx);
            }
        }
        None
    }

    /// Selects the next `Ready` actor in round-robin order (`INV-SCHED-1`).
    pub fn schedule_next(&mut self) -> Option<ActorId> {
        if let Some(cur_idx) = self.current
            && let Some(slot) = self.slots[cur_idx].as_mut()
            && slot.state == ActorState::Running
        {
            slot.state = ActorState::Ready;
        }
        self.current = None;

        for offset in 0..N {
            let idx = (self.cursor + offset) % N;
            if let Some(slot) = self.slots[idx].as_mut()
                && slot.state == ActorState::Ready
            {
                slot.state = ActorState::Running;
                slot.remaining_ticks = slot.quantum_ticks;
                self.current = Some(idx);
                self.cursor = (idx + 1) % N;
                return Some(slot.id);
            }
        }
        None
    }

    /// Accounts one timer tick for the currently running actor.
    /// Returns `true` if its CPU budget expired and it was preempted to `Ready`.
    pub fn on_tick(&mut self) -> bool {
        let Some(cur_idx) = self.current else {
            return false;
        };
        let Some(slot) = self.slots[cur_idx].as_mut() else {
            return false;
        };
        if slot.state != ActorState::Running {
            return false;
        }
        slot.remaining_ticks = slot.remaining_ticks.saturating_sub(1);
        if slot.remaining_ticks == 0 {
            slot.state = ActorState::Ready;
            self.current = None;
            return true;
        }
        false
    }

    /// Isolates a faulting actor (`ActorState::Faulted`) and returns `FaultInfo`
    /// for supervisor routing (`INV-FAULT-1`).
    pub fn report_fault(
        &mut self,
        actor: ActorId,
        vector: u8,
        rip: u64,
        err_code: u64,
    ) -> Option<FaultInfo> {
        for (idx, slot_opt) in self.slots.iter_mut().enumerate() {
            if let Some(slot) = slot_opt
                && slot.id == actor
            {
                slot.state = ActorState::Faulted;
                if self.current == Some(idx) {
                    self.current = None;
                }
                return Some(FaultInfo {
                    actor,
                    vector,
                    rip,
                    err_code,
                });
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_robin_budget_prevents_starvation() {
        let mut sched: Scheduler<4> = Scheduler::new();
        sched.spawn(ActorId(1), 2).unwrap();
        sched.spawn(ActorId(2), 2).unwrap();

        assert_eq!(sched.schedule_next(), Some(ActorId(1)));
        assert!(!sched.on_tick());
        assert!(sched.on_tick()); // budget expired -> preempted

        assert_eq!(sched.schedule_next(), Some(ActorId(2)));
        assert!(!sched.on_tick());
        assert!(sched.on_tick());

        assert_eq!(sched.schedule_next(), Some(ActorId(1)));
    }

    #[test]
    fn faulted_actor_is_isolated_and_not_rescheduled() {
        let mut sched: Scheduler<4> = Scheduler::new();
        sched.spawn(ActorId(10), 2).unwrap();
        sched.spawn(ActorId(20), 2).unwrap();

        assert_eq!(sched.schedule_next(), Some(ActorId(10)));
        let fault = sched
            .report_fault(ActorId(10), 14, 0x400000, 0x4)
            .expect("fault recorded");
        assert_eq!(fault.actor, ActorId(10));
        assert_eq!(fault.vector, 14);

        // Only ActorId(20) should be scheduled from now on.
        assert_eq!(sched.schedule_next(), Some(ActorId(20)));
        assert_eq!(sched.schedule_next(), Some(ActorId(20)));
    }
}
