use super::{Catalog, Unit};
use std::f64::consts::PI;

pub fn physical() -> Catalog {
    let mut units = Catalog::new();
    // length, mass, time, temperature, plane angle, information, current, money
    let mut add = |dim, scale, names: &str| {
        let mut words = names.split_whitespace();
        let unit = Unit::new(dim, scale, words.next().unwrap());
        for name in names.split_whitespace() {
            units.insert(name.to_string(), unit.clone());
        }
    };
    macro_rules! group {
        ($dim:expr; $($scale:expr => $names:literal),+ $(,)?) => {
            $(add($dim, $scale, $names);)+
        };
    }
    group!([1,0,0,0,0,0,0,0];
        1. => "m meter meters metre metres",
        1e3 => "km kilometer kilometers kilometre kilometres",
        0.1 => "dm decimeter decimeters decimetre decimetres",
        0.01 => "cm centimeter centimeters centimetre centimetres",
        1e-3 => "mm millimeter millimeters millimetre millimetres",
        1e-6 => "µm μm um micrometer micrometers micron microns",
        1e-9 => "nm nanometer nanometers", 1e-12=>"pm picometer picometers",
        1e-10=>"Å angstrom angstroms", 0.0254=>"in inch inches ″",
        0.3048=>"ft foot feet ′", 0.9144=>"yd yard yards",
        1609.344=>"mi mile miles",1852.=>"nmi",1.8288=>"fathom fathoms",
        149597870700.=>"AU au",9.4607304725808e15=>"ly lightyear lightyears",
        3.085677581491367e16=>"pc parsec parsecs");
    group!([2,0,0,0,0,0,0,0];
        1.=>"m² sqm",0.09290304=>"ft² sqft",10000.=>"ha hectare hectares",
        4046.8564224=>"acre acres",100.=>"are ares");
    group!([3,0,0,0,0,0,0,0];
        0.001=>"L l liter liters litre litres",1e-6=>"mL ml milliliter milliliters millilitre millilitres cc",
        1e-5=>"cL cl centiliter centiliters",1e-4=>"dL dl deciliter deciliters",
        0.003785411784=>"gal gallon gallons",0.00454609=>"impGal imperialgallon imperialgallons",
        0.000946352946=>"qt quart quarts",0.000473176473=>"pt pint pints",
        0.0002365882365=>"cup cups",0.0000295735295625=>"floz",
        0.00001478676478125=>"tbsp tablespoon tablespoons",
        0.00000492892159375=>"tsp teaspoon teaspoons",0.158987294928=>"bbl barrel barrels");
    group!([0,1,0,0,0,0,0,0];
        1.=>"kg kilogram kilograms kilo kilos",0.001=>"g gram grams",
        1e-6=>"mg milligram milligrams",1e-9=>"µg μg ug mcg microgram micrograms",1e-12=>"ng nanogram nanograms",
        1000.=>"t tonne tonnes",907.18474=>"ton tons",
        0.45359237=>"lb lbs pound pounds",0.028349523125=>"oz ounce ounces",
        6.35029318=>"st stone stones",0.0002=>"ct carat carats",0.0311034768=>"ozt");
    group!([0,0,1,0,0,0,0,0];
        1.=>"s sec secs second seconds",1e-3=>"ms millisecond milliseconds",
        1e-6=>"µs μs us microsecond microseconds",1e-9=>"ns nanosecond nanoseconds",
        60.=>"min mins minute minutes",3600.=>"h hr hrs hour hours",86400.=>"d day days",
        604800.=>"wk week weeks",31557600.=>"yr year years");
    group!([0,0,0,0,1,0,0,0]; 1.=>"rad radian radians",PI/180.=>"° deg degree degrees",
        2.*PI=>"turn turns rev",PI/200.=>"grad gradians");
    group!([0,0,0,1,0,0,0,0];1.=>"K kelvin kelvins",1.=>"°C C celsius °c",5./9.=>"°F F fahrenheit °f");
    group!([1,0,-1,0,0,0,0,0];1.=>"m/s mps",1./3.6=>"km/h kph kmh",0.44704=>"mph",1852./3600.=>"kn knot knots kt");
    group!([0,0,-1,0,0,0,0,0];1.=>"Hz hz hertz",1e3=>"kHz khz",1e6=>"MHz mhz",1e9=>"GHz ghz");
    group!([1,1,-2,0,0,0,0,0];1.=>"N newton newtons",1000.=>"kN",4.4482216152605=>"lbf");
    group!([-1,1,-2,0,0,0,0,0];1.=>"Pa pascal pascals",1000.=>"kPa kpa",1e6=>"MPa",100.=>"hPa mbar",
        1e5=>"bar bars",101325.=>"atm atmosphere atmospheres",101325./760.=>"torr mmHg",6894.757293168=>"psi");
    group!([2,1,-2,0,0,0,0,0];1.=>"J joule joules",1e3=>"kJ kj",1e6=>"MJ",3600.=>"Wh",3.6e6=>"kWh kwh",
        4.184=>"cal calorie calories",4184.=>"kcal Cal",1055.05585262=>"BTU btu",1.602176634e-19=>"eV");
    group!([2,1,-3,0,0,0,0,0];1.=>"W watt watts",0.001=>"mW",1e3=>"kW kw kilowatt kilowatts",1e6=>"MW",1e9=>"GW",745.69987158227=>"hp horsepower");
    group!([0,0,0,0,0,0,1,0];1.=>"A ampere amperes amps",1e-3=>"mA");
    group!([0,0,1,0,0,0,1,0];1.=>"coulomb coulombs",3600.=>"Ah",3.6=>"mAh");
    group!([2,1,-3,0,0,0,-1,0];1.=>"V volt volts",1e-3=>"mV",1e3=>"kV");
    group!([2,1,-3,0,0,0,-2,0];1.=>"Ω ohm ohms",1e3=>"kΩ kohm",1e6=>"MΩ");
    let data = [0, 0, 0, 0, 0, 1, 0, 0];
    group!(data;1.=>"b bit bits",8.=>"B byte bytes");
    for (i, p) in ["K", "M", "G", "T", "P", "E"].iter().enumerate() {
        for (suffix, factor) in [("b", 1.), ("B", 8.)] {
            for (middle, base) in [("", 1000_f64), ("i", 1024_f64)] {
                let name = format!("{p}{middle}{suffix}");
                add(data, factor * base.powi(i as i32 + 1), &name);
            }
        }
    }
    for (alias, name) in [
        ("kB", "KB"),
        ("kb", "Kb"),
        ("kilobyte", "KB"),
        ("megabyte", "MB"),
        ("gigabyte", "GB"),
        ("terabyte", "TB"),
        ("kilobit", "Kb"),
        ("megabit", "Mb"),
        ("gigabit", "Gb"),
    ] {
        units.insert(alias.into(), units[name].clone());
        if alias.len() > 2 {
            units.insert(format!("{alias}s"), units[name].clone());
        }
    }
    units
}
