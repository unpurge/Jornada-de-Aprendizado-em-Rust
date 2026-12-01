use std::io;
use std::io::Write;
use std::process::exit;

fn mensagem() {
    print!(
        "1 - Adicionar item. \n2 - Remover item (por nome).\n3 - Listar itens. \n4 - Sair.\nInforme aqui: "
    );
    io::stdout().flush().unwrap();
}

fn main() {
    loop {
        mensagem();
        let mut resposta: String = String::new();
        io::stdin().read_line(&mut resposta).unwrap();
        let resposta = resposta.trim();
        let resposta = resposta.parse::<i32>().unwrap_or_default();
        let mut vetor: Vec<f32> = Vec::new();

        match resposta {
            1 => {
                print!("Informe um valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();
                let valor = valor.trim().parse::<f32>().unwrap();
                vetor.push(valor);
            }
            4 => exit(0),
            _ => println!("Tente outro valor."),
        }
    }
}
