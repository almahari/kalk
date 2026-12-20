use kalk_engine::Engine;

fn engine() -> Engine {
    let mut engine = Engine::new(std::env::temp_dir().join("kalk-engine-tests"));
    engine.configure("", false).unwrap();
    engine
}

fn expect(engine: &mut Engine, input: &str, expected: &[&str]) {
    let results = engine.evaluate(input);
    assert_eq!(results.len(), expected.len(), "{results:?}");
    for ((expr, result), expected) in input.split('\n').zip(results).zip(expected) {
        assert_eq!(result.as_deref(), Ok(*expected), "line {expr:?}");
    }
}

#[test]
fn precedence_and_literals() {
    expect(
        &mut engine(),
        "1+2*3\n(1+2)×3\n2^3^2\n-2**2\n2^-3\n--4\n5! ÷ 6\n17 mod 5\n1_000 + 1.5e2\n.1+.2\n1e-15\n1e20\n−0",
        &[
            "7", "9", "512", "-4", "0.125", "4", "20", "2", "1150", "0.3", "1e-15", "1e20", "0",
        ],
    );
}

#[test]
fn percentages() {
    expect(
        &mut engine(),
        "20% of 150\n20% OFF 150\n20% on 150\n150+20%\n150-(20%)\n100+10%+10%\n25% * 12\nrate = 5%\n200 + rate\nrate of 300\n15 percent of 200",
        &[
            "30", "120", "180", "180", "120", "121", "3", "0.05", "210", "15", "30",
        ],
    );
}

#[test]
fn math_functions() {
    expect(
        &mut engine(),
        "sqrt(81)+cbrt(8)\nround(pi, 3)\ncos(π)\nsin(rad(90))\nlog(8,2)\nln(e)\nmax(2,min(8,3),1)\nhypot(3,4)\nclamp(10,1,2)\navg(1,2,3)\nceil(1.1)+floor(-1.1)\npow(2,3)",
        &[
            "11", "3.142", "-1", "1", "3", "1", "3", "5", "2", "2", "0", "8",
        ],
    );
}

#[test]
fn aligned_notes_and_history() {
    expect(
        &mut engine(),
        "Project budget\r\n\n# 2 + 3\n; note\nhours = 24 // time\nrate = 85\nsubtotal = hours * rate\n20% of subtotal\nans+subtotal\n",
        &["", "", "", "", "24", "85", "2040", "408", "2448", ""],
    );
    expect(&mut engine(), "", &[""]);
}

#[test]
fn names_are_scoped_and_reassignable() {
    let mut e = engine();
    expect(
        &mut e,
        "base = 3\nBase cost=4\nbase cost = BASE   COST + base\nbase cost\nقيمة = 5\nقيمة * base cost",
        &["3", "4", "7", "7", "5", "35"],
    );
    assert!(e.evaluate("base + 1\nans").iter().all(Result::is_err));
}

#[test]
fn aggregates_use_prior_numbers() {
    for (name, expected) in [
        ("sum", "12"),
        ("total", "12"),
        ("average", "6"),
        ("avg()", "6"),
        ("min", "4"),
        ("max()", "8"),
        ("count", "2"),
        ("previous result", "2 km"),
    ] {
        expect(
            &mut engine(),
            &format!("4\nNote\n8\n2 km\n{name}"),
            &["4", "", "8", "2 km", expected],
        );
    }
}

#[test]
fn errors_do_not_poison_state() {
    let r = engine().evaluate("x=4\nx=1/0\nmissing+1\n# heading\nx+prev");
    assert!(r[1].is_err() && r[2].is_err());
    assert_eq!(r[4].as_deref(), Ok("8"));
}

#[test]
fn invalid_input() {
    let mut e = engine();
    for input in [
        "1/0",
        "(1+2",
        "3 4",
        "2+",
        "1..2",
        "1e309",
        "sqrt(-1)",
        "ln(0)",
        "pow(2)",
        "unknown(3)",
        "clamp(1,4,2)",
        "round(2,1.5)",
        "171!",
        "(-1)!",
        "1 mod 0",
        "ans",
        "avg()",
        "1x = 10",
        "x =",
        "pi = 3",
        "a = b = 4",
    ] {
        assert!(e.evaluate(input)[0].is_err(), "{input}");
    }
}

#[test]
fn formulas_and_units() {
    let mut e = engine();
    let defs = include_str!("../examples/definitions.txt");
    e.configure(defs, false).unwrap();
    e.configure(defs, false).unwrap();
    expect(
        &mut e,
        "double(4)\ninvoice(4, 50)\n2 box in kg\ncartons = 3\ncartons box to kg",
        &["8", "220", "24 kg", "3", "36 kg"],
    );
    e.configure("", false).unwrap();
    assert!(e.evaluate("double(1)")[0].is_err());
}

#[test]
fn invalid_plugins_keep_previous_formulas() {
    let mut e = engine();
    e.configure("fn f(x) = g(x)+1\nfn g(x) = x*2", false)
        .unwrap();
    for input in [
        "nonsense",
        "fn f(x) = x+",
        "fn sqrt(x)=1",
        "fn f(x,x)=x",
        "fn f(x)=z",
        "fn f(x)=f(x)",
        "fn f(x)=g(x)\nfn g(x)=f(x)",
        "fn f(x)=sqrt(x,x)",
        "fn f()=missing()",
        "fn a()=1\nfn A()=2",
        "unit box = -2 kg",
    ] {
        assert!(e.configure(input, false).is_err(), "{input}");
        expect(&mut e, "f(3)", &["7"]);
    }
}

#[test]
fn formula_limits() {
    let mut e = engine();
    let mut defs = "fn f0(x)=x".to_owned();
    for i in 1..20 {
        defs.push_str(&format!("\nfn f{i}(x)=f{}(x)+f{}(x)", i - 1, i - 1));
    }
    e.configure(&defs, false).unwrap();
    assert!(e.evaluate("f19(1)")[0].is_err());
    for input in ["(".repeat(1000), "-".repeat(200), "1+".repeat(1024)] {
        assert!(e.evaluate(&input)[0].is_err());
    }
}

#[test]
fn substitutions_and_conversions() {
    expect(
        &mut engine(),
        "trip = 3\ntrip length = 2 km\ntrip length in m\nprev + 1 m\ntrip km to m\ntrip length * trip in m",
        &["3", "2 km", "2000 m", "2001 m", "3000 m", "6000 m"],
    );
}

#[test]
fn calendar_and_currency() {
    let mut e = engine();
    expect(
        &mut e,
        "delay = 2\nstart date = 2024-02-28\nstart date + delay days",
        &["2", "2024-02-28", "2024-03-01"],
    );
    let results = e.evaluate("today + 3 days\ntime in Tokyo\n10 km in mi\n100 USD to EUR");
    for r in &results {
        assert!(r.as_ref().is_ok_and(|s| !s.is_empty()), "{r:?}");
    }
    assert!(results[2].as_ref().unwrap().ends_with(" mi"));
    assert!(results[3].as_ref().unwrap().contains("EUR"));
    assert!(!e.rate_status().is_empty());
}

#[test]
fn names_in_context() {
    expect(
        &mut engine(),
        "hours = 2\n3 hours in min\nvalue = 5\nvalue!\nvalue mod 2\n2 + min(3,4)\nCost of goods",
        &["2", "180 min", "5", "120", "1", "5", ""],
    );
}
