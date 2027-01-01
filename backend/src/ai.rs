//! Interpretação de mensagens com o Gemini. A IA só traduz texto em dados: quem calcula é o banco.

use std::time::Duration;

use chrono::{Datelike, Days, Months, NaiveDate};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    App, dates,
    finance::{Category, PAYMENTS, Source},
};

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(default)]
pub struct Reading {
    pub intencao: String,
    pub lancamentos: Vec<Item>,
    pub correcoes: Vec<Item>,
    /// Nome que a pessoa usou para o lançamento a corrigir ou apagar.
    pub citado: String,
    /// Números da lista de recentes a apagar.
    pub apagar: Vec<i64>,
    pub consulta: Option<Question>,
    pub resposta: Option<String>,
}

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(default)]
pub struct Item {
    /// Em correções, o número do lançamento na lista de recentes.
    pub numero: Option<i64>,
    pub tipo: Option<String>,
    pub valor: Option<f64>,
    pub descricao: Option<String>,
    pub fonte: Option<String>,
    pub categoria: Option<String>,
    /// Nome sugerido quando nenhuma categoria existente serve.
    pub categoria_nova: Option<String>,
    pub icone_novo: Option<String>,
    pub data: Option<String>,
    pub pagamento: Option<String>,
    pub parcelas: Option<u32>,
    pub mensal: Option<bool>,
}

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(default)]
pub struct Question {
    pub metrica: String,
    pub fonte: Option<String>,
    pub categoria: Option<String>,
    pub busca: Option<String>,
    pub pagamento: Option<String>,
    pub data_inicio: Option<String>,
    pub data_fim: Option<String>,
}

/// Ícones que o site conhece (frontend/src/ui/icons.tsx).
pub const ICONS: &[&str] = &[
    "tag", "utensils", "car", "house", "receipt", "gamepad", "heart", "bag", "book", "repeat", "wrench", "banknote",
    "store", "phone", "plane", "gift", "pet", "gym", "laptop",
];

pub const INTENTS: &[&str] =
    &["registrar", "consultar", "corrigir", "desfazer", "link", "ajuda", "conversa"];
pub const METRICS: &[&str] =
    &["saldo", "saidas", "entradas", "resumo", "lista", "por_categoria", "proximas", "limites"];

/// Datas prontas para a IA copiar. Deixá-la calcular erra o ano com frequência.
fn calendar(today: NaiveDate) -> String {
    const WEEKDAYS: [&str; 7] = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];
    let days: Vec<String> = (-7..=7)
        .map(|offset| {
            let day = today + chrono::Duration::days(offset);
            let name = WEEKDAYS[day.weekday().num_days_from_monday() as usize];
            let tag = match offset {
                -2 => ", anteontem",
                -1 => ", ontem",
                0 => ", hoje",
                1 => ", amanhã",
                _ => "",
            };
            format!("{name}{tag}: {day}")
        })
        .collect();
    let first = today.with_day(1).unwrap_or(today);
    let month = |shift: i32| {
        let start = if shift < 0 { first - Months::new(1) } else { first };
        (start, start + Months::new(1) - Days::new(1))
    };
    let (month_start, month_end) = month(0);
    let (last_start, last_end) = month(-1);
    let week = today - Days::new(today.weekday().num_days_from_monday().into());
    let year = today.year();
    format!(
        "Dias: {}.\nPeríodos: esse mês: {month_start} a {month_end}; mês passado: {last_start} a {last_end}; \
         essa semana: {week} a {today}; últimos 30 dias: {} a {today}; esse ano: {year}-01-01 a {year}-12-31.",
        days.join("; "),
        today - Days::new(30),
    )
}

