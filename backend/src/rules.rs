//! Interpretação sem IA: comandos diretos, o formato curto do dia a dia ("20 reais pastel saida")
//! e o plano B para quando o Gemini estiver fora do ar ou sem cota.

use crate::{
    ai::{Item, Question, Reading},
    dates,
    finance::{Category, Source},
    text::{capitalize, normalize, parse_money, words},
};

const KEYWORDS: &[(&str, &str)] = &[
    ("Alimentação", "comida alimentacao lanche almoco jantar janta cafe mercado supermercado padaria pao pizza hamburguer pastel restaurante ifood marmita refeicao sorvete acai acougue salgado coxinha refrigerante"),
    ("Transporte", "transporte uber 99 taxi onibus metro gasolina combustivel etanol alcool diesel estacionamento pedagio passagem oficina"),
    ("Moradia", "moradia aluguel condominio iptu"),
    ("Contas", "contas luz energia agua internet telefone celular gas"),
    ("Lazer", "lazer cinema jogo jogos show bar cerveja viagem festa"),
    ("Saúde", "saude remedio farmacia medico dentista consulta exame academia"),
    ("Compras", "compras roupa tenis sapato presente"),
    ("Educação", "educacao curso livro faculdade escola"),
    ("Assinaturas", "assinaturas assinatura netflix spotify"),
    ("Materiais e ferramentas", "material materiais ferramenta ferramentas peca pecas tubo cobre compressor"),
    ("Tecnologia", "tecnologia vps servidor hospedagem dominio software computador notebook teclado mouse monitor"),
    ("Salário", "salario"),
    ("Vendas", "venda vendas vendi"),
    ("Serviços", "servico servicos instalacao manutencao"),
];

const OUT: &[&str] = &["saida", "gastei", "paguei", "comprei", "gasto", "despesa"];
const IN: &[&str] = &["entrada", "recebi", "ganhei", "ganho", "entrou", "vendi", "recebeu"];
/// Palavras que pedem interpretação de verdade; com elas o atalho sem IA não vale.
const COMPLEX: &[&str] = &[
    "e", "x", "vezes", "vez", "parcela", "parcelas", "parcelado", "todo", "toda", "todos", "mes", "mensal", "dia",
    "amanha", "anteontem", "segunda", "terca", "quarta", "quinta", "sexta", "sabado", "domingo", "semana", "passada",
    "passado", "nao", "verdade", "era", "foi", "cartao", "mil", "quanto", "tirei", "cada",
];
const FILLER: &[&str] =
    &["reais", "real", "conto", "contos", "r", "de", "do", "da", "no", "na", "com", "em", "um", "uma", "para", "pra", "meu"];

pub fn command(message: &str) -> Option<&'static str> {
    match words(message).join(" ").as_str() {
        "desfazer" | "desfaz" | "apagar ultimo" | "apaga o ultimo" | "cancelar ultimo" => Some("desfazer"),
        "ajuda" | "menu" | "oi" | "ola" | "bom dia" | "boa tarde" | "boa noite" | "comandos" => Some("ajuda"),
        "link" | "site" | "painel" | "dashboard" | "link do site" | "manda o link" => Some("link"),
        _ => None,
    }
}

/// Decide se a mensagem de um leitor (que também fala com o maxfrio) é sobre dinheiro.
/// Na dúvida responde não, e o maxfrio segue o atendimento normal.
pub fn viewer_question(message: &str, owner: &str, sources: &[Source]) -> bool {
    const AGENDA: &[&str] = &[
        "remarcar", "remarca", "agendar", "agenda", "agendamento", "cliente", "concluido", "cancelar", "cancela",
        "visita", "tecnico", "endereco",
    ];
    const STRONG: &[&str] = &["gastos", "despesas", "financeiro"];
    const MONEY: &[&str] = &[
        "quanto", "saldo", "gasto", "gastou", "entrada", "entradas", "entrou", "saida", "saidas", "saiu", "despesa",
        "recebeu", "dinheiro", "caixa", "resumo",
    ];
    let list = words(message);
    let has = |options: &[&str]| list.iter().any(|w| options.contains(&w.as_str()));
    if has(AGENDA) {
        return false;
    }
    let first_name = words(owner).into_iter().next().unwrap_or_default();
    let mentions = list.contains(&first_name) || find_source(&list, sources).is_some();
    has(STRONG) || (mentions && has(MONEY))
}

