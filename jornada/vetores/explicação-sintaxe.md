fn main() {
    // aviso
    Para vetores que se alteram no código, é necessario a variável ser criada com "mut", para ser mútavel.
    Funções que retornam em formato de opção, devem imprimir a variável com {:?}.

    // criar
    Vec::new() -> vetor vazio.
    vec![ n ] -> vetor onde deve ser adicionado valor(es).
    Vec<i32> = Vec::with_capacity( n ) -> valor com capacidade de n elementos.

    // adicionar
    .push( n ) -> adiciona n na última posição.
    .insert( i , n ) -> insere o valor de n, na posição i.
    .extend(vec![n]) -> adiciona no final do vetor x, os valores do vetor y.
    .append(&mut variável); -> os valores de y, são movidos permanentemente pro final de x. Y fica vazio.
    .clone() -> clona o vetor x para o vetor y.

    // remover
    .pop(); -> remove o último valor.
    .remove( i ); -> remove um valor na posição i.
    .swap_remove( i );  remove um elemento na posição i, onde será adicionado o elemento da ultima posição neste lugar que foi removido.
    .truncate( i ) -> o vetor passa a ter os valores até na posição i, excluindo os próximos.
    .retain(|x| *x != 9); mantém os valores no vetor, apenas os que cumprem a condição.
    .dedup() -> remove os repetidos.
    .clear() -> remove todos os valores no vetor.
    
    // ordem
    .sort();  -> faz o vetor ficar em ordem crescente.
    .sort_by(|x, y| y.cmp(x)) -> faz o vetor ficar em ordem decrescente.
    .reverse(); -> inverte a ordem dos elementos do vetor.

    // acessar
    variável[ i ] -> valor na posição i.
    .get( i ) -> compartilha o valor na posição i, em formato de opção.
    .get_mut( i )	-> compartilha o valor na posição i, mas permitindo alterá-lo, em formato de opção.
    .first() / .last() -> compartilha o primeiro ou último elemento do vetor., em formato de opção
    &variável[1..3]	-> retira os elementos do vetor, e compartilha em formato de endereço de memória.

    // informações
    .len() -> informa a quantidade de elementos dentro do vetor em usize, precisando usar (as i32) para mudar o tipo do valor.
    .is_empty() -> se o vetor estiver vazio, retorna em bool: true.
    .contains(&n) -> Se tiver o valor de n, retorna em bool.
    .iter().position(|n| *n == 5) -> posição do primeiro elemento que cumpre a condição.
    .iter().sum::<i32>() -> retorna a soma de todos os elementos, deve informar o tipo.
    .iter().max() e .iter().min() -> informa o maior ou menor valor, em formato de opção.
    
    // percorrer
    for x in v.iter() -> apenas lê o vetor.
    for x in v.iter_mut() -> pode alterar os valores do vetor, mas não consome os valores.
    for x in variável.into_iter() -> os valores são consumidos/perdidos.
}