fn system_prompt(people: &str, sources: &[Source], categories: &[Category], today: NaiveDate) -> String {
    let default = sources.iter().find(|s| s.is_default).map_or("", |s| s.name.as_str());
    let other = sources.iter().find(|s| !s.is_default).map_or(default, |s| s.name.as_str());
    let names = |kind: &str| {
        categories.iter().filter(|c| c.kind == kind).map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
    };
    format!(
        "Você interpreta mensagens de WhatsApp de um controle financeiro brasileiro e devolve só JSON.\n\n\
{calendar}\nCopie as datas desta lista; não calcule.\n\n\
{people}\n\
Chame as pessoas pelo nome, nunca por parentesco. Se a mensagem citar um parente que combina com alguém do sistema \
(\"minha mãe\" e só há uma mulher), escreva o nome dela na descricao, no citado e na resposta. Se não combinar com ninguém, \
mantenha como foi escrito.\n\n\
Fontes de dinheiro: {sources}. A padrão é \"{default}\", o dinheiro da própria pessoa (\"eu\", \"mim\", \"meu\").\n\
Categorias de saída: {out}.\nCategorias de entrada: {inc}.\n\n\
Intenções:\n\
- registrar: informa um gasto ou um ganho. Preencha lancamentos.\n\
- consultar: pergunta sobre valores, gastos, entradas, saldo, limites ou próximas contas. Preencha consulta.\n\
- corrigir: muda um ou mais lançamentos recentes (\"na verdade foi 25\", \"era da {other}\", \"o do mercado foi no pix\"). \
Preencha correcoes com um item para cada lançamento que muda, com o numero dele na lista e só os campos que mudam. \
\"os 2 de ontem foram no débito\" são 2 itens: confira a data na lista. Se pedir uma categoria que não existe, \
coloque o nome em categoria_nova.\n\
- desfazer: apagar lançamentos recentes. Preencha apagar com os números da lista.\n\
- Em corrigir e desfazer, citado é o produto, loja ou assunto que a pessoa usou para dizer qual (\"apaga o da padaria\": \
\"padaria\"), ou \"\" se ela não disse. Sem dizer qual, vale o que está marcado como \"última mensagem\". Se nada na lista \
combina com o citado, use só o número 0; nunca escolha outro no lugar.\n\
- link: pede o site ou painel.\n- ajuda: pergunta o que dá para fazer.\n\
- conversa: qualquer outra coisa. Use resposta com uma frase curta em português, sem inventar valores.\n\n\
lancamentos, um item por gasto ou ganho:\n\
- valor é o total em reais; \"3x de 100\" é valor 300 e parcelas 3. Se a pessoa não disse quanto foi, omita valor.\n\
- descricao é curta e sem valor, fonte ou data: \"Pastel\", \"Uber\". Sem detalhe, \"Entrada {other}\".\n\
- fonte: a citada na mensagem; sem citação, \"{default}\".\n\
- mensal é true só para o que se repete todo mês.\n\
- categoria: a existente que combina com o assunto. Se só \"Outros\" serviria e o assunto é claro, use \"Outros\" e \
sugira em categoria_nova um nome amplo e reutilizável de 1 ou 2 palavras (VPS, domínio e software: \"Tecnologia\"; \
ração: \"Pets\"), com o icone_novo mais parecido. Nunca use marca, loja, pessoa ou o próprio item como nome. \
Se uma existente serve ou o assunto não está claro, categoria_nova é \"\".\n\
- Passar dinheiro de uma fonte para outra são dois itens. \"tirei 500 da {other} pra mim\" vira:\n\
  1) tipo saida, valor 500, descricao \"Retirada\", fonte \"{other}\"\n\
  2) tipo entrada, valor 500, descricao \"Retirada {other}\", fonte \"{default}\"\n\n\
consulta:\n\
- metrica: saldo (quanto tem), saidas (quanto gastou), entradas (quanto recebeu), resumo (geral), lista (quais foram), \
por_categoria (onde gastou mais), proximas (contas a vencer), limites.\n\
- fonte e categoria: \"todas\" quando não citadas. \"quanto gastei com comida\" tem categoria Alimentação.\n\
- busca: só para loja, produto ou serviço específico (\"uber\", \"ifood\"), com categoria \"todas\".\n\
- data_inicio e data_fim: sem período citado, use esse mês.",
        calendar = calendar(today),
        sources = sources.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "),
        out = names("out"),
        inc = names("in"),
    )
}

