//! Utilidades de texto: normalização, telefone e dinheiro.

pub fn digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

/// Minúsculas e sem acentos, para comparar textos em português.
pub fn normalize(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

pub fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// Palavras normalizadas, sem pontuação.
pub fn words(value: &str) -> Vec<String> {
    normalize(value)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Chave de comparação de telefone: DDD + 8 dígitos. O webhook da Meta às vezes omite o nono dígito.
pub fn phone_key(phone: &str) -> String {
    let all = digits(phone);
    let local = if all.starts_with("55") && all.len() >= 12 { &all[2..] } else { &all[..] };
    if local.len() == 11 && local.as_bytes()[2] == b'9' {
        format!("{}{}", &local[..2], &local[3..])
    } else {
        local.to_string()
    }
}

pub fn brl(cents: i64) -> String {
    let abs = cents.unsigned_abs();
    let whole = (abs / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}R$ {grouped},{:02}", abs % 100)
}

/// Converte "20", "R$1.250,90" ou "12.5" em centavos.
pub fn parse_money(token: &str) -> Option<i64> {
    let raw = token.to_lowercase();
    let raw = raw.trim_start_matches("r$").trim_end_matches(['.', ',', '!', '?', ';']);
    if raw.is_empty() || !raw.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let decimal = raw.rfind(',').or_else(|| {
        // Ponto seguido de 3 dígitos é separador de milhar: "1.250".
        raw.rfind('.').filter(|i| raw.len() - i - 1 <= 2)
    });
    let (whole, cents) = match decimal {
        Some(i) => (digits(&raw[..i]), raw[i + 1..].to_string()),
        None => (digits(raw), String::new()),
    };
    if cents.len() > 2 || !cents.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let cents: i64 = format!("{cents:0<2}").parse().ok()?;
    let total = whole.checked_mul(100)?.checked_add(cents)?;
    (total > 0 && total <= crate::finance::MAX_CENTS).then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dinheiro() {
        for (input, cents) in [
            ("20", 2000),
            ("R$20", 2000),
            ("1.250", 125000),
            ("1.250,90", 125090),
            ("12,5", 1250),
            ("12.50", 1250),
            ("300,", 30000),
        ] {
            assert_eq!(parse_money(input), Some(cents), "{input}");
        }
        for input in ["", "pastel", "0", "3x", "1,234", "99999999999999999999"] {
            assert_eq!(parse_money(input), None, "{input}");
        }
        assert_eq!(brl(123456789), "R$ 1.234.567,89");
        assert_eq!(brl(-5), "-R$ 0,05");
    }

    #[test]
    fn telefone_com_e_sem_nono_digito() {
        assert_eq!(phone_key("+55 (61) 99999-1234"), phone_key("556199991234"));
        assert_ne!(phone_key("5561999991234"), phone_key("5511999991234"));
        assert_eq!(phone_key(""), "");
    }
}
