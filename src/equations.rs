use std::collections::HashMap;

use num_rational::Rational64;

type Num = Rational64;

pub struct LinearEquations {
    variable_names_by_id: Vec<String>,
    variable_ids_by_name: HashMap<String, usize>,
    equations: Vec<Vec<Num>>,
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

    fn swap(&mut self, eq_id_1: usize, eq_id_2: usize) {
        self.equations.swap(eq_id_1, eq_id_2)
    }

    fn to_row_echelon_form(&mut self) {
        assert!(!self.equations.is_empty());
        assert!(!self.variable_names_by_id.is_empty());

        let num_variables = self.variable_names_by_id.len();
        let num_equations = self.equations.len();

        let mut equation_id = 0usize;
        let mut variable_id = 0usize;

        while equation_id < num_equations && variable_id < num_variables {
            // Find a row with a non-zero value for the variable and move it
            // to its proper position
            let mut to_swap_id = equation_id;
            for candidate_to_swap_id in equation_id..num_equations {
                if self.equations[candidate_to_swap_id][variable_id]
                    != Num::ZERO
                {
                    to_swap_id = candidate_to_swap_id;
                    break;
                }
            }
            self.swap(equation_id, to_swap_id);

            // If there is no such row, move to the next variable (but try to
            // use the same row)
            if self.equations[equation_id][variable_id] == Num::ZERO {
                variable_id += 1;
                continue;
            }

            for lower_eq_id in equation_id + 1..num_equations {
                let multiplier = -self.equations[lower_eq_id][variable_id]
                    / self.equations[equation_id][variable_id];
                self.add(lower_eq_id, equation_id, multiplier);
            }

            variable_id += 1;
            equation_id += 1;
        }
    }

    fn to_reduced_row_echelon_form(&mut self) {
        // Precondition: Call to_row_echelon_form first
        assert!(!self.equations.is_empty());
        let num_variables = self.variable_names_by_id.len();

        let mut equation_by_variable = HashMap::<usize, usize>::new();
        let mut variable_by_equation = HashMap::<usize, usize>::new();

        for (equation_id, equation) in self.equations.iter().enumerate() {
            for (variable_id, &variable) in
                equation.iter().enumerate().take(num_variables)
            {
                if variable != Num::ZERO {
                    equation_by_variable.insert(variable_id, equation_id);
                    variable_by_equation.insert(equation_id, variable_id);
                    break;
                }
            }
        }

        for equation_id in (0..equation_by_variable.len()).rev() {
            let variable_id = *variable_by_equation.get(&equation_id).unwrap();
            let cur_value = self.equations[equation_id][variable_id];
            self.multiply(equation_id, Num::ONE / cur_value);

            for variable_to_zero_id in (variable_id + 1)..num_variables {
                let cur_value =
                    self.equations[equation_id][variable_to_zero_id];
                if cur_value != Num::ZERO {
                    if let Some(&to_subtract_id) =
                        equation_by_variable.get(&variable_to_zero_id)
                    {
                        self.add(
                            equation_id,
                            to_subtract_id,
                            -Num::ONE * cur_value,
                        );
                    }
                }
            }
        }
    }

    pub fn solve(&mut self) -> HashMap<String, Num> {
        self.to_row_echelon_form();
        self.to_reduced_row_echelon_form();
        let num_variables = self.variable_names_by_id.len();

        let mut result = HashMap::<String, Num>::new();

        'outer: for (equation_id, equation) in self.equations.iter().enumerate()
        {
            let mut pivot_variable_id = num_variables;
            for (variable_id, &variable) in
                equation.iter().enumerate().take(num_variables)
            {
                if variable != Num::ZERO {
                    if pivot_variable_id == num_variables {
                        pivot_variable_id = variable_id;
                    } else {
                        continue 'outer;
                    }
                }
            }

            if pivot_variable_id == num_variables {
                continue;
            }

            let variable_name =
                self.variable_names_by_id[pivot_variable_id].clone();
            result.insert(
                variable_name,
                -Num::ONE * self.equations[equation_id][num_variables],
            );
        }

        result
    }
}
