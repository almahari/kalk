# Kalk engine

Each call to `Engine::evaluate` reads a notebook from top to bottom with fresh
variables and history. Results line up with `text.split('\n')`, including the
last empty line. An error affects only its own line. A failed assignment keeps
the previous binding.

Run `cargo run -p kalk-engine --example notebook` for a working example using
[these shareable definitions](examples/definitions.txt). Run the tests with
`cargo test -p kalk-engine`.

## A notebook

```text
Project budget
hours worked = 24
hourly rate = 85
subtotal = hours worked * hourly rate  # 2040
20% of subtotal                        # 408
subtotal + ans                         # 2448

trip length = 2 km
trip length + 500 m in m
100 USD to EUR
today + 3 days
time in Tokyo
```

- Blank lines and ordinary headings produce an empty string. Use a leading
  `#`, `//` or `;` to force a note, especially for text containing operators
  or calendar phrases. Both `#` and `//` also start inline comments.
- Assign with `=`. Names ignore case and repeated spaces. Use up to 12 words,
  each starting with a letter or underscore, followed by letters, underscores
  or digits. The words `percent`, `of`, `off`, `on` and `mod` are operators.
  Constants and previous-result names are reserved.
- `ans`, `prev`, `previous`, `previous result` and `last` recall the most recent
  successful calculation, including quantities. Notes and errors leave it intact.
- `sum` or `total`, `avg` or `average` or `mean`, `min`, `max` and `count` use all
  earlier scalar results, including assignments and earlier aggregate lines.
  Blank lines preserve history. These names also accept empty parentheses.
  Assigning a variable with the same name shadows that aggregate. With arguments,
  `sum(10, 20, 30)` and similar calls operate only on the supplied values.
- After substituting known names, Kalk tries calendar expressions, then quantities
  and conversions, then arithmetic. Dates and quantities are reused in their
  displayed form, so precision follows the source evaluator. Numeric variables
  retain their floating-point precision. Use `configure(definitions, false)` for
  offline rates. `rate_status()` reports the units provider's status.

## Arithmetic

Use decimal or scientific notation such as `1_000`, `.5` and `1.5e-3`.
Multiplication is explicit. Parentheses group expressions. Postfix factorial
and percentages bind first, then right-associative powers (`^` or `**`),
unary signs, `of` / `off` / `on`, multiplication / division / `mod`, then
addition and subtraction. Unicode `×`, `·`, `÷` and `−` work too.
Factorial accepts integers from 0 through 170.

| Expression | Result |
| --- | --- |
| `20%` | 0.2 |
| `20 percent of 150` | 30 |
| `150 - 20%` or `20% off 150` | 120 |
| `150 + 20%` or `20% on 150` | 180 |
| `100 + 10% + 10%` | 121 |
| `-2^2` | -4 |

A percentage on the right of addition or subtraction applies to the left
operand. A binding like `tax = 10%` preserves this behavior in `price + tax`.
Multiplication or division treats the percentage as its decimal fraction.

Constants include `pi` (`π`), `tau` (`τ`) and `e`. Functions take comma-separated
arguments in parentheses.

- Use `abs`, `sqrt`, `cbrt`, `pow(x,y)`, `hypot(x,y)`, `exp`, `ln`, `log2`,
  `log10`, `log(x)` (base 10) or `log(x,base)`.
- Use `floor`, `ceil`, `round(x)`, `round(x,places)`, `mod(x,y)` and
  `clamp(x,low,high)`.
- Trigonometry uses radians. Try `sin(rad(30))`, `cos`, `tan`, `asin`, `acos`,
  `atan`, `atan2(y,x)`, `deg` / `degrees` and `rad` / `radians`.

## Shareable formula plugins

Pass plain text to `Engine::configure`. A successful call replaces the prior
definitions. Use one definition per line.

```text
unit box = 12 kg
fn double(x) = x * 2
fn area(radius) = pi * radius^2
fn invoice(hours, rate) = hours * rate + 10%
```

Try `2 box in kg` (24 kg) or `invoice(4, 50)` (220). Functions accept up to 32
single-word parameters. Bodies can use parameters, constants, numeric functions
and other formulas, including forward references. They cannot read notebook
variables or history, run scripts or access files. Configuration rejects
unknown names, bad argument counts, duplicate functions and recursion.
Numeric evaluation uses finite double-precision values. To bound work, each
math expression allows 512 tokens and 48 nesting levels. Each line has a
budget of 20,000 math instructions and 32 nested formula calls.

## Inline CSV tables

```text
#table1
width,height
12,34
56,25
#endtable

area = table1[1].width * table1[1].height
i = 2
second = table1[i].width * table1[i].height
```

The first data row is row 1, so the areas are 408 and 1400. Place the table
before calculations that use it. Names are case-insensitive and must start
with a letter or underscore, followed by letters, digits or underscores.
Use distinct column names and the same number of fields in every row.
Quote fields containing commas. Text fields are allowed, but calculations
can only read finite numbers. Use a positive integer or a numeric variable
as the index. A later block with the same name replaces the previous one.
Use a space after the hash for ordinary headings.
