fn main(){
    let suma = |a: i32, b: i32| -> i32 {
         a + b
    };

    let resultado = suma(5, 3);
    println!("El resultado de la suma es: {}", resultado);
}