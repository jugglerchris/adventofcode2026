use std::collections::HashMap;
use std::ops::{Add, Sub, Mul};
use std::fmt::Write;
use super::IntLike;

// An equation: a sum of sum(coeff[i] * var[i]) = n
#[derive(Clone)]
struct LinearEquation<Num> {
    // The constant value
    n: Num,
    coeffs: Vec<Num>,
}

impl<Num: IntLike> LinearEquation<Num> {
    fn leading_zeroes(&self) -> usize {
        for (i, n) in self.coeffs.iter().enumerate() {
            if *n != Num::zero() {
                return i;
            }
        }
        self.coeffs.len()
    }

    fn get_coeff(&self, idx: usize) -> Num {
        self.coeffs.get(idx).cloned().unwrap_or_default()
    }

    // Make first leading coefficient non-negative and reduced.
    fn simplify(&mut self) {
        let lz = self.leading_zeroes();
        if lz >= self.coeffs.len() {
            return;
        }
        if self.coeffs[lz] < Num::zero() {
            self.invert_signs();
        }
        let mut gcd = self.coeffs[lz].abs();
        if self.n != Num::zero() {
            gcd = super::gcd(gcd, self.n.abs());
        }
        for c in &self.coeffs[lz+1..] {
            if *c != Num::zero() {
                gcd = super::gcd(gcd, c.abs());
            }
        }
        self.n = self.n / gcd;
        for c in &mut self.coeffs[lz..] {
            *c = *c / gcd;
        }
    }

    fn invert_signs(&mut self) {
        self.n = -self.n;
        for c in &mut self.coeffs {
            *c = -*c;
        }
    }
}

impl<Num:IntLike> Mul<Num> for &LinearEquation<Num> {
    type Output = LinearEquation<Num>;
    fn mul(self, rhs: Num) -> LinearEquation<Num> {
        let mut result = self.clone();
        result.n = result.n * rhs;
        for coeff in &mut result.coeffs {
            *coeff = *coeff * rhs;
        }
        result
    }
}

impl<Num:IntLike> Add for LinearEquation<Num> {
    type Output = LinearEquation<Num>;
    fn add(self, rhs: LinearEquation<Num>) -> Self::Output {
        let mut result = self.clone();
        result.n += rhs.n;
        let rlen = rhs.coeffs.len();
        if result.coeffs.len() < rlen {
            result.coeffs.resize_with(rlen, Default::default);
        }
        for (a, b) in result.coeffs.iter_mut().zip(&rhs.coeffs) {
            *a += *b;
        }
        result
    }
}

pub struct EquationSolver<Num: Add+Sub+Mul> {
    varnames: Vec<String>,
    varids: HashMap<String, usize>,
    equations: Vec<LinearEquation<Num>>,
}

impl<Num: IntLike> EquationSolver<Num> {
    pub fn new() -> Self {
        EquationSolver {
            varnames: Default::default(),
            varids: Default::default(),
            equations: Default::default(),
        }
    }

    fn get_var_id(&mut self, varname: &str) -> usize {
        if let Some(id) = self.varids.get(varname) {
            *id
        } else {
            let id = self.varnames.len();
            let name = varname.to_string();
            self.varids.insert(name.clone(), id);
            self.varnames.push(name);
            id
        }
    }

    pub fn add_variable(&mut self, name: &str) {
        self.get_var_id(name);
    }

    pub fn add_equation(&mut self, n: Num, cs: &[(Num, &str)]) {
        let mut coeffs = Vec::new();

        for (v, name) in cs {
            let var_id = self.get_var_id(name);
            if coeffs.len() <= var_id {
                coeffs.resize_with(var_id+1, Default::default);
            }
            coeffs[var_id] = *v;
        }

        self.equations.push(LinearEquation { n, coeffs });
    }

