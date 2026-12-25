//! A displayed number, and the arithmetic done on it (C92, C94, C95):
//! exact, and the same in any order.
//!
//! **A number is read once, where the body is read.** What a game
//! displays is a short decimal: over the census's store copy (212,233
//! numbers on 22,721 items, 2026-09-21) none has more than two decimals
//! or ten whole digits. [`reads`] is the rule — at most ten whole digits
//! and four decimals — and the deriver asks it of every number of every
//! line: one it does not read is an unread slot of its line (C93;
//! `derive::Slot`), which is the one failure path evidence has, at the
//! grain the evidence was lost. Nothing downstream meets a number
//! outside the rule, so nothing downstream has a fallback, and no answer
//! depends on the order that a sum happened to overflow in.
//!
//! **Arithmetic is on whole units.** Added as binary floats, 0.1 + 0.2 +
//! 0.3 is 0.6000000000000001 one way round and 0.6 the other, and
//! `sum( … )=0.6` matched one of two items carrying the same lines. A
//! number within the rule is a whole count of hundred-thousandths — four
//! decimals, and one more for the half a ranged pair's mean may end in —
//! which a float holds exactly; units add as integers, and the total is
//! written out as the decimal it is and read as a float the way a typed
//! bound is (dividing a total past 2^53 as a float rounds twice). A
//! comparison needs none of this. A number in a query is held to its own
//! rule ([`query_reads`]) by the parser and by the check every tree
//! passes, so it has at most fifteen significant digits, which a float
//! tells apart from any other such number and gives back unchanged; a
//! total and a bound written as the same decimal are the same float.
//!
//! **Two rules, one for what is displayed and one for what is typed.** A
//! game displays at most four decimals ([`reads`]), and the search's own
//! values carry a fifth: a ranged pair's mean, a percent cut to the units
//! (`properties.rs`). A number in a query is one of those typed back, so
//! its rule is the units' own: ten whole digits and five decimals. A
//! number in a form's box ([`read_box`]) is held to the displayed rule:
//! a form writes the trade site's query object, whose every number the
//! translation holds to it, so a box refuses no number the translation
//! reads; a field with a narrower rule of its own (a weight's four whole
//! digits) is held to it by the translation.
//!
//! **Units are carried, never reconstructed.** A displayed number, or the
//! mean of a ranged pair, becomes units once ([`Exact::of`]), read off the
//! decimal the float prints as — exact for a number within the rule, whose
//! fifteen significant digits a float holds. A total is [`Exact`] from
//! then on: what an item sums to, what a bucket sums those to, what a sort
//! orders by; it becomes a float only where a number is compared or
//! printed. A total's decimal can be longer than a float holds, so a float
//! made of it does not print it back, and units read from that print are
//! wrong — a bucket ended `.99313` where the item said `.9931`, and units
//! read off the float again left nine cancelling totals and `0.0001`
//! summing to `0.00011`.
//!
//! **A fraction is whole numbers, never a float** ([`Ratio`]). The base
//! defence percentile (`pseudo.rs`, C101) works back from a displayed
//! number to the roll behind it — a display divided by an increase and a
//! quality — and asks whether a product lands on an exact half: as floats
//! a product at an exact half lands under it, and the run that wrote the
//! field's expected answers found three items of the owner's copy a float
//! read wrongly (`search/pseudo-stats/README.md`, "The percentile's
//! expected answers"). A displayed number becomes a fraction from its
//! units, once; a product, a quotient and a rounding are of whole
//! numbers, and one the whole numbers cannot hold is none — unread to
//! what asked it, as [`Exact::times`] is, never rounded.

/// The most whole digits and decimals a number may be displayed with.
const WHOLE: usize = 10;
const DECIMALS: usize = 4;
/// The most decimals a number in a query has: the units' own.
const QUERY_DECIMALS: usize = 5;
/// Hundred-thousandths: [`DECIMALS`] and a half.
const UNITS: f64 = 100_000.0;

