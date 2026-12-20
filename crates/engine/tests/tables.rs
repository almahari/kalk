use kalk_engine::Engine;

const TABLE: &str = "#table1\nwidth,height\n12,34\n56,25\n#endtable";

#[test]
fn table_math() {
    let mut engine = Engine::new(std::env::temp_dir());
    let input = format!(
        "{TABLE}\narea = table1[1].width * table1[1].height\ni = 2\narea + TABLE1[i].Width * table1[i].height\ntable1[1].width\n"
    );
    let a = engine.evaluate(&input);
    assert_eq!(a.len(), 10);
    assert!(a[..5].iter().all(|v| v.as_deref() == Ok("")));
    assert_eq!(a[5].as_deref(), Ok("408"));
    assert_eq!(a[7].as_deref(), Ok("1808"));
    assert_eq!(a[8].as_deref(), Ok("12"));
    assert!(engine.evaluate("table1[1].width")[0].is_err());
}

#[test]
fn quoted_and_multiple() {
    let mut engine = Engine::new(std::env::temp_dir());
    let a=engine.evaluate(&format!("#Heading\n3+4\n{TABLE}\n#prices\nname,price\n\"abc, xyz\",\"-2\"\n#endtable\nprices[1].price ^ 2 + table1[2].width"));
    assert_eq!(a[1].as_deref(), Ok("7"));
    assert_eq!(a.last().unwrap().as_deref(), Ok("60"));
}

#[test]
fn bad_cells_do_not_break_later_lines() {
    let mut engine = Engine::new(std::env::temp_dir());
    let a=engine.evaluate(&format!("{TABLE}\ntable1[0].width\ntable1[3].width\ntable1[1].bad\n#bad\na,b\n1\n#endtable\n#labels\nlabel\nabc\n#endtable\nlabels[1].label\n1+1"));
    for i in [5, 6, 7, 8, 16] {
        assert!(a[i].is_err(), "{a:?}");
    }
    assert_eq!(a[17].as_deref(), Ok("2"));
}
