use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand_core::OsRng;
use ff::helpers::sqrt_ratio_generic;
use ff::PrimeField;

macro_rules! define_prime_field {
    ($mod_name:ident, $name:ident, $modulus:expr, $generator:expr, $bitlength:expr) => {
        pub mod $mod_name {
            use ff::PrimeField;
            
            #[derive(PrimeField)]
            #[PrimeFieldModulus = $modulus]
            #[PrimeFieldGenerator = $generator]
            #[PrimeFieldReprEndianness = "little"]
            pub struct $name([u64; $bitlength]);
        }
    };
}

define_prime_field!(
    fermat,
    Fermat65537Field,
    "65537",
    "3",
    1
);
define_prime_field!(
    bls,
    Bls381K12Scalar,
    "52435875175126190479447740508185965837690552500527637822603658699938581184513",
    "7",
    4
);
define_prime_field!(
    secp,
    Secp256k1,
    "115792089237316195423570985008687907853269984665640564039457584007908834671663",
    "3",
    5
);
define_prime_field!(
    f25519,
    F25519,
    "57896044618658097711785492504343953926634992332820282019728792003956564819949",
    "2",
    4
);
define_prime_field!(
    pallas,
    Fpallas,
    "28948022309329048855892746252171976963363056481941560715954676764349967630337",
    "5",
    4
);
define_prime_field!(
    vesta,
    Fvesta,
    "28948022309329048855892746252171976963363056481941647379679742748393362948097",
    "5",
    4
);
define_prime_field!(
    f384,
    F384,
    "39402006196394479212279040100143613805079739270465446667948293404245721771496870329047266088258938001861606973112319",
    "19",
    7
);
define_prime_field!(
    f256a,
    F256a,
    "57896044618658097711785492504343953926634992332820282019728792003956564820063",
    "37",
    5
);
define_prime_field!(
    f256b,
    F256b,
    "57896044618658097711785492504343953926634992332820282019728792003956564820109",
    "2",
    5
);
define_prime_field!(
    f320a,
    F320a,
    "1067993517960455041197510853084776057301352261178326384973520803911109862890320275011481043468297",
    "3",
    6
);
define_prime_field!(
    f448,
    F448,
    "363419362147803445274661903944002267176820680343659030140745099590319644056698961663095525356881782780381260803133088966767300814308813",
    "2",
    8
);


fn benchmark_field_f<F: PrimeField>(c: &mut Criterion, field_name: &str)
{
    let mut group = c.benchmark_group(&format!("sqrt_ratio for field {}", field_name));
    
    // Generate random test cases once
    let test_cases: Vec<(F, F)> = (0..1000)
        .map(|_| {
            let num = F::random(&mut OsRng);
            let div = F::random(&mut OsRng);
            (num, div)
        })
        .collect();
    
    group.bench_function("old_method", |b| {
        b.iter(|| {
            for (num, div) in test_cases.iter() {
                black_box(sqrt_ratio_generic(num, div));
            }
        })
    });
    
    group.bench_function("new_method", |b| {
        b.iter(|| {
            for (num, div) in test_cases.iter() {
                black_box(F::sqrt_ratio(num, div));
            }
        })
    });
    
    group.finish();
}




fn benchmark_all_fields(c: &mut Criterion) {
    benchmark_field_f::<fermat::Fermat65537Field>(c, "Fermat65537");
    benchmark_field_f::<bls::Bls381K12Scalar>(c, "Bls381K12");
    benchmark_field_f::<secp::Secp256k1>(c, "Secp256k1");
    benchmark_field_f::<f25519::F25519>(c, "Curve 25519");
    benchmark_field_f::<pallas::Fpallas>(c, "Pallas");
    benchmark_field_f::<vesta::Fvesta>(c, "Vesta");
    benchmark_field_f::<f384::F384>(c, "Random 384 bit");
    benchmark_field_f::<f256a::F256a>(c, "Random 256 bit (1)");
    benchmark_field_f::<f256b::F256b>(c, "Random 256 bit (2)");
    benchmark_field_f::<f320a::F320a>(c, "Random 320 bit");
    benchmark_field_f::<f448::F448>(c, "Random 448 bit");
}




criterion_group!(
    benches,
    benchmark_all_fields
);
criterion_main!(benches);
