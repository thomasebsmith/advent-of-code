use std::collections::HashMap;

use num_rational::Rational64;

type Num = Rational64;

pub struct LinearEquations {
    variable_names_by_id: Vec<String>,
    variable_ids_by_name: HashMap<String, usize>,
    equations: Vec<Vec<Num>>,
}

fn num_to_string(num: Num) -> String {
    if num.is_integer() {
        num.to_integer().to_string()
    } else {
        format!("{}/{}", num.numer(), num.denom())
    }
}

impl LinearEquations {
    pub fn new() -> Self {
        Self {
            variable_names_by_id: Vec::new(),
            variable_ids_by_name: HashMap::new(),
            equations: Vec::new(),
        }
    }

    pub fn add_equation(
        &mut self,
        variables: Vec<(String, Num)>,
        constant: Num,
    ) {
        // Adds an equation of the form variable.name * variable.num + ... +
        // constant = 0 All string names must be unique (the equation must be
        // simplified).
        let mut new_variables = Vec::<String>::new();
        for (variable, _) in variables.iter() {
            if !self.variable_ids_by_name.contains_key(variable) {
                new_variables.push(variable.clone());
            }
        }

        for equation in &mut self.equations {
            let constant = equation.pop().unwrap();
            for _ in 0..new_variables.len() {
                equation.push(Num::ZERO);
            }
            equation.push(constant);
        }

        for variable in new_variables {
            self.variable_names_by_id.push(variable.clone());
            self.variable_ids_by_name
                .insert(variable, self.variable_names_by_id.len() - 1);
        }

        let mut new_equation =
            vec![Num::ZERO; self.variable_names_by_id.len() + 1];
        for (variable, multiplier) in variables {
            let variable_id =
                *self.variable_ids_by_name.get(&variable).unwrap();
            new_equation[variable_id] += multiplier;
        }

        let last_index = new_equation.len() - 1;
        new_equation[last_index] = constant;

        self.equations.push(new_equation);
    }

    fn add(
        &mut self,
        eq_id_to_modify: usize,
        eq_id_to_add: usize,
        multiplier: Num,
    ) {
        let num_variables = self.variable_names_by_id.len();
        let row_len = num_variables + 1;
        assert!(self.equations[eq_id_to_modify].len() == row_len);
        assert!(self.equations[eq_id_to_add].len() == row_len);
        for i in 0..row_len {
            let cur_value_to_add = self.equations[eq_id_to_add][i];
            self.equations[eq_id_to_modify][i] += multiplier * cur_value_to_add;
        }
    }

    fn multiply(&mut self, eq_id_to_modify: usize, multiplier: Num) {
        self.add(eq_id_to_modify, eq_id_to_modify, multiplier - Num::ONE);
    }

    fn debug_print_eqs(&self, pretty: bool) {
        for eq in self.equations.iter() {
            let num_variables = self.variable_names_by_id.len();
            for (i, &v) in eq.iter().enumerate().take(num_variables) {
                if pretty {
                    if v != Num::ZERO {
                        let name = &self.variable_names_by_id[i];
                        print!("{}{name} + ", num_to_string(v));
                    }
                } else {
                    print!("{}\t", num_to_string(v));
                }
            }
            if pretty {
                println!("{} = 0", num_to_string(eq[num_variables]));
            } else {
                println!("{}", num_to_string(eq[num_variables]));
            }
        }
        println!();
    }

    fn order_equations(&mut self) {
        assert!(!self.equations.is_empty());
        assert!(!self.variable_names_by_id.is_empty());

        self.debug_print_eqs(false);

        let num_variables = self.variable_names_by_id.len();

        // TODO: Not very efficient

        while self.equations.len() < num_variables {
            self.equations.push(vec![Num::ZERO; num_variables + 1]);
        }

        for equation_id in 0..num_variables {
            let equation = &self.equations[equation_id];
            if equation[equation_id] == Num::ZERO {
                let mut to_add_eq_id = Option::<usize>::None;
                for (other_eq_id, other_eq) in self.equations.iter().enumerate()
                {
                    if other_eq[equation_id] != Num::ZERO {
                        to_add_eq_id = Some(other_eq_id);
                        break;
                    }
                }
                let to_add_eq_id = to_add_eq_id.unwrap();
                self.add(
                    equation_id,
                    to_add_eq_id,
                    Num::ONE / self.equations[to_add_eq_id][equation_id],
                );
            } else {
                self.multiply(equation_id, Num::ONE / equation[equation_id]);
            }
        }

        println!("After order_equations:");
        self.debug_print_eqs(false);
    }

    fn to_mostly_row_echelon_form(&mut self) {
        // Precondition: Call order_equations first
        assert!(!self.equations.is_empty());
        assert!(!self.variable_names_by_id.is_empty());
        let num_variables = self.variable_names_by_id.len();

        for equation_id in 0..num_variables {
            for variable_to_zero_id in 0..equation_id {
                let cur_value =
                    self.equations[equation_id][variable_to_zero_id];
                if cur_value != Num::ZERO {
                    self.add(
                        equation_id,
                        variable_to_zero_id,
                        -Num::ONE * cur_value,
                    );
                }
            }
            let cur_variable_value = self.equations[equation_id][equation_id];
            if cur_variable_value == Num::ZERO {
                // Zero out the row
                self.multiply(equation_id, Num::ZERO);
            } else {
                self.multiply(equation_id, Num::ONE / cur_variable_value);
            }
        }

        println!("After ref:");
        self.debug_print_eqs(false);
    }

    fn to_mostly_reduced_row_echelon_form(&mut self) {
        // Precondition: Call to_mostly_row_echelon_form first
        assert!(!self.equations.is_empty());
        let num_variables = self.variable_names_by_id.len();

        for equation_id in (0..num_variables).rev() {
            for variable_to_zero_id in (equation_id + 1)..num_variables {
                let cur_value =
                    self.equations[equation_id][variable_to_zero_id];
                if cur_value != Num::ZERO {
                    self.add(
                        equation_id,
                        variable_to_zero_id,
                        -Num::ONE * cur_value,
                    );
                }
            }
        }

        println!("After rref:");
        self.debug_print_eqs(false);
    }

    pub fn solve(&mut self) -> HashMap<String, Num> {
        self.order_equations();
        self.to_mostly_row_echelon_form();
        self.to_mostly_reduced_row_echelon_form();

        let mut result = HashMap::<String, Num>::new();

        let num_variables = self.variable_names_by_id.len();
        for variable_id in 0..num_variables {
            if self.equations[variable_id][variable_id] != Num::ZERO {
                let variable_name =
                    self.variable_names_by_id[variable_id].clone();
                result.insert(
                    variable_name,
                    -Num::ONE * self.equations[variable_id][num_variables],
                );
            }
        }

        result
    }
}
