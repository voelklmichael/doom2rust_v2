use oplon::Opl2;
#[test]
fn a4() {
    let mut o = Opl2::new(44100);
    o.write_reg(0x01, 0x20);
    o.write_reg(0x20, 0x01);
    o.write_reg(0x40, 0x3f);
    o.write_reg(0x23, 0x01);
    o.write_reg(0x43, 0x00);
    o.write_reg(0x63, 0xf0);
    o.write_reg(0x83, 0x00);
    o.write_reg(0xC0, 0x01);
    o.write_reg(0xA0, (580u16 & 0xff) as u8);
    o.write_reg(0xB0, 0x20 | (4 << 2) | (580u16 >> 8) as u8);
    let v: Vec<i32> = (0..44100).map(|_| o.render_frame().0).collect();
    let zc = (1..v.len()).filter(|&i| v[i - 1] < 0 && v[i] >= 0).count();
    println!("zero crossings per second: {zc}");
    assert!((zc as i32 - 440).abs() < 5, "{zc}");
}
