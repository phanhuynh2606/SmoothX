//! Vietnamese lunar dates using the civil day at UTC+7.
use crate::date::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunar {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub leap: bool,
}

impl Lunar {
    pub fn label(self) -> String {
        use crate::i18n::tr;
        let mut label = format!("{} {}/{}", tr("Lunar"), self.day, self.month);
        if self.leap {
            label.push(' ');
            label.push_str(tr("leap"));
        }
        label
    }

    pub fn cell(self) -> String {
        if self.day == 1 {
            format!("1/{}", self.month)
        } else {
            self.day.to_string()
        }
    }
}

// Days from January 1 to Tết, repeated month (0 if none), then 30-day months as bits.
const YEARS: [(u8, u8, u16); 202] = include!("lunar_years.in");
const FIRST: i32 = 1899;

fn months(year: i32) -> impl Iterator<Item = (u8, bool, Date, u8)> {
    let (offset, leap, bits) = YEARS[(year - FIRST) as usize];
    let mut start = Date::new(year, 1, 1).add(offset.into());
    (0..12 + u8::from(leap != 0)).map(move |i| {
        let repeated = leap != 0 && i >= leap;
        let length = 29 + ((bits >> i) & 1) as u8;
        let month = (i + 1 - u8::from(repeated), repeated && i == leap, start, length);
        start = start.add(length.into());
        month
    })
}

pub fn of(date: Date) -> Option<Lunar> {
    if !(1900..=2100).contains(&date.y) {
        return None;
    }
    let year = if date < months(date.y).next()?.2 { date.y - 1 } else { date.y };
    months(year).find_map(|(month, leap, start, length)| {
        let n = date.days() - start.days();
        (0..length as i64).contains(&n).then_some(Lunar { year, month, day: (n + 1) as u8, leap })
    })
}

/// A missing year means the next occurrence, including today.
pub fn resolve(input: &str, leap: bool, today: Date) -> Option<Date> {
    let mut parts = input.split('/');
    let day: u8 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let year = parts.next();
    let years = match year {
        Some(s) if s.len() == 4 && parts.next().is_none() => {
            let year = s.parse::<i32>().ok()?;
            year..=year
        }
        Some(_) => return None,
        None => of(today)?.year..=2100,
    };
    let explicit = year.is_some();
    years.filter(|y| (FIRST..=2100).contains(y)).find_map(|year| {
        let (_, _, start, length) = months(year).find(|&(m, l, _, _)| (m, l) == (month, leap))?;
        let date = start.add(i64::from(day) - 1);
        ((1..=length).contains(&day) && (1900..=2100).contains(&date.y) && (explicit || date >= today)).then_some(date)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tet_leap_and_vietnamese_new_moon() {
        let tet = Date::new(2026, 2, 17);
        assert_eq!(of(tet), Some(Lunar { year: 2026, month: 1, day: 1, leap: false }));
        assert_eq!(of(tet.add(-1)).unwrap().year, 2025);
        assert_eq!(resolve("1/1", false, tet), Some(tet));
        assert_eq!(resolve("1/1", false, tet.add(1)), Some(Date::new(2027, 2, 6)));
        assert_eq!(resolve("1/6/2025", true, tet), Some(Date::new(2025, 7, 25)));
        assert_eq!(resolve("1/6/2025", false, tet), Some(Date::new(2025, 6, 25)));
        assert_eq!(resolve("1/1/2007", false, tet), Some(Date::new(2007, 2, 17)));
        for bad in ["0/1", "1/13", "1/6/25", "31/1", "30/12/2025", "1/1/2025/1"] {
            assert_eq!(resolve(bad, false, tet), None);
        }
        assert_eq!(resolve("1/6/2026", true, tet), None);
    }

    #[test]
    fn months_are_continuous_and_reversible() {
        let mut next = Date::new(1900, 1, 1);
        while next.y <= 2100 {
            let l = of(next).unwrap();
            assert_eq!(resolve(&format!("{}/{}/{}", l.day, l.month, l.year), l.leap, next), Some(next));
            next = next.add(1);
        }
        assert_eq!(of(next), None);
    }
}
