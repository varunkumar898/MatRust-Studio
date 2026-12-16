use rustlab_eval::*;
use rustlab_math::Value;

#[test]
fn test_basic_arithmetic_evaluation() {
    let mut interp = Interpreter::new();
    let val = interp.eval_script("x = 1 + 2 * 3 ^ 2;").unwrap().unwrap();
    // 1 + 2 * 9 = 19
    assert_eq!(val.as_scalar_f64().unwrap(), 19.0);
    assert_eq!(interp.env.get("x").unwrap().as_scalar_f64().unwrap(), 19.0);
}

#[test]
fn test_matrix_creation_and_multiplication() {
    let mut interp = Interpreter::new();
    let code = "
    A = [1 2; 3 4];
    x = [2; 1];
    y = A * x;
    ";
    interp.eval_script(code).unwrap();
    let y = interp.env.get("y").unwrap();
    // [1*2 + 2*1; 3*2 + 4*1] = [4; 10]
    assert_eq!(y.shape(), &[2, 1]);
    if let Value::Double(arr) = y {
        assert_eq!(arr.as_slice(), &[4.0, 10.0]);
    }
}

#[test]
fn test_indexing_with_end() {
    let mut interp = Interpreter::new();
    let code = "
    v = [10, 20, 30, 40, 50];
    last = v(end);
    sub = v(2:end-1);
    ";
    interp.eval_script(code).unwrap();
    let last = interp.env.get("last").unwrap().as_scalar_f64().unwrap();
    assert_eq!(last, 50.0);

    let sub = interp.env.get("sub").unwrap();
    assert_eq!(sub.shape(), &[1, 3]);
    if let Value::Double(arr) = sub {
        assert_eq!(arr.as_slice(), &[20.0, 30.0, 40.0]);
    }
}

#[test]
fn test_array_growth_on_assignment() {
    let mut interp = Interpreter::new();
    let code = "
    x = [1, 2];
    x(5) = 10;
    ";
    interp.eval_script(code).unwrap();
    let x = interp.env.get("x").unwrap();
    assert_eq!(x.shape(), &[1, 5]);
    if let Value::Double(arr) = x {
        assert_eq!(arr.as_slice(), &[1.0, 2.0, 0.0, 0.0, 10.0]);
    }
}

#[test]
fn test_if_elseif_else() {
    let mut interp = Interpreter::new();
    let code = "
    val = 15;
    if val < 10
        res = 1;
    elseif val == 15
        res = 2;
    else
        res = 3;
    end
    ";
    interp.eval_script(code).unwrap();
    assert_eq!(interp.env.get("res").unwrap().as_scalar_f64().unwrap(), 2.0);
}

#[test]
fn test_for_loop_and_column_iteration() {
    let mut interp = Interpreter::new();
    // In MATLAB, 'for col = matrix' iterates over each column of the matrix
    let code = "
    total = 0;
    for i = 1:5
        total = total + i;
    end

    matrix_sum = 0;
    for col = [1 2 3; 4 5 6]
        matrix_sum = matrix_sum + col(1) + col(2);
    end
    ";
    interp.eval_script(code).unwrap();
    // 1+2+3+4+5 = 15
    assert_eq!(
        interp.env.get("total").unwrap().as_scalar_f64().unwrap(),
        15.0
    );
    // (1+4) + (2+5) + (3+6) = 21
    assert_eq!(
        interp
            .env
            .get("matrix_sum")
            .unwrap()
            .as_scalar_f64()
            .unwrap(),
        21.0
    );
}

#[test]
fn test_while_loop_with_break() {
    let mut interp = Interpreter::new();
    let code = "
    n = 1;
    while n < 100
        n = n * 2;
        if n > 20
            break;
        end
    end
    ";
    interp.eval_script(code).unwrap();
    // 1 -> 2 -> 4 -> 8 -> 16 -> 32 -> breaks!
    assert_eq!(interp.env.get("n").unwrap().as_scalar_f64().unwrap(), 32.0);
}