/// Whether the search reads this number, as written: digits, a point and
/// digits, a sign before them or none, its thousands commas gone — and
/// nothing else: `1e34` is no number the game displays, and read as one
/// it overflowed the units.
pub(crate) fn reads(literal: &str) -> bool {
    reads_within(literal, WHOLE, DECIMALS)
}

/// Whether a number in a query is one the search reads, as written: at
/// most ten whole digits, leading zeroes aside, and five decimals, a sign
/// before them or none, and no exponent. The one test of every number a
/// query holds, typed or sent as a tree, but a weight
/// ([`weight_reads`]); within it a float gives the number back unchanged.
pub(crate) fn query_reads(literal: &str) -> bool {
    reads_within(literal, WHOLE, QUERY_DECIMALS)
}

/// The rule for a number in a query (`query_reads`), in a person's
/// words, for `describe` and for the refusal of a number outside it.
pub const QUERY_RULE: &str =
    "digits with a sign or none and no exponent, at most ten whole and five decimals";

/// The number nearest `literal` (signed digits, a point and digits or
/// none) that [`query_reads`] reads, where rounding it to five decimals,
/// a half away from nothing, gives one; none past ten whole digits, where
/// no number is nearer than another to what was meant. What the refusal
/// of a number outside the rule offers.
pub(crate) fn nearest_query_number(literal: &str) -> Option<crate::tree::Number> {
    let unsigned = literal.strip_prefix('+').unwrap_or(literal);
    let digits = unsigned.strip_prefix('-').unwrap_or(unsigned);
    let whole = digits
        .split_once('.')
        .map_or(digits, |(whole, _)| whole)
        .trim_start_matches('0');
    if whole.len() > WHOLE {
        return None;
    }
    let near = Exact::written(unsigned);
    near.within_rule()
        .then(|| crate::tree::Number::from_f64(near.as_f64()))
}

/// Whether a whole number the deriver reads from a body (`ilvl`,
/// `stackSize`, the `Level` requirement) has at most ten whole digits:
/// the rule every number the search reads keeps, so a count's bucket of
/// it routes by a number a query reads.
pub(crate) fn whole_reads(n: i64) -> bool {
    n.unsigned_abs() < 10u64.pow(WHOLE as u32)
}

/// The most whole digits a weight of a sum of several values has (C215).
const WEIGHT_WHOLE: usize = 4;

/// Whether a weight of a sum of several values (C215) is one the search
/// takes, as written: a number [`reads`] reads, of at most four whole
/// digits — strictly between -10000 and 10000 — and four decimals. The
/// one test of a weight, asked of every weight of a tree at every level,
/// by the parser and by the check every tree passes, before anything
/// multiplies one.
///
/// Why the units never leave `i128` (at most 1.7 × 10^38) under it. A
/// weight is under 10^9 units. A term's value is a field's number, a
/// computed value or a line's sum: under 10^15 units for a number the
/// deriver reads (ten whole digits), and an item's sum of k of them under
/// k × 10^15. A weighed product is made from the two whole counts before
/// the scale is removed, so its intermediate is under 10^9 × k × 10^15 =
/// k × 10^24 units, within `i128` for any k under 10^14 occurrences on
/// one item. A sum of several values is a number the language reads or
/// the item is undecided (`eval::weighed`), so a sum inside a sum is
/// under 10^15 units when it is weighed again: an intermediate under
/// 10^24. A finished sum, and each product in it, is held to under
/// 10^15 units; m terms add to under m × 10^15, within `i128` for any m
/// a query could be written with. So no product, intermediate or sum
/// over terms overflows, and a bucket of `--sum` over weighed sums adds
/// numbers no larger than a number field's.
pub(crate) fn weight_reads(literal: &str) -> bool {
    reads_within(literal, WEIGHT_WHOLE, DECIMALS)
}

/// [`weight_reads`]'s rule in a person's words.
pub const WEIGHT_RULE: &str =
    "at most four whole digits and four decimals, so between -10000 and 10000";