/// Encontra uma fonte citada e as posições das palavras dela. Aceita "max frio" para "MaxFrio".
fn find_source<'a>(list: &[String], sources: &'a [Source]) -> Option<(&'a Source, usize, usize)> {
    sources.iter().find_map(|source| {
        let name = words(&source.name).concat();
        (0..list.len()).find_map(|start| {
            (1..=3.min(list.len() - start))
                .find(|len| list[start..start + len].concat() == name)
                .map(|len| (source, start, len))
        })
    })
}

fn find_category<'a>(list: &[String], categories: &'a [Category], kind: Option<&str>) -> Option<&'a Category> {
    let allowed = |c: &&Category| kind.is_none_or(|k| c.kind == k);
    let by_name = categories
        .iter()
        .filter(allowed)
        .find(|c| c.name != "Outros" && list.contains(&normalize(&c.name)));
    by_name.or_else(|| {
        KEYWORDS
            .iter()
            .filter(|(_, keys)| keys.split(' ').any(|k| list.iter().any(|w| w == k)))
            .find_map(|(name, _)| categories.iter().filter(allowed).find(|c| c.name == *name))
    })
}

/// Lê "valor + descrição + tipo". O segundo item diz se a leitura é segura para dispensar a IA.
fn entry(message: &str, sources: &[Source], categories: &[Category]) -> Option<(Item, bool)> {
    let original: Vec<&str> = message.split_whitespace().collect();
    let list: Vec<String> = original.iter().map(|w| words(w).concat()).collect();
    let mut used = vec![false; list.len()];

    let amounts: Vec<(usize, i64)> =
        original.iter().enumerate().filter_map(|(i, w)| parse_money(w).map(|v| (i, v))).collect();
    let &(position, cents) = amounts.first()?;
    used[position] = true;

    let kind_at = list.iter().position(|w| OUT.contains(&w.as_str()) || IN.contains(&w.as_str()));
    let kind = kind_at.map(|i| if IN.contains(&list[i].as_str()) { "entrada" } else { "saida" });
    if let Some(i) = kind_at {
        used[i] = true;
    }
    let source = find_source(&list, sources);
    if let Some((_, start, len)) = source {
        used[start..start + len].fill(true);
    }
    let mut payment = None;
    let mut date = None;
    for (i, word) in list.iter().enumerate() {
        let after_my = i > 0 && list[i - 1] == "meu";
        match word.as_str() {
            "dinheiro" if after_my => used[i] = true,
            "pix" | "dinheiro" | "debito" | "credito" | "boleto" => {
                payment = Some(word.clone());
                used[i] = true;
            }
            "hoje" => used[i] = true,
            "ontem" => {
                date = dates::today().pred_opt().map(dates::iso);
                used[i] = true;
            }
            _ => {}
        }
    }

    // Conectivos só saem das pontas: "pão de queijo" continua inteiro.
    let mut kept: Vec<usize> = (0..list.len()).filter(|i| !used[*i] && !list[*i].is_empty()).collect();
    while kept.first().is_some_and(|i| FILLER.contains(&list[*i].as_str())) {
        kept.remove(0);
    }
    while kept.last().is_some_and(|i| FILLER.contains(&list[*i].as_str())) {
        kept.pop();
    }
    let mut description = kept.iter().map(|i| original[*i]).collect::<Vec<_>>().join(" ");
    let category =
        find_category(&list, categories, kind.map(|k| if k == "entrada" { "in" } else { "out" }));
    let income = kind == Some("entrada");
    if description.is_empty() {
        let label = if income { "Entrada" } else { "Saída" };
        description = source.map_or(label.into(), |(s, ..)| format!("{label} {}", s.name));
    }
    let description = capitalize(&description);

    let explicit = kind_at.is_some_and(|i| matches!(list[i].as_str(), "entrada" | "saida"));
    let safe = explicit
        && amounts.len() == 1
        && !message.contains('?')
        && (income || category.is_some())
        && !list.iter().enumerate().any(|(i, w)| {
            COMPLEX.contains(&w.as_str())
                || (i != position && w.chars().any(|c| c.is_ascii_digit()) && !used[i])
        });
    Some((
        Item {
            tipo: Some(kind.unwrap_or("saida").into()),
            valor: Some(cents as f64 / 100.0),
            descricao: Some(description),
            fonte: source.map(|(s, ..)| s.name.clone()),
            categoria: category.map(|c| c.name.clone()),
            data: date,
            pagamento: payment,
            ..Default::default()
        },
        safe,
    ))
}