#[test]
fn test_user_defined_functions_and_multiple_returns() {
    let mut interp = Interpreter::new();
    let code = "
    function [s, p] = sum_and_prod(a, b)
        s = a + b;
        p = a * b;
    end

    [my_sum, my_prod] = sum_and_prod(3, 4);
    ";
    interp.eval_script(code).unwrap();
    assert_eq!(
        interp.env.get("my_sum").unwrap().as_scalar_f64().unwrap(),
        7.0
    );
    assert_eq!(
        interp.env.get("my_prod").unwrap().as_scalar_f64().unwrap(),
        12.0
    );
}

#[test]
fn test_global_scoping() {
    let mut interp = Interpreter::new();
    let code = "
    global G;
    G = 100;

    function modify_global()
        global G;
        G = G + 50;
    end

    modify_global();
    ";
    interp.eval_script(code).unwrap();
    assert_eq!(interp.env.get("G").unwrap().as_scalar_f64().unwrap(), 150.0);
}

#[test]
fn test_dos_runtime_recursion_limit() {
    let mut interp = Interpreter::new();
    let code = "
    function r = rec(x)
        r = rec(x + 1);
    end
    rec(1);
    ";
    let res = interp.eval_script(code);
    assert!(res.is_err(), "infinite recursion must return an error");
    match res.unwrap_err() {
        rustlab_eval::EvalError::UserError { identifier, .. } => {
            assert_eq!(identifier, "MATLAB:recursionLimitExceeded");
        }
        other => panic!("expected MATLAB:recursionLimitExceeded, got {other:?}"),
    }
}

#[test]
fn test_tilde_ignore_multi_assign() {
    let mut interp = Interpreter::new();
    let code = "
    function [a, b, c] = three_outs()
        a = 10;
        b = 20;
        c = 30;
    end
    [~, second, ~] = three_outs();
    ";
    interp.eval_script(code).unwrap();
    assert_eq!(
        interp.env.get("second").unwrap().as_scalar_f64().unwrap(),
        20.0
    );
    assert!(interp.env.get("a").is_none());
    assert!(interp.env.get("c").is_none());
}

#[test]
fn test_clc_and_clear_command_syntax() {
    let mut interp = Interpreter::new();
    let code = "
    x = 42;
    y = 84;
    clc;
    clear x;
    ";
    interp.eval_script(code).unwrap();
    assert!(interp.env.get("x").is_none());
    assert_eq!(interp.env.get("y").unwrap().as_scalar_f64().unwrap(), 84.0);
    assert!(interp.output_log.is_empty());

    interp.eval_script("clear;").unwrap();
    assert!(interp.env.get("y").is_none());
}

#[test]
fn test_lb4_clc_sets_flag_and_clears_prior_output_in_script() {
    let mut interp = Interpreter::new();
    interp.eval_script("10 + 1\nclc;\n20 + 2").unwrap();
    assert!(
        interp.clc_requested,
        "clc_requested must be true after executing clc"
    );
    assert!(
        !interp.output_log.iter().any(|l| l.contains("11")),
        "prior output before clc must be cleared: {:?}",
        interp.output_log
    );
    assert!(
        interp.output_log.iter().any(|l| l.contains("22")),
        "output after clc must be preserved: {:?}",
        interp.output_log
    );

    interp.eval_script("x = 1;").unwrap();
    assert!(
        !interp.clc_requested,
        "clc_requested must reset on subsequent eval_script calls without clc"
    );
}

