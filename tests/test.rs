#[test]
fn basic_usage() {
    use twrs::colors::{blue, gay, pink};

    let p: twrs::Color = pink(200);
    assert_eq!(p.x, 251);
    assert_eq!(p.y, 207);
    assert_eq!(p.z, 232);
    assert_eq!(p.w, 255);

    let b: twrs::Color = blue(500);
    assert_eq!(b.x, 59);
    assert_eq!(b.y, 130);
    assert_eq!(b.z, 246);
    assert_eq!(b.w, 255);

    // let g: u32 = gray(800).pack();
    // assert_eq!(g, 0xwhatevershouldbethere);
}

#[test]
// Cranelift cannot catch panics, so #[should_panic] crashes the harness instead of passing
#[cfg_attr(
    codegen_backend_cranelift,
    ignore = "panic-catching is unsupported under Cranelift"
)]
#[should_panic(expected = "Shade not found")]
fn runtime() { let _ = twrs::blue(404); }

#[test]
fn compile_time() {
    const _: twrs::Color = twrs::colors::slate(50);
    const _: twrs::Color = twrs::gray(100);
    const _: twrs::Color = twrs::colors::red(200);
    const _: twrs::Color = twrs::orange(300);
    const _: twrs::Color = twrs::colors::blue(400);
}
