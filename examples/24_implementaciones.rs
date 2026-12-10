struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    fn area(&self) -> u32{
        self.ancho * self.alto
    }

    fn crecer(&mut self, delta: u32){
        self.ancho += delta;
        self.alto += delta;
    }

    fn eliminar(self) -> self{
        println!("Ahora la instancia fue eliminada");
        self
    }

    fn nuevo(ancho: u32, alto: u32) -> Rectangulo{
    Rectangulo { ancho, alto }
    }       
}

fn main(){
    let mut rect = Rectangulo::nuevo(10,5);

    println!("Area {}", rect.area());
    rect.crecer(2);
    println!("Area después de crecer: {}", rect.area());
    rect.eliminar();
    println!("Area después de eliminar: {}", rect.area());
}
