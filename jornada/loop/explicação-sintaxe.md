fn main() {
    // ---- Loop: infinito
    let mut a = 0;
    loop {
        a += 1;
        if a > 5 {
            break;
        }
        print!("{a} ");
    }
    -> Este Loop, é infinito, caso sua intenção é parar em algum estado ou valor, é preciso quebrá-lo com break.
    Começa com a criação de uma váriavel mútavel, pois precisamos mudá-la a cada interação com o loop.
    A cada interação, o valor da váriavel de tipo: i32, aumenta 1 inteiro e imprime o valor da variável, caso seja menor que 5.
    Quando este valor chegar a maior que 5, logo: chegando a 6, o loop é quebrado/parado.
    Ex. Saída: 1, 2, 3, 4, 5.

    let b = loop {
        break 18;
    };
    -> Este loop, serve como atribuição de valor a uma variável, onde não tem interação, apenas quebrar e retornar o valor de 18.
    Em um loop "normal", geralmente não é com a função de atribuição direta de valor a uma variável.
    Com isso, é preciso incluir ";" depois do parentêses, por conta de estar na mesma sintaxe que a criação de váriavel.
    Caso não esteja, logo: o loop não esteja como tendo a função de atribuição direta de valor a uma variável, não pode
    ter o ";" depois do parênteses.
    
    // ---- Loop: com range
    -> Loop com range, é quando tem um início e fim.
    Sendo usado de uma forma que a variável seja temporária, logo: a variável morre quando o loop morre. *os dois vão pro caixão juntos kkkkk ;)
    
    for c in 0..5 {
        print!("{c} ");
    }  
    -> Este loop vai do zero até chegar em 5.
    Ex. Saída: 0, 1, 2, 3, 4.
    
    for d in 0..=5 {
        print!("{d}");
    }  
    -> Este loop vai do zero até chegar o valor: 5, por conta do "=" ao lado do 5.
    Ex. Saída: 0, 1, 2, 3, 4, 5.

    for e in (0..5).rev() {
        print!("{e}");
    }  
    -> Este loop conta do 4 até 0, por conta do .rev() .
    Ex. Saída: 4, 3, 2, 1, 0.
    
    for f in (0..10).step_by(3) {
        print!("{f}");
    }  
    -> Este loop conta do 0 até 9, mas como tem a função .step_by(), faz o iterador aumentar de 3 em 3.
    Ex. Saída: 0, 3, 6, 9.

    for _ in 0..3 {} 
    -> Este loop usa o "_" como variável, que deduz ser uma variável de tipo qualquer.
    Logo: este loop mesmo não tendo contador/iterador, consegue fazer interações mas sem precisar se preocupar com usar a variável com algo.
    Apenas um bom exemplo de um loop que você só quer fazer interações e nada mais.
    Ex. Saída: *NADA*

    // ---- Loop: com vetor
    let v = vec![10, 20, 30];
    for x in &v {
        print!("{x} ");
    }
    -> Este loop, esta dentro do endereço do vetor: v, assim lendo os valores com as iterações.
    Ex. Saída: 10, 20, 30.
    
    // ---- While
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    -> Este loop, usa um comando de loop que precisa de uma condição verdadeira/true para iterar,
    como n é maior que 0, logo a condição é verdadeira.
    A cada iteração, o contador diminui 1 inteiro.
    Observação do porque no final do loop não tem 0 impresso na saída, pois quando n tiver o valor 0,
    0 será igual a 0, e não maior que 0. Logo, o loop acaba.
    Ex. Saída: 3, 2, 1.     
}
