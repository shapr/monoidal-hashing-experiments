pub mod lib {
    use bromberg_sl2::*;

    use proptest::prelude::*;
    use assert2::check;
    proptest!{
	fn mappend_hash(a: Vec<u8>, b: Vec<u8>) {
	    let a_hash = a.bromberg_hash();
	    let b_hash = b.bromberg_hash();
	    let ab_hash = a.iter().cloned().chain(b.iter().cloned()).collect::<Vec<u8>>().bromberg_hash();
	    check!(a_hash * b_hash == ab_hash);
	}
    }
}
