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
    let mut vetor: Vec<String> = Vec::new();
    loop {
        mensagem();
        let mut resposta: String = String::new();
        io::stdin().read_line(&mut resposta).unwrap();
        //let resposta: Result = resposta.trim().parse::<i32>().unwrap_or_default();
        let resposta: Result<i32, _> = resposta.trim().parse();

        match resposta {
            Ok(1) => {
                print!("Informe um item: ");
                io::stdout().flush().unwrap();
                let mut texto = String::new();
                io::stdin().read_line(&mut texto).unwrap();
                vetor.push(texto.trim().to_string());
            }
            Ok(2) => loop {
                if vetor.is_empty() == true {
                    println!("O Vetor está VAZIO!!!");
                    break;
                }
                for (i, item) in vetor.iter().enumerate() {
                    println!("{i} - {item}. ")
                }
                print!("Qual o número do item você quer retirar: ");
                io::stdout().flush().unwrap();
                let mut valor: String = String::new();
                io::stdin().read_line(&mut valor).unwrap();

                match valor.trim().parse::<usize>() {
                    Ok(x) if x <= vetor.len() => {
                        let removido = vetor.remove(x);
                        println!("Item: {removido} removido.");
                    }
                    Ok(y) if y > vetor.len() => {
                        println!("Índice fora do intervalo.");
                        break;
                    }
                    Ok(_) => println!("Tente Novamente."),
                    Err(erro) => println!("Erro: {erro}."),
                }
            },
            Ok(3) => {
                if vetor.is_empty() == true {
                    println!("O Vetor está VAZIO!!!");
                    break;
                }
                for (i, item) in vetor.iter().enumerate() {
                    println!("{i} - {item}. ");
                }
            }
            Ok(4) => {
                println!("Saindo...");
                exit(0);
            }
            _ => println!("Valor não encontrado."),
        }
    }
}