fn reads_within(literal: &str, most_whole: usize, most_decimals: usize) -> bool {
    let digits = literal
        .strip_prefix('+')
        .or_else(|| literal.strip_prefix('-'))
        .unwrap_or(literal);
    let (whole, decimals) = match digits.split_once('.') {
        Some((whole, decimals)) if !decimals.is_empty() => (whole, decimals),
        Some(_) => return false,
        None => (digits, ""),
    };
    let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    !whole.is_empty()
        && all_digits(whole)
        && all_digits(decimals)
        && whole.trim_start_matches('0').len() <= most_whole
        && decimals.len() <= most_decimals
}

/// The rule for a displayed number the search reads (`reads`), in a
/// person's words: what such a number is written as, for a text that
/// tells someone their number is none. A number in a query has its own
/// ([`QUERY_RULE`]).
pub const NUMBER_RULE: &str = "digits, at most ten whole and four decimal";

/// A number as the search reads one written: `literal` under the rule
/// (at most ten whole digits and four decimals, this module's doc), read
/// as the parser reads a typed bound, and none for a literal outside it:
/// the translation's reader of a number the site sent, as its JSON prints
/// it, and a form's through [`read_box`].
pub(crate) fn read_number(literal: &str) -> Option<crate::tree::Number> {
    reads(literal)
        .then(|| literal.parse::<f64>().ok())
        .flatten()
        .map(crate::tree::Number::from_f64)
}

/// A number a person typed in a form's box, read under the displayed rule
/// (`reads`, [`NUMBER_RULE`]) as the text typed, before any float is
/// made: digits with a sign or none, and a point and digits or none, are
/// held to the rule as written, so `84.000000000000001` is refused where
/// its float would be 84. A box may leave either side of the point empty
/// (`.5`, `1.`), which is nought there. An exponent form (`1e3`) is the
/// exception: it is the float it denotes, and that float's text as a JSON
/// number prints is held to the rule, as a pasted search's number is (the
/// translation's module doc). None for any other text and any number
/// outside the rule. It checks the syntax of a number and the displayed
/// rule's limits, nothing of the field the box is for: a field's own
/// narrower rule, a weight's four whole digits, is applied by the
/// translation, which says it in words. The one reader of a form's number
/// box, the window's (C46).
pub fn read_box(text: &str) -> Option<crate::tree::Number> {
    if text.contains(['e', 'E']) {
        let float = text.parse::<f64>().ok()?;
        return serde_json::Number::from_f64(float).and_then(|json| read_number(&json.to_string()));
    }
    let (sign, digits) = text.split_at(usize::from(text.starts_with(['+', '-'])));
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && decimals.is_empty() {
        return None;
    }
    let whole = if whole.is_empty() { "0" } else { whole };
    let point = if decimals.is_empty() { "" } else { "." };
    read_number(&format!("{sign}{whole}{point}{decimals}"))
}

/// A number in whole units: a displayed number, a mean, or a total of
/// them. Ordered and added as the integer it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Exact(i128);

impl Exact {
    /// A displayed number, or a mean of two, in units: the one place a
    /// float becomes units.
    pub fn of(value: f64) -> Exact {
        Exact::written(&value.to_string())
    }

    /// A displayed number as written, and none where [`reads`] does not
    /// read it.
    pub fn read(text: &str) -> Option<Exact> {
        reads(text).then(|| Exact::written(text))
    }

    /// Digits, a point and digits or none, a sign before them or none.
    fn written(text: &str) -> Exact {
        match text.strip_prefix('-') {
            Some(rest) => Exact(-units_of(rest)),
            None => Exact(units_of(text)),
        }
    }

    pub fn as_f64(self) -> f64 {
        read_back(self.0)
    }

    /// The sum; nothing sums to zero.
    pub fn sum(values: impl IntoIterator<Item = Exact>) -> Exact {
        Exact(values.into_iter().map(|e| e.0).sum())
    }

