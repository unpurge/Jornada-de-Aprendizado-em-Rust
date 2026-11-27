fn main() {
    let mut a = 0;
    loop {
        a += 1;
        if a > 5 {
            break;
        }
        print!("{a} ");
    }
    print!("\n");
    let _b = loop {
        break 18;
    };
    for c in 0..5 {
        print!("{c} ");
    }
    print!("\n");
    for d in 0..=5 {
        print!("{d} ");
    }
    print!("\n");
    for e in (0..5).rev() {
        print!("{e} ");
    }
    print!("\n");
    for f in (0..10).step_by(3) {
        print!("{f} ");
    }
    print!("\n");
    for _ in 0..3 {}
    let v = vec![10, 20, 30];
    for x in &v {
        print!("{x} ");
    }
    print!("\n");

    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
}
