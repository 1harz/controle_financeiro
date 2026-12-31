use chrono::{Datelike, Days, FixedOffset, Months, NaiveDate, Utc};

/// Horário de Brasília. O Brasil não tem horário de verão desde 2019.
pub fn today() -> NaiveDate {
    let brasilia = FixedOffset::west_opt(3 * 3600).expect("offset válido");
    Utc::now().with_timezone(&brasilia).date_naive()
}

pub fn parse(value: &str) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    (2000..=2100).contains(&date.year()).then_some(date)
}

pub fn iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// Primeiro e último dia do mês "YYYY-MM".
pub fn month_range(month: &str) -> Option<(NaiveDate, NaiveDate)> {
    let first = parse(&format!("{month}-01"))?;
    Some((first, first + Months::new(1) - Days::new(1)))
}

pub fn month_of(date: NaiveDate) -> String {
    date.format("%Y-%m").to_string()
}

/// Soma meses mantendo o dia desejado (31 vira 28/30 quando o mês é menor).
pub fn add_months(date: NaiveDate, months: u32, day: u32) -> NaiveDate {
    let first = date.with_day(1).expect("dia 1 existe") + Months::new(months);
    let last = (first + Months::new(1) - Days::new(1)).day();
    first.with_day(day.clamp(1, last)).expect("dia dentro do mês")
}

/// Traz para o ano mais próximo de hoje uma data cujo ano a pessoa não disse.
pub fn nearest_year(date: NaiveDate, today: NaiveDate) -> NaiveDate {
    [-1, 0, 1]
        .into_iter()
        .filter_map(|shift| date.with_year(today.year() + shift))
        .min_by_key(|d| (*d - today).num_days().abs())
        .unwrap_or(date)
}

/// Próximo dia `day` do mês, contando hoje.
pub fn next_day(day: u32, today: NaiveDate) -> NaiveDate {
    let this_month = add_months(today, 0, day);
    if this_month >= today { this_month } else { add_months(today, 1, day) }
}

pub fn human(date: NaiveDate) -> String {
    let now = today();
    if date == now {
        "hoje".into()
    } else if Some(date) == now.pred_opt() {
        "ontem".into()
    } else {
        date.format("%d/%m/%Y").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soma_meses_respeita_fim_do_mes() {
        let date = parse("2026-01-31").unwrap();
        assert_eq!(iso(add_months(date, 1, 31)), "2026-02-28");
        assert_eq!(iso(add_months(date, 2, 31)), "2026-03-31");
        assert_eq!(iso(add_months(date, 12, 31)), "2027-01-31");
    }

    #[test]
    fn corrige_ano_e_proximo_vencimento() {
        let today = parse("2026-12-31").unwrap();
        let fix = |d: &str| iso(nearest_year(parse(d).unwrap(), today));
        assert_eq!(fix("2025-12-30"), "2026-12-30");
        assert_eq!(fix("2026-01-10"), "2027-01-10");
        assert_eq!(fix("2026-12-05"), "2026-12-05");
        let next = |day| iso(next_day(day, today));
        assert_eq!((next(10), next(31)), ("2027-01-10".into(), "2026-12-31".into()));
        assert_eq!(iso(next_day(31, parse("2026-02-10").unwrap())), "2026-02-28");
    }

    #[test]
    fn intervalo_do_mes() {
        let (a, b) = month_range("2028-02").unwrap();
        assert_eq!((iso(a), iso(b)), ("2028-02-01".into(), "2028-02-29".into()));
        assert!(month_range("2026-13").is_none());
        assert!(month_range("x' OR 1=1").is_none());
    }
}