    /// This many halves of the number: a weight of the totals table (C94)
    /// is a whole number or a half, and units hold the half of a displayed
    /// number, a sum of them or a count exactly — each is a whole count of
    /// ten units — and not the half of a mean, which the table refuses a
    /// half weight on (`totals.rs`).
    pub fn halved(self, halves: i64) -> Exact {
        Exact(self.0 * i128::from(halves) / 2)
    }

    /// The mean of two totals, a ranged total's `avg`: exact while both are
    /// whole counts of ten units, which whole weights on displayed numbers
    /// keep them (`totals.rs`).
    pub fn mid(self, other: Exact) -> Exact {
        Exact((self.0 + other.0) / 2)
    }

    /// The product of two displayed numbers — a weapon's attacks per second
    /// and the mean of its damage (`pseudo.rs`, C101) — where it is a whole
    /// count of units, and none where it is not: a product may need more
    /// decimals than a sum, and one the units cannot hold is unread to what
    /// asked it, never rounded (the game displays at most two decimals on
    /// either, so no displayed weapon meets it).
    pub fn times(self, other: Exact) -> Option<Exact> {
        let units = UNITS as i128;
        let product = self.0.checked_mul(other.0)?;
        (product % units == 0).then_some(Exact(product / units))
    }

    /// The sum of two, and none where the units cannot hold it.
    pub fn plus(self, other: Exact) -> Option<Exact> {
        self.0.checked_add(other.0).map(Exact)
    }

    /// Whether this is a number a query reads ([`query_reads`]): at most
    /// ten whole digits, the most a weighed sum or its product may be
    /// (C215); units have the rule's five decimals.
    pub fn within_rule(self) -> bool {
        self.0.unsigned_abs() < 10u128.pow((WHOLE + 5) as u32)
    }
}

/// A fraction of whole numbers, in lowest terms, its denominator above
/// nothing (the module doc). Every operation is exact, or none where the
/// whole numbers cannot hold the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    /// A fraction; none where the denominator is nothing.
    pub fn new(num: i128, den: i128) -> Option<Ratio> {
        if den == 0 {
            return None;
        }
        let divisor = gcd(num, den);
        let (num, den) = (num / divisor, den / divisor);
        if den < 0 {
            Some(Ratio {
                num: num.checked_neg()?,
                den: den.checked_neg()?,
            })
        } else {
            Some(Ratio { num, den })
        }
    }

    pub fn whole(n: i128) -> Ratio {
        Ratio { num: n, den: 1 }
    }

    /// A displayed number, a mean or a total, from its units: the one
    /// place units become a fraction.
    pub fn of(exact: Exact) -> Ratio {
        // the units of one are above nothing, so this is always a fraction
        Ratio::new(exact.0, UNITS as i128).unwrap_or(Ratio::whole(0))
    }

    pub fn plus(self, other: Ratio) -> Option<Ratio> {
        let num = self
            .num
            .checked_mul(other.den)?
            .checked_add(other.num.checked_mul(self.den)?)?;
        Ratio::new(num, self.den.checked_mul(other.den)?)
    }

    pub fn minus(self, other: Ratio) -> Option<Ratio> {
        self.plus(Ratio {
            num: other.num.checked_neg()?,
            den: other.den,
        })
    }

    pub fn times(self, other: Ratio) -> Option<Ratio> {
        // cross-reduced first, so that a product that fits is not lost to
        // an intermediate that does not
        let (a, b) = (gcd(self.num, other.den), gcd(other.num, self.den));
        Ratio::new(
            (self.num / a).checked_mul(other.num / b)?,
            (self.den / b).checked_mul(other.den / a)?,
        )
    }

    /// The quotient; none where the divisor is nothing.
    pub fn over(self, other: Ratio) -> Option<Ratio> {
        self.times(Ratio::new(other.den, other.num)?)
    }

    /// Whether the fraction is above nothing.
    pub fn positive(self) -> bool {
        self.num > 0
    }

    /// The largest whole number not above the fraction.
    pub fn floor(self) -> i128 {
        self.num.div_euclid(self.den)
    }

    /// The smallest whole number not below the fraction.
    pub fn ceil(self) -> i128 {
        // a remainder under `div_euclid` is never below nothing
        self.floor() + i128::from(self.num.rem_euclid(self.den) != 0)
    }

    /// The fraction rounded to a whole number, an exact half up: none
    /// where the whole numbers cannot hold the step.
    pub fn half_up(self) -> Option<i128> {
        Some(self.plus(Ratio::new(1, 2)?)?.floor())
    }
}

