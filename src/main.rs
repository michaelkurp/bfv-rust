use core::fmt;
use std::ops::{self, Rem}; 
use rand::{self, RngExt};
use rand_distr::{Distribution, Normal};
use num::clamp;

mod polynomial;
use polynomial::Polynomial;



struct BFV {
    n : u64, //ring dimension i.e. x^n +1 is the modulus of the polynomials
    t : i64, //plaintext modulus
    q : i64, //ciphertext modulus 
    secret_key : Polynomial,
    public_key : (Polynomial, Polynomial),
}

type ciphertext = (Polynomial, Polynomial); 

impl BFV{

    fn new(n : u64, t : i64, q : i64) -> Self{
        let mut bfv = Self {
            n : n,
            t : t,
            q : q, 
            secret_key : Polynomial::new(n,q),
            public_key : (Polynomial::new(n, q), Polynomial::new(n,q)),
        };
        bfv.secret_key_gen();
        bfv.public_key_gen();
        bfv
    }
    fn generate_error(&self) -> Polynomial{
        let normal: Normal<f64> = Normal::new(0.0, 3.2).unwrap();
        
        let mut coefficients: Vec<i64> = Vec::new();
        let mut rng = rand::rng();

        for _ in 0..self.n{
            let sample: f64 = normal.sample(&mut rng);
            let round : i64 = sample.round() as i64;
            coefficients.push(clamp(round,-18, 18)); 
        }
        Polynomial { degree: self.n, coefficients, modulus: self.q }
    }
    fn encode_message(&self, mut message : i64) -> Polynomial{
        let mut binary : Vec<i64> = Vec::new();

        while(message > 0){
            binary.push(message % 2);
            message = message / 2;
        }
        let diff = self.n as usize - binary.len() as usize;

        binary.extend(std::iter::repeat(0).take(diff));

        Polynomial { degree: self.n, coefficients: binary, modulus: self.t }
    }

    fn decode_message(&self, code : Polynomial) -> i64{
        code.evaluate(2)
    }
    fn secret_key_gen(&mut self){
        let mut rng = rand::rng();

        let coefficients : Vec<i64> = (0..self.n).map(|_| rng.random_range(-1..=1)).collect();
        self.secret_key = Polynomial { degree: self.n, coefficients: coefficients, modulus: self.q };
    }

    fn public_key_gen(&mut self){
        let mut a = Polynomial::new(self.n, self.q);
        a.load_random();

        let e = self.generate_error();

        let pk_1 = -1 * (a.clone() * self.secret_key.clone()) + e; 

        self.public_key = (pk_1, a);
    }

    fn evaluation_key_gen(){

    }

    fn encrypt(){
        
    }

    fn decrypt(){

    }

    fn add(c1 : ciphertext, c2 : ciphertext) -> ciphertext{
        (c1.0 + c2.0, c1.1 + c2.1)
    }
    fn add_constant(){

    }

    fn multiply(){

    }

    fn multiply_constant(){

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

    let mut bfv = BFV::new(64,2,32);

    let message = 153;
    let encoded_message = bfv.encode_message(message);
    let decoded_message = bfv.decode_message(encoded_message.clone());

    println!("{} encodes to {} decodes to {}", message, encoded_message, decoded_message );
}
