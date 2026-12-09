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

/// A gallery-style script mixes stdlib-only builtins (`contour`, `quiver`,
/// `legend`) with intercepted ones (`figure`, `hold`, `title`, `xlabel`,
/// `ylabel`). Both paths must land in the same unified figure.
#[test]
fn gallery_style_script_populates_unified_figure() {
    rustlab_plot::plot_state_reset();
    let mut session = Session::new();

    let script = r#"
        [X, Y] = meshgrid(-2:0.2:2, -2:0.2:2);
        Phi = exp(-X.^2 - Y.^2);
        [U, V] = gradient(Phi, 0.2, 0.2);
        figure(1);
        contour(X, Y, Phi);
        hold on;
        quiver(X, Y, U, V);
        hold off;
        title('Gaussian Potential and Gradient Field');
        xlabel('x');
        ylabel('y');
        legend('Contours', 'Gradient Vectors');
    "#;
    let res = session.exec(script, None);
    assert!(res.error.is_none(), "script error: {:?}", res.error);

    assert_eq!(res.figures.len(), 1, "expected a single unified figure");
    let fig = &res.figures[0];
    assert_eq!(fig.id, 1);
    let total: usize = fig.axes.iter().map(|a| a.series.len()).sum();
    assert!(
        total >= 2,
        "expected contour and quiver series in the unified figure, got {total}"
    );
    assert_eq!(fig.title, "Gaussian Potential and Gradient Field");
    assert_eq!(fig.axes[0].xlabel, "x");
    assert_eq!(fig.axes[0].ylabel, "y");
}

/// The legacy desktop entry point `hold on; plot(...)` must also populate the
/// unified registry through the implicit-figure path.
#[test]
fn legacy_style_plot_creates_implicit_unified_figure() {
    rustlab_plot::plot_state_reset();
    let mut session = Session::new();

    let res = session.exec(
        "hold on;\nplot([1 2 3], [10 20 30]);\nplot([1 2 3], [15 25 35]);",
        None,
    );
    assert!(res.error.is_none(), "script error: {:?}", res.error);

    assert_eq!(res.figures.len(), 1, "expected one implicit figure");
    let total: usize = res.figures[0].axes.iter().map(|a| a.series.len()).sum();
    assert_eq!(total, 2, "both plot calls should accumulate under hold on");
}
