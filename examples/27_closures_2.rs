fn main(){
    let texto = String::from("Hola, Cocacola!");
    // closure que imprime el texto y recibe la propiedad del mismo
    let imprimir = move ||{
        println!("{}", texto);
    };

    imprimir();
}