// use monoidal_hashing::lib::print_hello_world;

use bromberg_sl2::*;


fn main() {
    let foo_hash = b"foo".bromberg_hash();
    let bar_hash = b"bar".bromberg_hash();
    let foobar_hash = b"foobar".bromberg_hash();
    let monoid_hash = foo_hash * bar_hash;
    println!("foo_hash is {foo_hash:?}\nbar_hash is {bar_hash:?}\nfoobar_hash is {foobar_hash:?}");
    println!("foo_hash <> bar_hash is {monoid_hash:?}");
    println!("Is foobar_hash the same as foo_hash <> bar_hash? {}",foobar_hash == monoid_hash );
    // print_hello_world();
}
