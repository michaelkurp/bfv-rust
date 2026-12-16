use core::fmt;
use std::ops::{self, Rem}; 
use rand;

#[derive(Clone)]
struct Polynomial {
    degree : u64,  
    coefficients : Vec<i64>,
    modulus : i64,
}

impl Polynomial {
    pub fn new(degree: u64, modulus : i64) -> Self {
        let coefficients : Vec<i64> = vec![0; degree as usize];
        Self {
            degree : degree,
            coefficients : coefficients,
            modulus : modulus,
        }
    }
    pub fn load_random(&mut self){
        for i in 0..self.degree{
            self.coefficients[i as usize] = rand::random_range(0..self.modulus);
        }
    }
}

impl ops::Add for Polynomial {
    type Output = Polynomial;

    fn add(self, _rhs: Polynomial) -> Polynomial {
        if self.degree != _rhs.degree || self.modulus != _rhs.modulus{
            panic!("Polynomials come from a different ring!");
        }
        let new_coeffs = self.coefficients.iter().zip(_rhs.coefficients.iter()).map(| (x,y) | x + y ).collect();

        Polynomial { degree: self.degree, coefficients: new_coeffs, modulus: self.modulus }
    }
} 

impl ops::Mul for Polynomial {
    type Output = Polynomial;

    fn mul(self, _rhs: Self) -> Self::Output {
        if self.degree != _rhs.degree || self.modulus != _rhs.modulus {
            panic!("Polynomials come from a different ring!");
        }

        let mut new_coefficients: Vec<i64> = vec![0; self.degree as usize];

        for i in 0..self.degree{
            for j in 0..self.degree{
                let mut num =  self.coefficients[i as usize] * _rhs.coefficients[j as usize];

                let sign: i64 = if ((i + j) / self.degree) % 2 == 1 { -1} else {1};
                let degree = (i + j).rem_euclid(self.degree);

                new_coefficients[degree as usize] += num * sign;
                //new_coefficients[degree as usize] = new_coefficients[degree as usize] % self.degree as i64;
            }
            
        }
        new_coefficients = new_coefficients.iter().map(|x| x.rem_euclid(self.modulus)).collect();
        
        Polynomial { degree: self.degree, coefficients: new_coefficients, modulus: self.modulus }

    }
}

impl fmt::Display for Polynomial{
     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Formats how the struct will look when using {}
        for i in 0..self.degree - 1{
            write!(f, "{}x^{} + ", self.coefficients[i as usize], i);
        }
        write!(f, "{}x^{}", self.coefficients[(self.degree - 1) as usize], self.degree - 1)
    }
}


struct BFV {
    n : u64, //ring dimension i.e. x^n +1 is the modulus of the polynomials
    t : u64, //plaintext modulus
    q : u64 //ciphertext modulus 
}

impl BFV{
    fn encode_message() {

    }
    fn secret_key_gen(){

    }

    fn public_key_gen(){

    }

    fn evaluation_key_gen(){

    }

    fn encrypt(){

    }

    fn decrypt(){

    }

    fn add(){

    }

    fn multiply(){

    }
}


fn main() {
    let degree = 4;
    let modulus = 16;

    let mut A : Polynomial = Polynomial::new(degree, modulus);
    let mut B : Polynomial = Polynomial::new(degree, modulus);

    A.load_random();
    B.load_random();

    println!("Polynomial A: {}", A);
    println!("Polynomial B: {}", B);

    println!("Polynomial A + B = {}", A.clone() + B.clone());
    println!("Polynomial ({}) * ({}) mod x^{} + 1 = {}", A, B, degree, A.clone()*B.clone());
}