fn schema(sources: &[Source], categories: &[Category]) -> Value {
    let one_of = |values: &[&str]| json!({ "type": "STRING", "enum": values });
    let source_names: Vec<&str> = sources.iter().map(|s| s.name.as_str()).collect();
    let mut category_names: Vec<&str> = categories.iter().map(|c| c.name.as_str()).collect();
    category_names.sort_unstable();
    category_names.dedup();
    // Nas consultas, "todas" obriga a IA a decidir em vez de esquecer o campo.
    let any = |names: &[&str]| one_of(&[&["todas"], names].concat());
    let text = json!({ "type": "STRING" });
    let item = json!({
        "tipo": one_of(&["entrada", "saida"]),
        "valor": { "type": "NUMBER" },
        "descricao": text,
        "fonte": one_of(&source_names),
        "categoria": one_of(&category_names),
        "categoria_nova": text,
        "icone_novo": one_of(ICONS),
        "data": text,
        "pagamento": one_of(PAYMENTS),
        "parcelas": { "type": "INTEGER" },
        "mensal": { "type": "BOOLEAN" }
    });
    let mut fix = item.clone();
    fix["numero"] = json!({ "type": "INTEGER" });
    json!({
        "type": "OBJECT",
        "properties": {
            "intencao": one_of(INTENTS),
            "citado": text,
            "lancamentos": { "type": "ARRAY", "items": {
                "type": "OBJECT",
                "properties": item,
                "required": ["tipo", "descricao", "fonte", "categoria", "categoria_nova", "data", "mensal"]
            } },
            "correcoes": { "type": "ARRAY", "items": { "type": "OBJECT", "properties": fix, "required": ["numero"] } },
            "apagar": { "type": "ARRAY", "items": { "type": "INTEGER" } },
            "consulta": {
                "type": "OBJECT",
                "properties": {
                    "metrica": one_of(METRICS),
                    "fonte": any(&source_names),
                    "categoria": any(&category_names),
                    "busca": text,
                    "pagamento": one_of(PAYMENTS),
                    "data_inicio": text,
                    "data_fim": text
                },
                "required": ["metrica", "fonte", "categoria", "data_inicio", "data_fim"]
            },
            "resposta": text
        },
        "required": ["intencao", "citado"],
        "propertyOrdering": ["intencao", "citado", "lancamentos", "correcoes", "apagar", "consulta", "resposta"]
    })
}

/// Devolve `None` quando a IA está indisponível; quem chama usa as regras locais.
pub async fn read(
    app: &App,
    message: &str,
    history: &[(String, String)],
    people: &str,
    recent: &str,
    sources: &[Source],
    categories: &[Category],
) -> Option<Reading> {
    if app.cfg.gemini_api_key.is_empty() {
        return None;
    }
    let mut content = String::new();
    if !history.is_empty() {
        content.push_str("Conversa recente, só como contexto:\n");
        for (text, reply) in history {
            content.push_str(&format!("Pessoa: {text}\nSistema: {reply}\n"));
        }
        content.push('\n');
    }
    if !recent.is_empty() {
        content.push_str(&format!("Lançamentos recentes, do mais novo ao mais antigo:\n{recent}\n"));
    }
    content.push_str(&format!("Mensagem atual: {message}"));
    let body = json!({
        "systemInstruction": { "parts": [{ "text": system_prompt(people, sources, categories, dates::today()) }] },
        "contents": [{ "role": "user", "parts": [{ "text": content }] }],
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseSchema": schema(sources, categories),
            "temperature": 0,
            "maxOutputTokens": 2048
        }
    });

    // A API gratuita devolve 503 em picos curtos, então a última tentativa espera um pouco.
    let (main, fallback) = (&app.cfg.gemini_model, &app.cfg.gemini_fallback_model);
    for (model, wait) in [(main, 0), (fallback, 0), (main, 800)] {
        tokio::time::sleep(Duration::from_millis(wait)).await;
        match call(app, model, &body).await {
            Ok(mut reading) if INTENTS.contains(&reading.intencao.as_str()) => {
                // Sem alvo, é melhor perguntar do que apagar o último por engano.
                if reading.intencao == "desfazer" && reading.apagar.is_empty() {
                    reading.apagar.push(0);
                }
                return Some(reading);
            }
            Ok(reading) => tracing::warn!("{model}: intenção desconhecida '{}'", reading.intencao),
            Err(error) => tracing::warn!("{model}: {error}"),
        }
    }
    None
}

async fn call(app: &App, model: &str, body: &Value) -> Result<Reading, String> {
    let url = format!("{}/models/{model}:generateContent", app.cfg.gemini_base_url);
    let response = app
        .http
        .post(url)
        .header("x-goog-api-key", &app.cfg.gemini_api_key)
        // Três tentativas precisam caber nos 25 s que o maxfrio espera.
        .timeout(Duration::from_secs(7))
        .json(body)
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;
    let status = response.status();
    let data: Value = response.json().await.map_err(|e| e.without_url().to_string())?;
    if !status.is_success() {
        let detail: String =
            data["error"]["message"].as_str().unwrap_or("sem detalhe").chars().take(200).collect();
        return Err(format!("HTTP {status}: {detail}"));
    }
    let text = data["candidates"][0]["content"]["parts"][0]["text"].as_str().ok_or("resposta vazia")?;
    serde_json::from_str(text).map_err(|e| format!("JSON inválido: {e}"))
}
