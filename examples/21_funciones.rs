fn main(){
 println!("el cuadrado de 2 es: {}", cuadrado(2));
}

// Ejemplo de funciones en Rust
// fn nombre_funcion(parametro: tipo) -> tipoRetorno {
//     n * 2;
// }

// Función que imprime un mensaje en la consola
// fn imprime_mensaje(mensaje: &str) {
//     println!("{}", mensaje);
// }

fn cuadrado(n: (i32, str)) -> i32{
    n * n
}