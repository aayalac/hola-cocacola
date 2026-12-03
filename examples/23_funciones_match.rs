fn main(){
    let vec = vec![10,3,5,7,2];
    match obtener_elemento(&vec, 1){ // 1: existe, 8: no se va a encontrar
        Some(valor) => println!("El valor encontrado es: {}", valor),
        None => println!("No se encontró el valor en el vector"),
    }
}

fn obtener_elemento(vec: &[i32], indice: usize) -> Option<i32>{
    if indice < vec.len(){
        Some(vec[indice])
    } else{
        None
    }
}