fn registering(item: Item) -> Reading {
    Reading { intencao: "registrar".into(), lancamentos: vec![item], ..Default::default() }
}

/// Atalho para o formato curto e inequívoco: responde na hora e não gasta cota da IA.
pub fn fast(message: &str, sources: &[Source], categories: &[Category]) -> Option<Reading> {
    entry(message, sources, categories).filter(|(_, safe)| *safe).map(|(item, _)| registering(item))
}

/// Plano B quando a IA não respondeu.
pub fn fallback(message: &str, sources: &[Source], categories: &[Category]) -> Option<Reading> {
    const ASKING: &[&str] =
        &["quanto", "quantos", "quais", "qual", "saldo", "gastos", "despesas", "entradas", "saidas", "resumo", "limites"];
    let list = words(message);
    let has = |options: &[&str]| list.iter().any(|w| options.contains(&w.as_str()));
    if message.contains('?') || has(ASKING) {
        let metric = if has(&["gastei", "gastos", "despesas", "saidas", "gastou", "gasto"]) {
            if has(&["quais", "lista", "listar"]) { "lista" } else { "saidas" }
        } else if has(&["recebi", "ganhei", "entradas", "entrou", "recebeu"]) {
            "entradas"
        } else if has(&["limites", "limite"]) {
            "limites"
        } else if has(&["resumo"]) {
            "resumo"
        } else if has(&["saldo", "tem", "tenho", "sobrou"]) {
            "saldo"
        } else {
            return None;
        };
        return Some(Reading {
            intencao: "consultar".into(),
            consulta: Some(Question {
                metrica: metric.into(),
                fonte: find_source(&list, sources).map(|(s, ..)| s.name.clone()),
                categoria: find_category(&list, categories, None).map(|c| c.name.clone()),
                ..Default::default()
            }),
            ..Default::default()
        });
    }
    // Sem IA só registra o que é inequívoco. Um lançamento errado é pior que pedir para repetir.
    let amounts = message.split_whitespace().filter(|w| w.chars().any(|c| c.is_ascii_digit())).count();
    if amounts != 1 || has(COMPLEX) || has(IN) == has(OUT) {
        return None;
    }
    entry(message, sources, categories).map(|(item, _)| registering(item))
}

