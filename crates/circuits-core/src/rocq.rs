//! Rocq language translation utilities.
use std::fmt;

use crate::{Circuit, CircuitError, components::Gate};

/// A gate in the Rocq representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RocqGate {
    /// XOR gate.
    Xor {
        /// The index of the first input wire.
        x: usize,
        /// The index of the second input wire.
        y: usize,
        /// The index of the output wire.
        z: usize,
    },
    /// AND gate.
    And {
        /// The index of the first input wire.
        x: usize,
        /// The index of the second input wire.
        y: usize,
        /// The index of the output wire.
        z: usize,
    },
    /// Inverter gate.
    Inv {
        /// The input wire.
        x: usize,
        /// The output wire.
        z: usize,
    },
    /// Identity gate.
    Id {
        /// The input wire.
        x: usize,
        /// The output wire.
        z: usize,
    },
}

impl RocqGate {
    fn fmt_constructor(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RocqGate::Xor { x, y, z } => write!(f, "GateXor {} {} {}", x, y, z),
            RocqGate::And { x, y, z } => write!(f, "GateAnd {} {} {}", x, y, z),
            RocqGate::Inv { x, z } => write!(f, "GateInv {} {}", x, z),
            RocqGate::Id { x, z } => write!(f, "GateId {} {}", x, z),
        }
    }
}

impl fmt::Display for RocqGate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_constructor(f)
    }
}

impl From<&Gate> for RocqGate {
    fn from(value: &Gate) -> Self {
        match value {
            Gate::Xor { x, y, z } => RocqGate::Xor {
                x: x.id(),
                y: y.id(),
                z: z.id(),
            },
            Gate::And { x, y, z } => RocqGate::And {
                x: x.id(),
                y: y.id(),
                z: z.id(),
            },
            Gate::Inv { x, z } => RocqGate::Inv {
                x: x.id(),
                z: z.id(),
            },
            Gate::Id { x, z } => RocqGate::Id {
                x: x.id(),
                z: z.id(),
            },
        }
    }
}

/// A Rocq representation of a circuit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RocqCircuit {
    /// The indices of input wires.
    inputs: Vec<usize>,
    /// The indices of output wires.
    outputs: Vec<usize>,
    /// The gates that make up the circuit.
    gates: Vec<RocqGate>,
    /// Total number of feeds (wires) in the circuit.
    feed_count: usize,
}

impl RocqCircuit {
    /// Creates a new Rocq circuit.
    pub fn new(
        inputs: Vec<usize>,
        outputs: Vec<usize>,
        gates: Vec<RocqGate>,
        feed_count: usize,
    ) -> Self {
        Self {
            inputs,
            outputs,
            gates,
            feed_count,
        }
    }

    /// Returns the inputs of the circuit.
    pub fn inputs(&self) -> &[usize] {
        &self.inputs
    }

    /// Returns the outputs of the circuit.
    pub fn outputs(&self) -> &[usize] {
        &self.outputs
    }

    /// Returns the gates of the circuit.
    pub fn gates(&self) -> &[RocqGate] {
        &self.gates
    }

    /// Returns the number of feeds in the circuit.
    pub fn feed_count(&self) -> usize {
        self.feed_count
    }

    /// Evaluates the Rocq circuit using the provided iterator of inputs.
    pub fn evaluate(
        &self,
        input: impl IntoIterator<Item = bool>,
    ) -> Result<Vec<bool>, CircuitError> {
        let mut input = input.into_iter();
        let mut feeds = vec![false; self.feed_count];

        for (idx, feed) in self.inputs.iter().enumerate() {
            let Some(value) = input.next() else {
                return Err(CircuitError::InvalidInputLength {
                    expected: self.inputs.len(),
                    actual: idx,
                });
            };
            feeds[*feed] = value;
        }

        for gate in &self.gates {
            match gate {
                RocqGate::Xor { x, y, z } => {
                    feeds[*z] = feeds[*x] ^ feeds[*y];
                }
                RocqGate::And { x, y, z } => {
                    feeds[*z] = feeds[*x] & feeds[*y];
                }
                RocqGate::Inv { x, z } => {
                    feeds[*z] = !feeds[*x];
                }
                RocqGate::Id { x, z } => {
                    feeds[*z] = feeds[*x];
                }
            }
        }

        Ok(self.outputs.iter().map(|idx| feeds[*idx]).collect())
    }

    /// Formats the circuit into the Rocq definition DSL.
    pub fn to_rocq_definition(&self, name: &str) -> String {
        let outputs = self
            .outputs
            .iter()
            .map(|o| o.to_string())
            .collect::<Vec<_>>()
            .join("; ");

        let gates = if self.gates.is_empty() {
            String::from("  []")
        } else {
            self.gates
                .iter()
                .map(|gate| format!("    {}", gate))
                .collect::<Vec<_>>()
                .join(";\n")
        };

        format!(
            "Definition {name} : circuit := {{|\n  inputs := {inputs};\n  outputs := [{outputs}];\n  feed_count := {feed_count};\n  gates := [\n{gates}\n  ]\n|}}.",
            inputs = self.inputs.len(),
            feed_count = self.feed_count,
        )
    }
}

impl From<&Circuit> for RocqCircuit {
    fn from(value: &Circuit) -> Self {
        Self {
            inputs: value.inputs().collect(),
            outputs: value.outputs().collect(),
            gates: value.gates().iter().map(RocqGate::from).collect(),
            feed_count: value.feed_count(),
        }
    }
}

impl Circuit {
    /// Converts this circuit into its Rocq representation.
    pub fn to_rocq(&self) -> RocqCircuit {
        RocqCircuit::from(self)
    }
}

#[cfg(test)]
mod tests {
    use itybity::{FromBitIterator, ToBits};
    use rand::{Rng, SeedableRng, rngs::StdRng};

    use crate::{circuits, evaluate};

    #[test]
    fn rocq_translation_preserves_behavior() {
        let circuit = circuits::adder_u8();
        let rocq = circuit.to_rocq();
        let mut rng = StdRng::seed_from_u64(0xDEADBEEF);

        for _ in 0..128 {
            let a: u8 = rng.random();
            let b: u8 = rng.random();

            let rust_eval: u8 = evaluate!(circuit, a, b).unwrap();
            let rocq_bits = rocq.evaluate(a.iter_lsb0().chain(b.iter_lsb0())).unwrap();
            let rocq_eval = u8::from_lsb0_iter(rocq_bits.into_iter());

            assert_eq!(rust_eval, rocq_eval);
        }
    }

    #[test]
    fn rocq_definition_layout() {
        let circuit = circuits::xor(2);
        let rocq = circuit.to_rocq();
        let definition = rocq.to_rocq_definition("xor2");
        let expected = "Definition xor2 : circuit := {|\n  inputs := 4;\n  outputs := [4; 5];\n  feed_count := 6;\n  gates := [\n    GateXor 0 2 4;\n    GateXor 1 3 5\n  ]\n|}.";
        assert_eq!(definition, expected);
    }
}
