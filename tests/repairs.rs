use ternary_dockyard::*;
use Ternary::{Positive as P, Zero as Z};

#[test]
fn register_never_overwrites_an_agent() {
    let mut y = Dockyard::new();
    y.register_agent(Agent::new(1, vec![P]));
    DryDock::dock(&mut y, 1, 0).unwrap();
    let id = y.register(vec![Z]);
    assert_ne!(id, 1);
    assert_eq!(y.get_agent(1).unwrap().state, vec![P]);
    y.register_agent(Agent::new(1, vec![Z]));
    assert_eq!((y.docked_count(), y.active_count()), (0, 2));
}

#[test]
fn due_agents_includes_default_intervals() {
    let mut s = MaintenanceSchedule::new(10);
    s.record_maintenance(2, 0);
    s.set_interval(1, 5);
    s.record_maintenance(3, u64::MAX - 1);
    assert_eq!(s.due_agents(100), vec![1, 2]);
}

#[test]
fn unknown_health_is_not_routine() {
    let a = Agent::new(1, vec![]).with_health(f64::NAN);
    assert_eq!(
        RepairBillDiagnostic::diagnose(&a).priority,
        Priority::Emergency
    );
}