/// The greatest common divisor, above nothing: one where both are nothing.
fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    // a divisor of an `i128` other than its minimum fits; the minimum's
    // own magnitude does not, and is divided by nothing
    i128::try_from(a).ok().filter(|d| *d > 0).unwrap_or(1)
}

impl Exact {
    /// A whole number, in units; none where the units cannot hold it.
    pub fn whole(n: i128) -> Option<Exact> {
        n.checked_mul(UNITS as i128).map(Exact)
    }

    /// The whole number this is, and none where it has a fraction.
    pub fn as_whole(self) -> Option<i128> {
        let units = UNITS as i128;
        (self.0 % units == 0).then_some(self.0 / units)
    }

    /// A fraction cut toward nothing to the units — a gem's experience as
    /// a percent of its level's (`properties.rs`), so that a number short
    /// of a whole is never read as it; none where the units cannot hold
    /// it.
    pub fn cut(ratio: Ratio) -> Option<Exact> {
        let scaled = ratio.num.checked_mul(UNITS as i128)?;
        // toward nothing: `/` truncates, as `floor` does not below it
        Some(Exact(scaled / ratio.den))
    }
}

/// Unsigned digits, a point and digits or none, in units: five places,
/// the sixth rounding up.
fn units_of(digits: &str) -> i128 {
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    let whole: i128 = whole.parse().unwrap_or(0);
    // five places, the sixth rounding up: a half is whole in units
    let mut frac: i128 = 0;
    for (i, digit) in decimals.bytes().take(6).enumerate() {
        let d = i128::from(digit - b'0');
        if i < 5 {
            frac = frac * 10 + d;
        } else if d >= 5 {
            frac += 1;
        }
    }
    let places = decimals.len().min(5);
    frac *= 10i128.pow((5 - places) as u32);
    whole * (UNITS as i128) + frac
}

fn read_back(units: i128) -> f64 {
    // units a float holds exactly, divided by the units of one, round once
    // to the float nearest the decimal, which is what its text parses to
    // (`reading_back_is_the_decimals_text_parsed`)
    if units.unsigned_abs() <= 1 << f64::MANTISSA_DIGITS {
        return units as f64 / UNITS;
    }
    let sign = if units < 0 { "-" } else { "" };
    let (units, one) = (units.unsigned_abs(), UNITS as u128);
    format!("{sign}{}.{:05}", units / one, units % one)
        .parse()
        .unwrap_or(f64::NAN)
}

/// The mean of a ranged pair.
pub(crate) fn mean(low: f64, high: f64) -> f64 {
    Exact::of(low).mid(Exact::of(high)).as_f64()
}

#[cfg(test)]
mod tests {
    use super::{
        Exact, Ratio, mean, nearest_query_number, query_reads, read_back, read_box, read_number,
        reads,
    };
    use crate::tree::Number;

