//! Remove two gates in a row whose product is the identity.
//!
//! A rule turns the first program into the second one.
//!
//! ```text
//! %a1 = h %a0;
//! %a2 = h %a1;
//! free %a2;
//! ```
//!
//! ```text
//! free %a0;
//! ```
//!
//! The rule moves the uses of the last result to the first operand. The
//! driver's cleanup then erases both gates, because nothing reads them.

use kirin_rewrite::PatternRule;
use kirin_wildcard::rewrite_rule;

use super::Stage;
use crate::ir::Squin;
use crate::ir::dialects::gate::{Ccz, Controlled, H, Pauli, Root, Swap};

/// Write one rule for each pair of one-qubit gates, and the list of those rules.
///
/// An entry `name: Family::first, Family::second` cancels the gate `first`
/// followed by the gate `second`. The module `ops` defines the op of each
/// gate name.
macro_rules! one_qubit_pairs {
    ($($rule:ident: $first:ident::$a:ident, $second:ident::$b:ident;)+) => {
        $(
            #[rewrite_rule(language = Squin)]
            fn $rule() {
                let g = op![$first::$a(x)];
                let r = op![$second::$b(g)];
                rewrite!(r, {
                    replace!(r, x);
                })
            }
        )+

        /// Return the cancel rules of the one-qubit gates.
        fn one_qubit(stage: &mut Stage) -> Vec<PatternRule<Squin>> {
            vec![$($rule(stage)),+]
        }
    };
}

/// Write one rule for each two-qubit gate that is its own inverse, and the list of those rules.
macro_rules! two_qubit_pairs {
    ($($rule:ident: $gate:ident::$op:ident;)+) => {
        $(
            #[rewrite_rule(language = Squin)]
            fn $rule() {
                let (c1, t1) = op![$gate::$op(c, t)];
                let (c2, t2) = op![$gate::$op(c1, t1)];
                rewrite!(c2, {
                    replace!(c2, c);
                    replace!(t2, t);
                })
            }
        )+

        /// Return the cancel rules of the two-qubit gates.
        fn two_qubit(stage: &mut Stage) -> Vec<PatternRule<Squin>> {
            vec![$($rule(stage)),+]
        }
    };
}

one_qubit_pairs! {
    x_x: Pauli::x, Pauli::x;
    y_y: Pauli::y, Pauli::y;
    z_z: Pauli::z, Pauli::z;
    h_h: H::h, H::h;
    s_s_dag: Root::s, Root::s_dag;
    s_dag_s: Root::s_dag, Root::s;
    t_t_dag: Root::t, Root::t_dag;
    t_dag_t: Root::t_dag, Root::t;
    sqrt_x_sqrt_x_dag: Root::sqrt_x, Root::sqrt_x_dag;
    sqrt_x_dag_sqrt_x: Root::sqrt_x_dag, Root::sqrt_x;
    sqrt_y_sqrt_y_dag: Root::sqrt_y, Root::sqrt_y_dag;
    sqrt_y_dag_sqrt_y: Root::sqrt_y_dag, Root::sqrt_y;
}

two_qubit_pairs! {
    cx_cx: Controlled::cx;
    cy_cy: Controlled::cy;
    cz_cz: Controlled::cz;
    swap_swap: Swap::swap;
}

#[rewrite_rule(language = Squin)]
fn ccz_ccz() {
    let (a1, b1, c1) = op![Ccz::ccz(a, b, c)];
    let (a2, b2, c2) = op![Ccz::ccz(a1, b1, c1)];
    rewrite!(c2, {
        replace!(a2, a);
        replace!(b2, b);
        replace!(c2, c);
    })
}

/// Return every cancel rule.
pub(super) fn patterns(stage: &mut Stage) -> Vec<PatternRule<Squin>> {
    let mut patterns = one_qubit(stage);
    patterns.extend(two_qubit(stage));
    patterns.push(ccz_ccz(stage));
    patterns
}