    // Return numerator, denominator
    pub fn solve_for(&mut self, name: &str) -> (Num, Num) {
        // First sort by leading zeroes
        self.equations.sort_by_key(LinearEquation::leading_zeroes);

        //dbg!(&self.varnames);
        //self.dbg_equations();

        let mut idx = 1;
        let mut prev_leading_zeroes = self.equations[0].leading_zeroes();
        // Invariant: non-decreasing number of leading zeroes
        while idx < self.equations.len() {
            let leading_zeroes = self.equations[idx].leading_zeroes();
            //dbg!((idx, prev_leading_zeroes, leading_zeroes));
            if leading_zeroes > prev_leading_zeroes {
                // Nothing to do here.
                prev_leading_zeroes = leading_zeroes;
                idx += 1;
                continue;
            }
            // The equation at `idx` has the same number of leading zeroes as
            // the one at `idx-1`.
            self.simplify_row(idx, idx-1, leading_zeroes);

            //self.dbg_equations();

            // If needed, move down into place.
            let mut shifted = false;
            {
                let new_lz = self.equations[idx].leading_zeroes();
                let mut idx2 = idx;
                while (idx2+1) < self.equations.len() {
                    if self.equations[idx2+1].leading_zeroes() < new_lz {
                        self.equations.swap(idx2, idx2+1);
                        shifted = true;
                        idx2 += 1;
                    } else {
                        break;
                    }
                }
                if shifted {
                    //eprintln!("Shuffling down:");
                    //self.dbg_equations();
                }
            }

            // If we shifted the result down, it's possible that the new
            // equation at idx is the same prefix length, and we need to
            // continue here.
            if !shifted {
                prev_leading_zeroes = self.equations[idx].leading_zeroes();
                idx += 1;
            }
        }

        //eprintln!("Made upper triangle:");
        //self.dbg_equations();

        // Now we're half diagonal, tidy the rest.
        for idx in (0..self.equations.len()-1).rev() {
            let cur_lz = self.equations[idx].leading_zeroes();
            let num_coeffs = self.varnames.len();
            let num_rows = self.equations.len();

            // The next row we may try to use to cancel terms with.
            let mut next_row = idx+1;

            for col in cur_lz+1..num_coeffs {
                if self.equations[idx].get_coeff(col) != Num::zero() {
                    // We have a column to cancel.  Try to find a row with that
                    // column as its first coefficient.
                    while next_row < num_rows && self.equations[next_row].leading_zeroes() < col {
                        next_row += 1;

                    }
                    if next_row < num_rows && self.equations[next_row].leading_zeroes() == col {
                        self.simplify_row(idx, next_row, col);
                    }
                }
            }
        }
        //eprintln!("After second round:");
        //self.dbg_equations();

        let wanted_id = self.varids.get(name).cloned().unwrap();
        for eq in &self.equations {
            if eq.leading_zeroes() == wanted_id {
                if !eq.coeffs[wanted_id+1..].iter()
                    .all(|c| *c == Num::zero()) {
                    eprintln!("Failed to solve for {name}. Equations:");
                    self.dbg_equations();
                    panic!();
                }
                return (eq.n, eq.coeffs[wanted_id]);
            }
        }
        panic!("Fail");
    }

    fn simplify_row(&mut self, idx_to_modify: usize, idx_to_use: usize, col: usize) {
        let eq0 = &self.equations[idx_to_use];
        let eq1 = &self.equations[idx_to_modify];
        //eprintln!("Simplifying {}\n using {}\n col {}",
        //    self.print_eq(&eq1), self.print_eq(&eq0), self.varnames[col]);
        let a0 = eq0.get_coeff(col);
        let a1 = eq1.get_coeff(col);
        let gcd = super::gcd(a0.abs(), a1.abs());
        let m0 = a1 / gcd;
        let m1 = a0 / gcd;

        let mut new_eq = eq0 * m0 + eq1 * (-m1);
        //eprintln!("Simplifying eq{idx_to_modify}");
        //eprintln!("  {} ->", self.print_eq(&new_eq));
        new_eq.simplify();
        //eprintln!(" => {}", self.print_eq(&new_eq));
        self.equations[idx_to_modify] = new_eq;
        //eprintln!("After eq[{idx_to_modify}] = {m0}*eq[{idx_to_use}] - {m1}*eq[{idx_to_modify}]");
    }
    #[allow(unused)]
    fn dbg_equations(&self) {
        eprintln!("Equations:");
        for eq in &self.equations {
            let eqs = self.print_eq(eq);
            eprintln!(" {eqs}");
        }
    }

    fn print_eq(&self, eq: &LinearEquation<Num>) -> String {
        let mut result = String::new();
        let mut first = true;
        for (i, c) in eq.coeffs.iter().enumerate() {
            if *c == Num::zero() {
                continue;
            }
            if !first {
                result.push_str(" + ");
            }
            first = false;
            write!(&mut result, "{c}*{}", self.varnames[i]).unwrap();
        }
        write!(&mut result, " = {}", eq.n).unwrap();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::EquationSolver;
    #[test]
    fn test_simple() {
        let mut solver: EquationSolver<isize> = EquationSolver::new();

        solver.add_equation(10isize, &[(1, "x"), (1, "y")]);
        solver.add_equation(2isize, &[(1, "x"), (-1, "y")]);

        let (num, den) = solver.solve_for("x");
        assert_eq!((num, den), (6, 1));
        let (num, den) = solver.solve_for("y");
        assert_eq!((num, den), (4, 1));
    }

    #[test]
    fn test_simple2() {
        let mut solver: EquationSolver<isize> = EquationSolver::new();

        solver.add_equation(10isize, &[(1, "x"), (1, "y")]);
        solver.add_equation(2isize, &[(1, "x"), (-1, "z")]);
        solver.add_equation(2isize, &[(1, "y"), (-3, "z")]);

        let x = solver.solve_for("x");
        let y = solver.solve_for("y");
        let z = solver.solve_for("z");
        assert_eq!(x, (7, 2));
        assert_eq!(y, (13, 2));
        assert_eq!(z, (3, 2));
    }
}