    /// The sum of displayed numbers, as a float to compare: each's units
    /// added (`eval::Added`).
    fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
        Exact::sum(values.into_iter().map(Exact::of)).as_f64()
    }

    #[test]
    fn a_sum_is_the_decimal_sum_in_any_order() {
        assert_eq!(sum([0.1, 0.2, 0.3]), 0.6);
        assert_eq!(sum([0.3, 0.2, 0.1]), 0.6);
        assert_eq!(sum([]), 0.0);
        assert_eq!(sum([-0.1, 0.1]), 0.0);
        assert_eq!(sum([95.0, -5.0, 0.25]), 90.25);
        assert_eq!(mean(0.1, 0.2), 0.15);
        assert_eq!(mean(3.0, 10.0), 6.5);
        assert_eq!(mean(-0.1, -0.2), -0.15);
        assert_eq!(mean(0.0001, 0.0002), 0.00015);
        // the rule's edge, exactly: ten whole digits and four decimals
        let edge = 9999999999.9999;
        assert_eq!(sum([edge, -edge, 0.0001]), 0.0001);
        assert_eq!(sum([edge, 0.0001, -edge]), 0.0001);
        assert_eq!(sum([edge, edge]), 19999999999.9998);
        // past what a float holds exactly, the total is still read once
        assert_eq!(sum([9999999999.9997; 19]), 189999999999.9943);
        assert_eq!(sum([-9999999999.9997; 19]), -189999999999.9943);
        // a total added again — a bucket's sum of item totals — is exact
        // as units, where a float of it is not: nine means of large
        // pairs, their negatives, and a ten-thousandth, split over two
        // totals or one
        let total = Exact::sum([Exact::of(9999999999.9997); 23]);
        assert_eq!(total.as_f64(), 229999999999.9931);
        assert_eq!(Exact::sum([total, total]).as_f64(), 459999999999.9862);
        let up = Exact::sum([Exact::of(mean(9999999999.9997, 9999999999.9998)); 9]);
        let down = Exact::sum(
            [Exact::of(mean(-9999999999.9997, -9999999999.9998)); 9]
                .into_iter()
                .chain([Exact::of(0.0001)]),
        );
        assert_eq!(Exact::sum([up, down]).as_f64(), 0.0001);
        // a float of `up` cannot print its five decimals back
        assert_ne!(Exact::of(up.as_f64()), up);
        assert_eq!(sum([0.5, 0.25]), 0.75);
        assert_eq!(sum([1e-5]), 0.00001);
        assert_eq!(sum([84.0, 70.0]), 154.0);
    }

    /// A number read back from its units is the float its decimal's text
    /// parses to, at the edge of what a float holds whole and on each side
    /// of it, and over a spread of units between.
    #[test]
    fn reading_back_is_the_decimals_text_parsed() {
        let text = |units: i128| {
            let sign = if units < 0 { "-" } else { "" };
            let (units, one) = (units.unsigned_abs(), 100_000u128);
            format!("{sign}{}.{:05}", units / one, units % one)
                .parse::<f64>()
                .unwrap_or(f64::NAN)
        };
        let edge = 1i128 << f64::MANTISSA_DIGITS;
        let mut units: Vec<i128> = (-3..=3).flat_map(|d| [edge + d, d]).collect();
        let mut next = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..200_000 {
            next = next.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let width = next % 54;
            let u = i128::from((next >> 8) & ((1u64 << width) - 1).max(1));
            units.extend([u, -u]);
        }
        for u in units {
            assert_eq!(read_back(u).to_bits(), text(u).to_bits(), "{u} units");
        }
    }

    /// A weight is applied in halves and stays exact on what the table
    /// admits a half on; a ranged total's mean and a product are exact in
    /// units where the game's decimals allow, and said so where not.
    #[test]
    fn a_weight_a_mean_and_a_product_are_exact_in_units() {
        assert_eq!(Exact::of(9.0).halved(1).as_f64(), 4.5);
        assert_eq!(Exact::of(9.0).halved(2).as_f64(), 9.0);
        assert_eq!(Exact::of(20.0).halved(6).as_f64(), 60.0);
        assert_eq!(Exact::of(0.0001).halved(1).as_f64(), 0.00005);
        assert_eq!(Exact::of(-9.0).halved(1).as_f64(), -4.5);
        assert_eq!(Exact::of(59.0).mid(Exact::of(88.0)).as_f64(), 73.5);
        assert_eq!(Exact::of(0.1).mid(Exact::of(0.2)).as_f64(), 0.15);
        let times = |a: f64, b: f64| Exact::of(a).times(Exact::of(b)).map(Exact::as_f64);
        assert_eq!(times(73.5, 1.25), Some(91.875));
        assert_eq!(times(225.5, 1.25), Some(281.875));
        assert_eq!(times(0.0001, 0.5), Some(0.00005));
        // six decimals do not fit the units: no product, never a rounding
        // (rounded, 0.000025 read as 0.00003)
        assert_eq!(times(0.0001, 0.25), None);
        assert_eq!(times(0.0001, 0.1), Some(0.00001));
        // the rule's largest number squared is within i128 and exact
        assert_eq!(times(9999999999.9999, 2.0), Some(19999999999.9998));
        assert!(times(9999999999.9999, 9999999999.9999).is_none());
        // a sum past the units is none, never a wrapped number
        assert_eq!(Exact::of(0.1).plus(Exact::of(0.2)), Some(Exact::of(0.3)));
        assert_eq!(Exact(i128::MAX).plus(Exact::of(0.00001)), None);
        // the largest weight times the largest whole number the rule reads
        // is decided, its intermediate far inside `i128` (`weight_reads`)
        assert_eq!(
            Exact::of(9999.9999).times(Exact::of(9999999999.0)),
            Some(Exact(9_999_999_899_000_000_010))
        );
        assert!(!Exact(9_999_999_899_000_000_010).within_rule());
        assert!(Exact::of(9999999999.9999).within_rule());
        assert!(Exact::of(-9999999999.9999).within_rule());
        assert!(!Exact::of(10000000000.0).within_rule());
    }

    /// A fraction is exact where a float is not: the product the field's
    /// expected answers met, a display at an exact half, lands on the
    /// half; rounding is half up, below nothing too; what the whole
    /// numbers cannot hold is none.
    #[test]
    fn a_fraction_is_exact_and_an_exact_half_rounds_up() {
        let of = |n: f64| Ratio::of(Exact::of(n));
        // roll 45 at quality 10: 45 × 1.10 = 49.5, an exact half
        let display = Ratio::whole(45)
            .times(
                of(1.0)
                    .plus(of(10.0).over(Ratio::whole(100)).unwrap())
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(display, Ratio::new(99, 2).unwrap());
        assert_eq!(display.half_up(), Some(50));
        assert_eq!((display.floor(), display.ceil()), (49, 50));
        // 0.1 + 0.2 is 0.3, and a third is a third
        assert_eq!(of(0.1).plus(of(0.2)), Some(of(0.3)));
        assert_eq!(Ratio::new(2, 6), Ratio::new(1, 3));
        assert_eq!(Ratio::new(1, -2), Ratio::new(-1, 2));
        assert_eq!(Ratio::new(1, 0), None);
        assert_eq!(of(1.0).over(Ratio::whole(0)), None);
        // below nothing: the floor is the whole number below, and a half
        // rounds up, toward nothing
        let below = Ratio::new(-5, 2).unwrap();
        assert_eq!((below.floor(), below.ceil()), (-3, -2));
        assert_eq!(below.half_up(), Some(-2));
        assert_eq!(Ratio::new(-7, 2).unwrap().half_up(), Some(-3));
        assert_eq!(Ratio::new(-25, 1).unwrap().half_up(), Some(-25));
        assert_eq!(of(18.75).half_up(), Some(19));
        assert_eq!(of(12.5).minus(of(0.5)), Some(Ratio::whole(12)));
        assert!(of(0.0001).positive() && !of(0.0).positive() && !of(-1.0).positive());
        // past the whole numbers: none, never a wrapped number
        let large = Ratio::whole(i128::MAX);
        assert_eq!(large.plus(Ratio::whole(1)), None);
        assert_eq!(large.times(Ratio::whole(2)), None);
        assert_eq!(
            large.times(Ratio::new(1, 2).unwrap()).map(Ratio::floor),
            Some(i128::MAX / 2)
        );
        assert_eq!(Exact::whole(53).map(Exact::as_f64), Some(53.0));
        assert_eq!(Exact::whole(-25).map(Exact::as_f64), Some(-25.0));
        assert_eq!(Exact::whole(i128::MAX), None);
    }

    #[test]
    fn the_rule_is_ten_whole_digits_and_four_decimals() {
        for read in [
            "0",
            "95",
            "+95",
            "-5",
            "0.0001",
            "9999999999.9999",
            "0009999999999",
        ] {
            assert!(reads(read), "{read}");
            assert!(read_number(read).is_some(), "{read}");
        }
        for unread in [
            "10000000000",
            "0.00001",
            "+10000000000000000000000000000",
            // no number the game displays: read as one, `1e34` overflowed
            // the units
            "1e34",
            "inf",
            "NaN",
            "1.",
            ".5",
            "",
            "+-5",
            "1 000",
        ] {
            assert!(!reads(unread), "{unread}");
            assert_eq!(read_number(unread), None, "{unread}");
        }
        // what it reads, it reads as the parser reads a typed bound
        assert_eq!(read_number("+95"), Some(Number::Int(95)));
        assert_eq!(read_number("7.50"), Some(Number::Float(7.5)));
        assert_eq!(read_number("1.0"), Some(Number::Int(1)));
        // a form's box: its text is held to the rule as typed, before any
        // float is made; an exponent form is the float it denotes, held
        // by its printed text; a side of the point left empty is nought
        for (typed, is) in [
            ("84", Number::Int(84)),
            ("+95", Number::Int(95)),
            ("1.0000", Number::Int(1)),
            ("-9999999999.9999", Number::Float(-9_999_999_999.999_9)),
            (".5", Number::Float(0.5)),
            ("-.5", Number::Float(-0.5)),
            ("1.", Number::Int(1)),
            ("1e3", Number::Int(1000)),
            ("2.5E-1", Number::Float(0.25)),
            ("1e-4", Number::Float(0.0001)),
        ] {
            assert_eq!(read_box(typed), Some(is), "{typed}");
        }
        for unread in [
            "84.000000000000001",
            "1.00000000000000001",
            "1.00000",
            "12345678901",
            "1e10",
            "1e-5",
            "1e999",
            "inf",
            "NaN",
            "",
            ".",
            "-",
            "+-5",
            "1..5",
            "1 000",
            "2,5",
        ] {
            assert_eq!(read_box(unread), None, "{unread}");
        }
    }

    /// A number in a query has the units' fifth decimal beside the
    /// displayed rule's ten whole digits, and the nearest number it reads
    /// is the literal rounded to five decimals, or the edge on its side.
    #[test]
    fn a_number_in_a_query_is_ten_whole_digits_and_five_decimals() {
        for read in ["33.33333", "-9999999999.99999", "00000000001", "+0.00001"] {
            assert!(query_reads(read), "{read}");
        }
        for unread in ["0.000001", "10000000000", "1e3", "84.000000000000001"] {
            assert!(!query_reads(unread), "{unread}");
        }
        // a pair's mean, the search's own fifth decimal, at the edge of the
        // displayed rule: printed, it is one a query reads
        let edge =
            crate::print::number_text(Number::from_f64(mean(9999999999.9997, 9999999999.9998)));
        assert_eq!(edge, "9999999999.99975");
        assert!(query_reads(&edge), "{edge}");
        for (literal, nearest) in [
            ("84.000000000000001", Some(Number::Int(84))),
            ("1.000005", Some(Number::Float(1.00001))),
            ("-1.000004", Some(Number::Int(-1))),
            (
                "9999999999.999994",
                Some(Number::Float(9_999_999_999.999_99)),
            ),
            ("9999999999.999995", None),
            ("-12345678901", None),
            ("0.000001", Some(Number::Int(0))),
            ("-0.000001", Some(Number::Int(0))),
        ] {
            assert_eq!(nearest_query_number(literal), nearest, "{literal}");
        }
    }
}
