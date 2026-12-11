/*
    Genetic Algorithm for solving a Linear Programming problem to maximize f(x, y) = fx + gy with constraints:
    ax + by < n
    cx + dy < m
*/

use rand::RngExt;

pub struct Solution
{
    pub x: u32,
    pub y: u32
}

pub struct Engine 
{
    a: u32, // Factor of x in first equation.
    b: u32, // Factor of y in first equation.
    n: u32, // Constraint in first equation.
    c: u32, // Factor of x in second equation.
    d: u32, // Factor of y in second equation.
    m: u32, // Constraint in second equation.
    f: u32, // Factor of x in function to maximize.
    g: u32, // Factor of y in function to maximize.

    chromosomes: u32, // Number of chromosomes in a population.
    populations: u32, // Number of populations to evolve. 
    mutation: f64, // Mutation rate for bit-flip mutation.

    // All solutions that are progressively better.
    solutions: Vec<Solution>
}

impl Default for Engine 
{
    fn default () -> Self {
        Self {
            a: 5,   b: 4,   n: 80,
            c: 10,  d: 20,  m: 200,
            f: 180, g: 200,

            chromosomes: 50, 
            populations: 100, 
            mutation: 0.01,

            solutions: Vec::new()
        }
    }
}

impl Engine 
{
    pub fn with_1st_equation (mut self, a: u32, b: u32, n: u32) -> Self {
        self.a = a;
        self.b = b;
        self.n = n;
        self
    }

    pub fn with_2nd_equation (mut self, c: u32, d: u32, m: u32) -> Self {
        self.c = c;
        self.d = d;
        self.m = m;
        self
    }

    pub fn with_goal_factors (mut self, f: u32, g: u32) -> Self {
        self.f = f;
        self.g = g;
        self
    }

    // Decode a bitstring chromosome into (x, y)
    fn decode (chromosome: &[bool]) -> (u32, u32) {
        let x_bits: Vec<bool> = chromosome[0..4].to_vec();
        let y_bits: Vec<bool> = chromosome[4..8].to_vec();        
        let x = x_bits.iter().rev().enumerate().fold(0, |a, (i, &bit)| {
            if bit { a + (1 << i) } else { a }
        });
        let y = y_bits.iter().rev().enumerate().fold(0, |a, (i, &bit)| {
            if bit { a + (1 << i) } else { a }
        });
        (x, y)
    }

    // Encode (x, y) into a bitstring chromosome
    fn encode (x: u32, y: u32) -> Vec<bool> {
        let mut chromosome = vec![false; 8];
        for (i, slot) in chromosome[..4].iter_mut().enumerate() {
            *slot = (x & (1 << (3 - i))) != 0;
        }
        for (i, slot) in chromosome[4..].iter_mut().enumerate() {
            *slot = (y & (1 << (3 - i))) != 0;
        }
        chromosome
    }

    // Calculates the first boundary of the feasible region defined by the constraints. 
    // ax + by = n gives for: 
    //   y=0 -> x=n/a
    //   x=0 -> y=n/b
    #[allow(clippy::cast_lossless)]
    pub fn boundary_1st (&self) -> Vec<[f64;2]> {
        vec![
            [0.0, self.n as f64 / self.b as f64],
            [self.n as f64 / self.a as f64, 0.0]
        ]
    }

    // Calculates the second boundary of the feasible region defined by the constraints. 
    // cx + dy = m gives for:
    //   y=0 -> x=m/c
    //   x=0 -> y=m/d
    #[allow(clippy::cast_lossless)]
    pub fn boundary_2nd (&self) -> Vec<[f64;2]> {
        vec![
            [0.0, self.m as f64 / self.d as f64],
            [self.m as f64 / self.c as f64, 0.0]
        ]
    }

    // If x (number of tables) or y (number of bookshelfs) violate the constraints it is immediately discarded.
    fn is_feasible (&self, x: u32, y: u32) -> bool {
        // ax + by < n && cx + dy < m
        self.a * x + self.b * y < self.n && self.c * x + self.d * y < self.m
    }

    // Evaluate fitness: f(x, y) = fx + gy, with penalty for infeasible solutions
    fn fitness (&self, chromosome: &[bool]) -> u32 {
        let (x, y) = Self::decode(chromosome);
        if self.is_feasible(x, y) {
            self.f * x + self.g * y
        } else {
            0
        }
    }

    // Tournament selection
    fn selection (&self, population: &[Vec<bool>], size: usize) -> Vec<bool> {
        let mut generator = rand::rng();
        let mut best_index = generator.random_range(0..population.len());
        let mut best_fitness = self.fitness(&population[best_index]);
        for _ in 1..size {
            let index = generator.random_range(0..population.len());
            if self.fitness(&population[index]) > best_fitness {
                best_index = index;
                best_fitness = self.fitness(&population[index]);
            }
        }
        population[best_index].clone()
    }

    // Single-point crossover
    fn crossover (mother: &[bool], father: &[bool]) -> Vec<bool> {
        let mut generator = rand::rng();
        let slot = generator.random_range(1..mother.len());
        let mut child = mother[..slot].to_vec();
        child.extend_from_slice(&father[slot..]);
        child
    }

    // Bit-flip mutation
    fn mutate (chromosome: &mut [bool], mutation_rate: f64) {
        let mut generator = rand::rng();
        for bit in chromosome.iter_mut() {
            if generator.random::<f64>() < mutation_rate {
                *bit = !*bit;
            }
        }
    }

    // Return all calculations made in this run, used for plotting or something else.
    pub fn get_solutions (&self) -> &Vec<Solution> {
        &self.solutions
    }

    pub fn run (&mut self) -> (u32, u32, u32) {
        let mut generator = rand::rng();
        let mut population: Vec<Vec<bool>> = (0..self.chromosomes)
            .map(|_| {
                let x = generator.random_range(0..16);
                let y = generator.random_range(0..16);
                Self::encode(x, y)
            })
            .collect();
        let mut best_fitness = u32::MIN;
        let mut best_chromosome = vec![false; 8];
        for _ in 0..self.populations {
            let fitnesses: Vec<u32> = population.iter().map(|c| self.fitness(c)).collect();
            for (index, &fitness) in fitnesses.iter().enumerate() {
                if fitness > best_fitness {
                    best_fitness = fitness;
                    best_chromosome.clone_from(&population[index]);
                    self.solutions.push(Solution {
                        x: Self::decode(&best_chromosome).0,
                        y: Self::decode(&best_chromosome).1
                    });
                }
            }
            let mut new_population = Vec::with_capacity(self.chromosomes as usize);
            for _ in 0..self.chromosomes {
                let mother = self.selection(&population, 3);
                let father = self.selection(&population, 3);
                let mut child = Self::crossover(&mother, &father);
                Self::mutate(&mut child, self.mutation);
                new_population.push(child);
            }
            population = new_population;
        }
        let (x, y) = Self::decode(&best_chromosome);
        (x, y, best_fitness)
    }

}

pub trait Money 
{
    fn as_dollars (&self) -> String;
}

impl Money for u32
{
     fn as_dollars (&self) -> String {
        let mut value = format!("${self}");
        match self {
            1000..10_000 => 
                value.insert(2, ','),
            10000..100_000  => 
                value.insert(3, ','),
            _ => 
                ()
        }
        value
    }

}