/// Dia citado em "todo mês dia 10".
pub fn day_of_month(message: &str) -> Option<u32> {
    let list = words(message);
    let at = list.iter().position(|w| w == "dia")?;
    list.get(at + 1)?.parse().ok().filter(|day| (1..=31).contains(day))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn samples() -> (Vec<Source>, Vec<Category>) {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        crate::db::prepare(&conn).unwrap();
        let all = crate::finance::Scope(None);
        (crate::finance::sources(&conn, &all).unwrap(), crate::finance::categories(&conn).unwrap())
    }

    fn quick(message: &str) -> Option<Item> {
        let (s, c) = samples();
        fast(message, &s, &c).map(|r| r.lancamentos[0].clone())
    }

    #[test]
    fn formato_curto_do_usuario() {
        let item = quick("20 reais pastel saida").unwrap();
        assert_eq!(item.valor, Some(20.0));
        assert_eq!(item.tipo.as_deref(), Some("saida"));
        assert_eq!(item.descricao.as_deref(), Some("Pastel"));
        assert_eq!(item.categoria.as_deref(), Some("Alimentação"));
        assert_eq!(item.fonte, None);

        for message in ["300 reais maxfrio entrada", "300 reais max frio entrada", "Entrada R$300 MaxFrio"] {
            let item = quick(message).unwrap();
            assert_eq!(item.valor, Some(300.0), "{message}");
            assert_eq!(item.tipo.as_deref(), Some("entrada"), "{message}");
            assert_eq!(item.fonte.as_deref(), Some("MaxFrio"), "{message}");
            assert_eq!(item.descricao.as_deref(), Some("Entrada MaxFrio"), "{message}");
        }
        let item = quick("12,50 pão de queijo do meu dinheiro saída pix").unwrap();
        assert_eq!(item.descricao.as_deref(), Some("Pão de queijo"));
        assert_eq!(item.pagamento.as_deref(), Some("pix"));
    }

    #[test]
    fn mensagens_ambiguas_vao_para_a_ia() {
        for message in [
            "300 tenis em 3x saida",
            "100 internet todo mes saida",
            "20 pastel e 10 uber saida",
            "gastei 50 no mercado",
            "quanto gastei com comida esse mes?",
            "saida sexta 30 pizza",
            "2 mil maxfrio entrada",
            "50 parafuso saida",
        ] {
            assert!(quick(message).is_none(), "{message}");
        }
    }

    #[test]
    fn plano_b_sem_ia() {
        let (s, c) = samples();
        let reading = fallback("gastei 50 no mercado", &s, &c).unwrap();
        assert_eq!(reading.lancamentos[0].descricao.as_deref(), Some("Mercado"));
        let q = fallback("quanto gastei com comida esse mês?", &s, &c).unwrap().consulta.unwrap();
        assert_eq!((q.metrica.as_str(), q.categoria.as_deref()), ("saidas", Some("Alimentação")));
        let q = fallback("quanto tem da maxfrio com o raul", &s, &c).unwrap().consulta.unwrap();
        assert_eq!((q.metrica.as_str(), q.fonte.as_deref()), ("saldo", Some("MaxFrio")));
        let item = fallback("maxfrio recebeu 450 da instalação", &s, &c).unwrap().lancamentos[0].clone();
        assert_eq!((item.tipo.as_deref(), item.fonte.as_deref()), (Some("entrada"), Some("MaxFrio")));
        for message in [
            "300 tenis em 3x",
            "gastei 300 no tenis em 3x",
            "tirei 500 da maxfrio pra mim",
            "paguei 100 de internet todo mes dia 10",
            "gastei 20 no pastel e 10 no uber",
            "50 pastel",
        ] {
            assert!(fallback(message, &s, &c).is_none(), "{message}");
        }
        assert_eq!(day_of_month("internet 100 todo mês dia 10"), Some(10));
        assert_eq!(day_of_month("internet todo dia"), None);
        assert!(fallback("tudo bem com você", &s, &c).is_none());
    }

    #[test]
    fn so_perguntas_de_dinheiro_saem_do_maxfrio() {
        let (s, _) = samples();
        let s: Vec<Source> = s.into_iter().filter(|s| s.name == "MaxFrio").collect();
        for message in [
            "quanto tem da maxfrio com o raul",
            "Quais os gastos da MaxFrio?",
            "quanto entrou na max frio esse mês",
            "me mostra as despesas",
        ] {
            assert!(viewer_question(message, "Raul", &s), "{message}");
        }
        for message in [
            "sim",
            "confirmar",
            "remarcar a cliente Maria para amanhã",
            "Raul vai na casa da dona Ana às 15h",
            "quanto ficou o serviço do seu João",
            "cliente pagou o saldo de 200, concluído",
            "trocar a caixa do ar",
            "bom dia",
        ] {
            assert!(!viewer_question(message, "Raul", &s), "{message}");
        }
    }
}