#[test]
fn test_e1_1_nd_indexing_logical_masks_and_type_preservation() {
    use rustlab_math::DenseArray;

    let mut interp = Interpreter::new();
    let a_arr = DenseArray::from_vec(vec![2, 3, 2], (1..=12).map(|x| x as f64).collect()).unwrap();
    let l_arr = DenseArray::from_vec(vec![2, 2], vec![true, false, false, true]).unwrap();
    let s_arr = DenseArray::from_vec(vec![2, 2], vec![1.0f32, 3.0, 2.0, 4.0]).unwrap();
    interp.env.set("A", Value::Double(a_arr));
    interp.env.set("L", Value::Logical(l_arr));
    interp.env.set("S", Value::Single(s_arr));

    interp
        .eval_script(
            "
            m = [true, false, true];
            B = A(:, m, 2);
            A(:, m, 1) = [10, 20; 30, 40];
            L_row = L(1, :);
            L_lin = L(1);
            S_row = S(2, :);
            ",
        )
        .unwrap();

    let b = interp.env.get("B").unwrap();
    assert_eq!(b.shape(), &[2, 2]);
    assert_eq!(
        b.to_double_array().unwrap().as_slice(),
        &[7.0, 8.0, 11.0, 12.0]
    );

    let a = interp.env.get("A").unwrap().to_double_array().unwrap();
    assert_eq!(*a.get_subscript(&[1, 1, 1]).unwrap(), 10.0);
    assert_eq!(*a.get_subscript(&[2, 1, 1]).unwrap(), 30.0);
    assert_eq!(*a.get_subscript(&[1, 2, 1]).unwrap(), 3.0);
    assert_eq!(*a.get_subscript(&[2, 2, 1]).unwrap(), 4.0);
    assert_eq!(*a.get_subscript(&[1, 3, 1]).unwrap(), 20.0);
    assert_eq!(*a.get_subscript(&[2, 3, 1]).unwrap(), 40.0);

    match interp.env.get("L_row").unwrap() {
        Value::Logical(arr) => {
            assert_eq!(arr.shape(), &[1, 2]);
            assert_eq!(arr.as_slice(), &[true, false]);
        }
        other => panic!(
            "expected Value::Logical for L_row, got {:?}",
            other.type_name()
        ),
    }
    match interp.env.get("L_lin").unwrap() {
        Value::Logical(arr) => {
            assert_eq!(arr.as_slice(), &[true]);
        }
        other => panic!(
            "expected Value::Logical for L_lin, got {:?}",
            other.type_name()
        ),
    }
    match interp.env.get("S_row").unwrap() {
        Value::Single(arr) => {
            assert_eq!(arr.shape(), &[1, 2]);
            assert_eq!(arr.as_slice(), &[3.0f32, 4.0f32]);
        }
        other => panic!(
            "expected Value::Single for S_row, got {:?}",
            other.type_name()
        ),
    }
}

#[test]
fn test_e1_1_nd_complex_assignment_preserves_imag() {
    let mut interp = Interpreter::new();
    interp
        .eval_script(
            "
            C = [1+2i, 3+4i];
            C(1, 2, 2) = 5+6i;
            ",
        )
        .unwrap();

    match interp.env.get("C").unwrap() {
        Value::ComplexDouble(arr) => {
            assert_eq!(arr.shape(), &[1, 2, 2]);
            let c121 = arr.get_subscript(&[1, 2, 1]).unwrap();
            assert!((c121.re - 3.0).abs() < 1e-12 && (c121.im - 4.0).abs() < 1e-12);
            let c122 = arr.get_subscript(&[1, 2, 2]).unwrap();
            assert!((c122.re - 5.0).abs() < 1e-12 && (c122.im - 6.0).abs() < 1e-12);
        }
        other => panic!("expected Value::ComplexDouble, got {:?}", other.type_name()),
    }
}

#[test]
fn test_e1_1_nd_implicit_expansion_in_eval() {
    use rustlab_math::DenseArray;

    let mut interp = Interpreter::new();
    let a_arr = DenseArray::from_vec(vec![2, 1, 3], (1..=6).map(|x| x as f64).collect()).unwrap();
    interp.env.set("A", Value::Double(a_arr));
    interp
        .eval_script(
            "
            B = [10, 20];
            C = A + B;
            ",
        )
        .unwrap();

    let c = interp.env.get("C").unwrap().to_double_array().unwrap();
    assert_eq!(c.shape(), &[2, 2, 3]);
    assert_eq!(*c.get_subscript(&[1, 1, 1]).unwrap(), 11.0);
    assert_eq!(*c.get_subscript(&[2, 2, 3]).unwrap(), 26.0);
}
