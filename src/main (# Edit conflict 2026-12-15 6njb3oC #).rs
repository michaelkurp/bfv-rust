use core::fmt;
use std::ops; 
use std::format;

struct Polynomial {
    degree : u64,  
    coefficients : Vec<i64>,
    modulus : u64,
}

impl ops::Add for Polynomial {
    type Output = Polynomial;

    fn add(self, _rhs: Polynomial) -> Polynomial {
        if(self.degree != _rhs.degree || self.modulus != _rhs.modulus){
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

        let new_coeffs = Vec::<i64>::new();

        for i in 0..self.degree{
            for j in 0..self.degree{

            }
        }

        Polynomial { degree: self.degree, coefficients: new_coeffs, modulus: self.modulus }

    }
}

impl fmt::Display for Polynomial{
     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Formats how the struct will look when using {}
        for i in 0..self.degree - 1{
            write!(f, "{}x^{} + ", self.coefficients[i as usize], i);
        }
        write!(f, "{}x^{})", self.coefficients[self.degree - 1 as usize], self.degree - 1)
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
    fn secret_key_gen() -> Vec<i64>{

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



    println!("Hello, world!");
}
