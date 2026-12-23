fn main(){
    let numeros = vec![10, 20, 30, 40];
    
    let mut iterador = numeros.iter();

    println!("{:?}", iterador.next());
    println!("{:?}", iterador.next());
    println!("{:?}", iterador.next());
    println!("{:?}", iterador.next());
    println!("{:?}", iterador.next());
}