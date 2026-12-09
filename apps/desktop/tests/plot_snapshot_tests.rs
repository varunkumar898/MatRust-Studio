//! FIG1: unified plot-engine snapshot transport tests.
//!
//! These tests exercise the worker-side snapshot path: a script runs through
//! `Session::exec`, the thread-local `rustlab_plot` registry is snapshotted on
//! that same thread, and the immutable figures travel back in `RunResult`.

use matrust_studio::execution::Session;

#[test]
fn execution_snapshots_unified_figure() {
    rustlab_plot::plot_state_reset();
    let mut session = Session::new();

    let res = session.exec("stem([1 2 3], [4 5 6]);", None);
    assert!(res.error.is_none(), "script error: {:?}", res.error);

    assert_eq!(res.figures.len(), 1, "expected one unified figure");
    let fig = &res.figures[0];
    assert_eq!(fig.id, 1);
    assert_eq!(fig.axes.len(), 1, "expected one axes");
    assert_eq!(fig.axes[0].series.len(), 1, "expected one series");
    assert!(
        matches!(fig.axes[0].series[0], rustlab_plot::Series::Line(_)),
        "stem lowers to a NaN-delimited line series"
    );
}

#[test]
fn snapshot_is_immutable_and_sorted() {
    rustlab_plot::plot_state_reset();
    let mut session = Session::new();

    let res = session.exec("stem([1 2 3]);", None);
    assert!(res.error.is_none(), "script error: {:?}", res.error);

    let first = res.figures.clone();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].id, 1);

    // Re-cloning the Arc handle must not deep-copy the figure payload.
    let second = res.figures.clone();
    assert!(std::sync::Arc::ptr_eq(&first[0], &second[0]));

    // Ids are emitted in ascending order.
    let ids: Vec<usize> = res.figures.iter().map(|f| f.id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
}

#[test]
fn empty_session_snapshots_no_figures() {
    rustlab_plot::plot_state_reset();
    let mut session = Session::new();

    let res = session.exec("x = 1;", None);
    assert!(res.error.is_none(), "script error: {:?}", res.error);
    assert!(
        res.figures.is_empty(),
        "a pure-numeric script must not invent figures"
    );
}
