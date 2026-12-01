fn main() {
    // criar
    let mut v = vec![4, 2, 2, 9];
    let mut extra: Vec<i32> = Vec::with_capacity(2);

    // adicionar
    v.push(5); // [4, 2, 2, 9, 5]
    v.insert(0, 1); // [1, 4, 2, 2, 9, 5]
    v.extend(vec![3]); // [1, 4, 2, 2, 9, 5, 3]
    extra.push(8);
    extra.push(6); // extra = [8, 6]
    v.append(&mut extra); // v = [1, 4, 2, 2, 9, 5, 3, 8, 6], extra = []

    // remover
    let a = v.pop(); // Some(6) → [1, 4, 2, 2, 9, 5, 3, 8]
    let b = v.remove(0); // 1       → [4, 2, 2, 9, 5, 3, 8]
    let c = v.swap_remove(0); // 4       → [8, 2, 2, 9, 5, 3]
    v.retain(|x| *x != 9); // [8, 2, 2, 5, 3]
    println!("{a:?} {b} {c}"); // Some(6) 1 4

    // ordem
    v.sort(); // [2, 2, 3, 5, 8]
    v.dedup(); // [2, 3, 5, 8]
    v.sort_by(|x, y| y.cmp(x)); // [8, 5, 3, 2]
    v.reverse(); // [2, 3, 5, 8]

    // acessar
    if let Some(x) = v.get_mut(0) {
        *x = 1;
    } // [1, 3, 5, 8]
    println!("{} {:?} {:?}", v[0], v.get(1), v.get(9)); // 1 Some(3) None
    println!("{:?} {:?} {:?}", v.first(), v.last(), &v[1..3]); // Some(1) Some(8) [3, 5]

    // informações
    println!("{} {}", v.len(), v.is_empty()); // 4 false
    println!("{}", v.contains(&5)); // true
    println!("{:?}", v.iter().position(|n| *n == 5)); // Some(2)
    println!("{}", v.iter().sum::<i32>()); // 17
    println!("{:?} {:?}", v.iter().max(), v.iter().min()); // Some(8) Some(1)

    // percorrer
    for x in v.iter() {
        print!("{x} ");
    } // 1 3 5 8
    println!();
    for x in v.iter_mut() {
        *x += 1;
    } // [2, 4, 6, 9]
    v.truncate(3); // [2, 4, 6]
    println!("{:?}", v); // [2, 4, 6]

    // esvaziar e consumir
    let copia = v.clone(); // into_iter consome, então consome a cópia
    v.clear(); // []
    println!("{}", v.is_empty()); // true
    for x in copia.into_iter() {
        println!("{x}");
    } // 2 4 6
}
