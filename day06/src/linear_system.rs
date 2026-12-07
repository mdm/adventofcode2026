#[derive(Debug)]
struct LinearEquation {
    lhs: Vec<i64>,
    rhs: i64,
}

impl LinearEquation {
    fn multiply(&self, factor: i64) -> LinearEquation {
        let lhs = self.lhs.iter().map(|n| factor * n).collect();
        let rhs = factor * self.rhs;

        LinearEquation { lhs, rhs }
    }

    fn subtract(&self, other: &LinearEquation) -> LinearEquation {
        let lhs = self
            .lhs
            .iter()
            .zip(other.lhs.iter())
            .map(|(l, r)| l - r)
            .collect();
        let rhs = self.rhs - other.rhs;

        LinearEquation { lhs, rhs }
    }
}

#[derive(Debug)]
pub struct LinearSystem {
    equations: Vec<LinearEquation>,
}

impl LinearSystem {
    pub fn new() -> Self {
        let equations = Vec::new();

        LinearSystem { equations }
    }

    pub fn add_equation<'l>(
        &mut self,
        lhs: impl Iterator<Item = &'l i64>,
        rhs: i64,
    ) -> Result<(), anyhow::Error> {
        let lhs = lhs.copied().collect::<Vec<_>>();

        if lhs.is_empty() {
            anyhow::bail!("all equations must have at least one variable");
        }

        if !self.equations.is_empty() && lhs.len() != self.equations[0].lhs.len() {
            anyhow::bail!("all equations must have the same number of variables");
        }

        self.equations.push(LinearEquation { lhs, rhs });

        Ok(())
    }

    pub fn solve(&self) -> Option<Vec<Option<i64>>> {
        if self.equations.is_empty() || self.equations.len() < self.equations[0].lhs.len() {
            return None;
        }

        if self.equations.len() == 1 {
            if self.equations[0].lhs[0] == 0 && self.equations[0].rhs != 0 {
                return None;
            }

            if self.equations[0].rhs == 0 {
                return Some(vec![None]);
            }

            return Some(vec![Some(self.equations[0].rhs / self.equations[0].lhs[0])]);
        }

        let mut subproblem = LinearSystem::new();
        let first = &self.equations[0];
        for other in self.equations.iter().skip(1) {
            let a = first.multiply(other.lhs[0]);
            let b = other.multiply(first.lhs[0]);
            let new = b.subtract(&a);
            subproblem
                .add_equation(new.lhs.iter().skip(1), new.rhs)
                .ok()?;
        }

        let subsolution = subproblem.solve()?;
        assert_eq!(subsolution.len(), first.lhs.len() - 1);

        let mut solution_rhs = first.rhs;
        for (coeffiecient, value) in first.lhs.iter().skip(1).zip(subsolution.iter()) {
            if let Some(value) = value {
                solution_rhs -= coeffiecient * value;
            }
        }

        let mut solution = if first.lhs[0] == 0 {
            vec![None]
        } else {
            vec![Some(solution_rhs / first.lhs[0])]
        };

        solution.extend(subsolution.iter());

        Some(solution)
    }
}

