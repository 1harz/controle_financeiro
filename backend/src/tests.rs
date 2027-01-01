//! Testes de ponta a ponta: passam pelo roteador real, com banco em memória e um Gemini simulado.

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    routing::post,
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{App, Shared, config::Config, dates, db, router};

const RAUL: &str = "5561999990001";
const MAE: &str = "5561999990002";

fn app_with(gemini: &str) -> Shared {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::prepare(&conn).unwrap();
    let cfg = Config {
        port: 0,
        database_path: "nao-usado/teste.db".into(),
        static_dir: "nao-usado".into(),
        app_url: "https://financas.teste".into(),
        cookie_secure: true,
        admin_name: "Raul".into(),
        admin_username: "raul".into(),
        admin_password: "senha-de-teste".into(),
        admin_phone: RAUL.into(),
        internal_token: "segredo".into(),
        gemini_api_key: if gemini.is_empty() { String::new() } else { "chave".into() },
        gemini_model: "modelo-a".into(),
        gemini_fallback_model: "modelo-b".into(),
        gemini_base_url: gemini.into(),
    };
    App::new(cfg, conn).unwrap()
}

struct Reply {
    status: StatusCode,
    body: Value,
    cookie: String,
}

async fn call(app: &Shared, method: &str, path: &str, cookie: &str, body: Value) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router(app.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    let cookie =
        response.headers().get(header::SET_COOKIE).map_or("", |v| v.to_str().unwrap()).to_string();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Reply { status, body: serde_json::from_slice(&bytes).unwrap_or(Value::Null), cookie }
}

async fn login(app: &Shared, user: &str, password: &str) -> String {
    let reply = call(app, "POST", "/api/login", "", json!({ "username": user, "password": password })).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.cookie.contains("HttpOnly") && reply.cookie.contains("Secure"));
    assert!(reply.cookie.contains("SameSite=Strict"));
    reply.cookie.split(';').next().unwrap().to_string()
}

async fn add_mother(app: &Shared, owner: &str) -> String {
    let body = json!({ "name": "Mãe", "username": "mae", "phone": MAE, "password": "outra-senha", "source_ids": [2] });
    assert_eq!(call(app, "POST", "/api/users", owner, body).await.status, StatusCode::OK);
    login(app, "mae", "outra-senha").await
}

/// Manda uma mensagem como o maxfrio faria e devolve (tratada, resposta).
async fn say(app: &Shared, id: &str, from: &str, text: &str) -> (bool, String) {
    deliver(app, json!({ "id": id, "from": from, "text": text })).await
}

async fn deliver(app: &Shared, message: Value) -> (bool, String) {
    let request = Request::post("/internal/whatsapp")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, "Bearer segredo")
        .body(Body::from(message.to_string()))
        .unwrap();
    let response = router(app.clone()).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    (body["handled"].as_bool().unwrap(), body["reply"].as_str().unwrap_or("").to_string())
}

#[tokio::test]
async fn mensagem_entregue_com_muito_atraso_e_ignorada() {
    let app = app_with("");
    let now = chrono::Utc::now().timestamp();
    let count = || -> i64 { app.db().query_row("SELECT count(*) FROM transactions", [], |r| r.get(0)).unwrap() };
    let late = json!({ "id": "a", "from": RAUL, "text": "20 reais pastel saida", "sent_at": now - 3600 });
    assert_eq!(deliver(&app, late).await, (true, String::new()));
    assert_eq!(count(), 0);
    let recent = json!({ "id": "b", "from": RAUL, "text": "20 reais pastel saida", "sent_at": now - 60 });
    assert!(deliver(&app, recent).await.1.contains("R$ 20,00"));
    assert_eq!(count(), 1);
}

/// Gemini falso: o modelo A responde 404 e o B devolve o JSON combinado.
async fn fake_gemini(answer: Value) -> String {
    let server = Router::new()
        .route("/models/modelo-a:generateContent", post(|| async { (StatusCode::NOT_FOUND, Json(json!({}))) }))
        .route(
            "/models/modelo-b:generateContent",
            post(move |Json(body): Json<Value>| {
                assert_eq!(body["generationConfig"]["responseMimeType"], "application/json");
                let text = answer.to_string();
                async move { Json(json!({ "candidates": [{ "content": { "parts": [{ "text": text }] } }] })) }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
    url
}

fn count(app: &Shared) -> i64 {
    app.db().query_row("SELECT count(*) FROM transactions", [], |r| r.get(0)).unwrap()
}

#[tokio::test]
async fn exige_login_e_limita_tentativas() {
    let app = app_with("");
    for path in ["/api/me", "/api/meta", "/api/transactions", "/api/users"] {
        assert_eq!(call(&app, "GET", path, "", json!({})).await.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    assert_eq!(call(&app, "GET", "/api/me", "sid=abc", json!({})).await.status, StatusCode::UNAUTHORIZED);
    let wrong = json!({ "username": "raul", "password": "errada" });
    for _ in 0..8 {
        assert_eq!(call(&app, "POST", "/api/login", "", wrong.clone()).await.status, StatusCode::BAD_REQUEST);
    }
    assert_eq!(call(&app, "POST", "/api/login", "", wrong).await.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn sair_encerra_a_sessao_e_bloqueia_outros_sites() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    let request = Request::post("/api/logout")
        .header("sec-fetch-site", "cross-site")
        .header(header::COOKIE, &raul)
        .body(Body::empty())
        .unwrap();
    assert_eq!(router(app.clone()).oneshot(request).await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(call(&app, "GET", "/api/me", &raul, json!({})).await.status, StatusCode::OK);
    call(&app, "POST", "/api/logout", &raul, json!({})).await;
    assert_eq!(call(&app, "GET", "/api/me", &raul, json!({})).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn parcelas_somam_o_total_exato() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    let entry = json!({ "source_id": 1, "category_id": 7, "kind": "out", "amount_cents": 10000,
        "description": "Tênis", "date": "2026-01-31", "payment": "credito", "installments": 3 });
    assert_eq!(call(&app, "POST", "/api/transactions", &raul, entry).await.status, StatusCode::OK);
    let list = call(&app, "GET", "/api/transactions", &raul, json!({})).await.body;
    let values: Vec<(i64, &str)> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["amount_cents"].as_i64().unwrap(), t["date"].as_str().unwrap()))
        .collect();
    assert_eq!(values, [(3333, "2026-03-31"), (3333, "2026-02-28"), (3334, "2026-01-31")]);
    assert_eq!(list["totals"]["expense"], 10000);

    let id = list["items"][1]["id"].as_i64().unwrap();
    let path = format!("/api/transactions/{id}?all_installments=true");
    assert_eq!(call(&app, "DELETE", &path, &raul, json!({})).await.status, StatusCode::OK);
    assert_eq!(count(&app), 0);
}

#[tokio::test]
async fn recusa_dados_invalidos() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    let good = json!({ "source_id": 1, "category_id": 1, "kind": "out", "amount_cents": 100,
        "description": "ok", "date": "2026-01-01" });
    for (field, value) in [
        ("amount_cents", json!(0)),
        ("amount_cents", json!(-5)),
        ("description", json!("  ")),
        ("date", json!("2026-02-30")),
        ("source_id", json!(99)),
        ("category_id", json!(12)),
        ("payment", json!("cheque")),
        ("installments", json!(500)),
    ] {
        let mut entry = good.clone();
        entry[field] = value.clone();
        let reply = call(&app, "POST", "/api/transactions", &raul, entry).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{field}={value}");
    }
    assert_eq!(count(&app), 0);
}

#[tokio::test]
async fn mae_so_ve_a_maxfrio_e_nao_altera_nada() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    say(&app, "m1", RAUL, "20 reais pastel saida").await;
    say(&app, "m2", RAUL, "300 reais maxfrio entrada").await;
    let mae = add_mother(&app, &raul).await;

    let list = call(&app, "GET", "/api/transactions", &mae, json!({})).await.body;
    assert_eq!(list["totals"], json!({ "income": 30000, "expense": 0, "count": 1 }));
    let meta = call(&app, "GET", "/api/meta", &mae, json!({})).await.body;
    assert_eq!(meta["sources"].as_array().unwrap().len(), 1);
    assert_eq!(meta["sources"][0]["name"], "MaxFrio");

    let month = dates::month_of(dates::today());
    let summary = call(&app, "GET", &format!("/api/summary?month={month}"), &mae, json!({})).await;
    assert_eq!(summary.body["balance_cents"], 30000);
    for path in [format!("/api/summary?month={month}&source=1"), "/api/transactions?source=1".into()] {
        assert_eq!(call(&app, "GET", &path, &mae, json!({})).await.status, StatusCode::NOT_FOUND, "{path}");
    }

    let entry = json!({ "source_id": 2, "category_id": 1, "kind": "out", "amount_cents": 100,
        "description": "x", "date": "2026-01-01" });
    for (method, path) in [
        ("POST", "/api/transactions"),
        ("PUT", "/api/transactions/1"),
        ("DELETE", "/api/transactions/2"),
        ("GET", "/api/users"),
        ("DELETE", "/api/sources/2"),
    ] {
        let reply = call(&app, method, path, &mae, entry.clone()).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
    }
    assert_eq!(count(&app), 2);
}

#[tokio::test]
async fn whatsapp_registra_responde_e_desfaz() {
    let app = app_with("");
    let (handled, reply) = say(&app, "m1", RAUL, "20 reais pastel saida").await;
    assert!(handled && reply.contains("Pastel") && reply.contains("Saldo Pessoal: *-R$ 20,00*"), "{reply}");
    let (_, reply) = say(&app, "m2", RAUL, "300 reais maxfrio entrada").await;
    assert!(reply.contains("Saldo MaxFrio: *R$ 300,00*"), "{reply}");

    // Reenvio da Meta: não duplica nem responde de novo.
    assert_eq!(say(&app, "m2", RAUL, "300 reais maxfrio entrada").await, (true, String::new()));
    assert_eq!(count(&app), 2);

    // Número sem o nono dígito, como a Meta às vezes manda.
    let (_, reply) = say(&app, "m3", "556199990001", "quanto gastei com comida esse mês?").await;
    assert!(reply.contains("R$ 20,00") && reply.contains("Alimentação"), "{reply}");

    let (_, reply) = say(&app, "m4", RAUL, "desfazer").await;
    assert!(reply.contains("Entrada MaxFrio"), "{reply}");
    say(&app, "m5", RAUL, "desfazer").await;
    assert_eq!(count(&app), 0);
    let (_, reply) = say(&app, "m6", RAUL, "desfazer").await;
    assert!(reply.contains("Não há lançamento"), "{reply}");
}

#[tokio::test]
async fn whatsapp_da_mae() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    add_mother(&app, &raul).await;
    say(&app, "m1", RAUL, "20 reais pastel saida").await;
    say(&app, "m2", RAUL, "300 reais maxfrio entrada").await;
    say(&app, "m3", RAUL, "80 reais maxfrio material saida").await;

    let (handled, reply) = say(&app, "a1", MAE, "quanto tem da maxfrio com o raul").await;
    assert!(handled && reply.contains("Raul está com *R$ 220,00* da MaxFrio"), "{reply}");
    let (handled, reply) = say(&app, "a2", MAE, "quais os gastos da maxfrio").await;
    assert!(handled && reply.contains("https://financas.teste") && reply.contains("Material"), "{reply}");
    assert!(!reply.contains("Pastel"), "{reply}");
    // O dia a dia dela segue no maxfrio.
    for (id, text) in [("a3", "sim"), ("a4", "remarcar a dona Ana para sexta")] {
        assert_eq!(say(&app, id, MAE, text).await, (false, String::new()));
    }
    let (_, reply) = say(&app, "a5", MAE, "50 reais maxfrio gasolina saida").await;
    assert!(reply.contains("Quem registra é Raul"), "{reply}");
    assert_eq!(count(&app), 3);
    // Desconhecidos nunca são atendidos.
    assert_eq!(say(&app, "x1", "5511988887777", "saldo").await, (false, String::new()));
}

#[tokio::test]
async fn whatsapp_exige_o_segredo() {
    let app = app_with("");
    for auth in ["", "Bearer errado", "Bearer "] {
        let request = Request::post("/internal/whatsapp")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, auth)
            .body(Body::from(json!({ "id": "1", "from": RAUL, "text": "20 pastel saida" }).to_string()))
            .unwrap();
        let status = router(app.clone()).oneshot(request).await.unwrap().status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(count(&app), 0);
}

#[tokio::test]
async fn ia_registra_varios_parcelados_e_mensais() {
    let today = dates::iso(dates::today());
    let url = fake_gemini(json!({ "intencao": "registrar", "lancamentos": [
        { "tipo": "saida", "valor": 500, "descricao": "Retirada", "fonte": "MaxFrio" },
        { "tipo": "entrada", "valor": 500, "descricao": "Retirada MaxFrio", "categoria": "Serviços" },
        { "tipo": "saida", "valor": 600.01, "descricao": "Tênis", "categoria": "Compras", "parcelas": 3 },
        { "tipo": "saida", "valor": 99.9, "descricao": "Internet", "categoria": "Contas", "mensal": true, "data": today }
    ] }))
    .await;
    let app = app_with(&url);
    let (_, reply) = say(&app, "m1", RAUL, "tirei 500 da maxfrio, tênis em 3x e internet todo mês").await;
    assert!(reply.contains("Saldo MaxFrio: *-R$ 500,00*") && reply.contains("3x"), "{reply}");
    // Pessoal hoje: +500 da retirada, -200,01 da 1ª parcela e -99,90 da internet.
    assert!(reply.contains("Saldo Pessoal: *R$ 200,09*"), "{reply}");
    assert_eq!(count(&app), 6);
    say(&app, "m2", RAUL, "desfazer").await;
    assert_eq!(count(&app), 0);
    let fixed: i64 = app.db().query_row("SELECT count(*) FROM recurring", [], |r| r.get(0)).unwrap();
    assert_eq!(fixed, 0);
}

#[tokio::test]
async fn ia_cria_categoria_uma_vez_e_reaproveita() {
    let url = fake_gemini(json!({ "intencao": "registrar", "lancamentos": [
        { "tipo": "saida", "valor": 39, "descricao": "VPS", "categoria": "Outros", "categoria_nova": "tecnologia", "icone_novo": "laptop" },
        { "tipo": "saida", "valor": 10, "descricao": "Domínio", "categoria": "Outros", "categoria_nova": "Tecnologia" },
        // Existente vence a sugestão, e nomes sem sentido são ignorados.
        { "tipo": "saida", "valor": 5, "descricao": "Pastel", "categoria": "Alimentação", "categoria_nova": "Pastelaria" },
        { "tipo": "saida", "valor": 7, "descricao": "Coisa", "categoria": "Outros", "categoria_nova": "MaxFrio" }
    ] }))
    .await;
    let app = app_with(&url);
    let total = || -> i64 { app.db().query_row("SELECT count(*) FROM categories", [], |r| r.get(0)).unwrap() };
    let before = total();
    let (_, reply) = say(&app, "m1", RAUL, "vps 39, domínio 10, pastel 5 e coisa 7").await;
    assert!(reply.contains("Criei a categoria *Tecnologia*") && reply.contains("Pessoal · Tecnologia"), "{reply}");
    assert_eq!(total(), before + 1);
    let used: (i64, String) = app
        .db()
        .query_row(
            "SELECT count(*), max(c.icon) FROM transactions t JOIN categories c ON c.id = t.category_id WHERE c.name = 'Tecnologia'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(used, (2, "laptop".into()));
    let (_, reply) = say(&app, "m2", RAUL, "de novo a mesma coisa").await;
    assert!(!reply.contains("Criei") && total() == before + 1, "{reply}");
    // Depois de criada, o formato curto já usa sem chamar a IA.
    let (_, reply) = say(&app, "m3", RAUL, "40 reais vps saida").await;
    assert!(reply.contains("Pessoal · Tecnologia") && reply.contains("R$ 40,00"), "{reply}");
}

#[tokio::test]
async fn ia_corrige_para_categoria_nova() {
    let url = fake_gemini(json!({ "intencao": "corrigir", "correcoes": [{ "numero": 1, "categoria_nova": "Festas" }] })).await;
    let app = app_with(&url);
    say(&app, "m1", RAUL, "20 reais pastel saida").await;
    let (_, reply) = say(&app, "m2", RAUL, "a categoria é festas").await;
    assert!(reply.contains("Pessoal · Festas") && reply.contains("R$ 20,00"), "{reply}");
}

#[tokio::test]
async fn ia_corrige_o_ultimo_lancamento() {
    let url = fake_gemini(json!({ "intencao": "corrigir", "correcoes": [{ "numero": 1, "valor": 25, "fonte": "MaxFrio" }] })).await;
    let app = app_with(&url);
    say(&app, "m1", RAUL, "20 reais pastel saida").await;
    let (_, reply) = say(&app, "m2", RAUL, "na verdade foi 25 da maxfrio").await;
    assert!(reply.contains("R$ 25,00") && reply.contains("Pastel") && reply.contains("MaxFrio"), "{reply}");
    assert_eq!(count(&app), 1);
}

/// (descrição, valor, pagamento), do primeiro ao último registrado.
fn saved(app: &Shared) -> Vec<(String, i64, String)> {
    app.db()
        .prepare("SELECT description, amount_cents, payment FROM transactions ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// O número 1 é o mais novo: 1 = gasolina, 2 = vps.
async fn vps_e_gasolina(answer: Value) -> Shared {
    let app = app_with(&fake_gemini(answer).await);
    app.db().execute("INSERT INTO categories (name, kind) VALUES ('Tecnologia', 'out')", []).unwrap();
    say(&app, "m1", RAUL, "39 reais vps saida").await;
    say(&app, "m2", RAUL, "58,53 reais gasolina saida").await;
    assert_eq!(count(&app), 2);
    app
}

#[tokio::test]
async fn ia_corrige_so_o_lancamento_citado() {
    let app = vps_e_gasolina(json!({ "intencao": "corrigir", "correcoes": [{ "numero": 2, "pagamento": "pix" }] })).await;
    let (_, reply) = say(&app, "m3", RAUL, "o da vps tambem foi pix").await;
    assert!(reply.contains("Corrigido\n") && reply.contains("*Vps*") && reply.contains("· pix"), "{reply}");
    assert!(!reply.contains("Gasolina"), "{reply}");
    assert_eq!(saved(&app), [("Vps".into(), 3900, "pix".into()), ("Gasolina".into(), 5853, String::new())]);
    let (_, reply) = say(&app, "m4", RAUL, "o da vps foi pix").await;
    assert!(reply.contains("Já estava assim"), "{reply}");
}

#[tokio::test]
async fn ia_corrige_varios_de_uma_vez() {
    let app = vps_e_gasolina(json!({ "intencao": "corrigir", "correcoes": [
        { "numero": 1, "pagamento": "pix" }, { "numero": 2, "pagamento": "pix" }, { "numero": 2, "valor": 40 }
    ] }))
    .await;
    let (_, reply) = say(&app, "m3", RAUL, "os 2 pagamentos de ontem foram no pix").await;
    assert!(reply.contains("Corrigidos") && reply.contains("Vps") && reply.contains("Gasolina"), "{reply}");
    assert_eq!(reply.matches("Saldo").count(), 1, "{reply}");
    assert_eq!(saved(&app), [("Vps".into(), 4000, "pix".into()), ("Gasolina".into(), 5853, "pix".into())]);
}

#[tokio::test]
async fn ia_apaga_so_o_lancamento_citado() {
    let app = vps_e_gasolina(json!({ "intencao": "desfazer", "citado": "VPS de 39 reais", "apagar": [2] })).await;
    let (_, reply) = say(&app, "m3", RAUL, "apaga o da vps").await;
    assert!(reply.contains("Apagado") && reply.contains("Vps") && reply.contains("-R$ 58,53"), "{reply}");
    assert_eq!(saved(&app), [("Gasolina".into(), 5853, String::new())]);
}

#[tokio::test]
async fn alvo_desconhecido_pergunta_e_nao_muda_nada() {
    for answer in [
        json!({ "intencao": "corrigir", "correcoes": [{ "numero": 0, "valor": 1 }] }),
        json!({ "intencao": "corrigir", "correcoes": [{ "numero": 2, "valor": 1 }, { "numero": 99, "valor": 1 }] }),
        json!({ "intencao": "corrigir", "correcoes": [{ "valor": 1 }] }),
        json!({ "intencao": "corrigir" }),
        json!({ "intencao": "desfazer", "apagar": [0] }),
        json!({ "intencao": "desfazer", "apagar": [-1] }),
        // A IA escolheu outro no lugar do que não existe.
        json!({ "intencao": "desfazer", "citado": "uber", "apagar": [2] }),
        json!({ "intencao": "desfazer", "citado": "vps", "apagar": [2, 1] }),
        json!({ "intencao": "desfazer", "citado": "20 reais", "apagar": [2] }),
        json!({ "intencao": "desfazer" }),
    ] {
        let app = vps_e_gasolina(answer.clone()).await;
        let (_, reply) = say(&app, "m3", RAUL, "muda o do mercado").await;
        assert!(reply.contains("Não achei"), "{answer}: {reply}");
        assert_eq!(saved(&app), [("Vps".into(), 3900, String::new()), ("Gasolina".into(), 5853, String::new())]);
    }
}

#[tokio::test]
async fn ia_corrige_compra_parcelada_inteira() {
    let url = fake_gemini(json!({ "intencao": "corrigir", "correcoes": [{ "numero": 1, "pagamento": "credito", "valor": 900 }] })).await;
    let app = app_with(&url);
    let owner = login(&app, "raul", "senha-de-teste").await;
    let body = json!({ "source_id": 1, "category_id": 1, "kind": "out", "amount_cents": 60000, "description": "Tênis",
        "date": dates::iso(dates::today()), "payment": "", "installments": 3 });
    assert_eq!(call(&app, "POST", "/api/transactions", &owner, body).await.status, StatusCode::OK);
    let (_, reply) = say(&app, "m1", RAUL, "o tênis foi 900 no crédito").await;
    assert!(reply.contains("R$ 900,00") && reply.contains("3x") && reply.contains("crédito"), "{reply}");
    assert_eq!(saved(&app), vec![("Tênis".to_string(), 30000, "credito".to_string()); 3]);
}

#[tokio::test]
async fn ano_errado_da_ia_nao_vira_lancamento_antigo() {
    let today = dates::today();
    let wrong = dates::iso(today - chrono::Months::new(12));
    let url = fake_gemini(json!({ "intencao": "registrar", "lancamentos": [
        { "tipo": "saida", "valor": 35, "descricao": "Ifood", "data": wrong },
        { "tipo": "saida", "valor": 100, "descricao": "Internet", "data": wrong, "mensal": true }
    ] }))
    .await;
    let app = app_with(&url);
    say(&app, "m1", RAUL, "gastei 35 no ifood e pago 100 de internet todo mês").await;
    let conn = app.db();
    let oldest: String = conn.query_row("SELECT min(date) FROM transactions", [], |r| r.get(0)).unwrap();
    assert!(dates::parse(&oldest).unwrap() > today - chrono::Days::new(3), "{oldest}");
    // Antes da correção, a conta mensal criava 12 meses retroativos.
    assert!(conn.query_row("SELECT count(*) <= 2 FROM transactions", [], |r| r.get::<_, bool>(0)).unwrap());
}

#[tokio::test]
async fn ia_sem_valor_pergunta_em_vez_de_inventar() {
    let url = fake_gemini(json!({ "intencao": "registrar", "lancamentos": [{ "tipo": "saida", "descricao": "Pastel" }] })).await;
    let app = app_with(&url);
    let (_, reply) = say(&app, "m1", RAUL, "comi um pastel").await;
    assert!(reply.contains("Qual foi o valor"), "{reply}");
    assert_eq!(count(&app), 0);
}

#[tokio::test]
async fn conta_fixa_lanca_meses_atrasados_uma_vez_so() {
    let app = app_with("");
    let conn = app.db();
    conn.execute(
        "INSERT INTO recurring (source_id, category_id, kind, amount_cents, description, day, next_date)
         VALUES (1, 4, 'out', 10000, 'Internet', 31, '2026-01-31')",
        [],
    )
    .unwrap();
    let day = dates::parse("2026-04-15").unwrap();
    assert_eq!(db::run_recurring(&conn, day).unwrap(), 3);
    assert_eq!(db::run_recurring(&conn, day).unwrap(), 0);
    let list: Vec<String> = conn
        .prepare("SELECT date FROM transactions ORDER BY date")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(list, ["2026-01-31", "2026-02-28", "2026-03-31"]);
    let next: String = conn.query_row("SELECT next_date FROM recurring", [], |r| r.get(0)).unwrap();
    assert_eq!(next, "2026-04-30");
}

#[tokio::test]
async fn limites_e_exclusao_de_categoria() {
    let app = app_with("");
    let raul = login(&app, "raul", "senha-de-teste").await;
    let food: i64 =
        app.db().query_row("SELECT id FROM categories WHERE name = 'Alimentação'", [], |r| r.get(0)).unwrap();
    let body = json!({ "source_id": 1, "category_id": food, "limit_cents": 2000 });
    assert_eq!(call(&app, "POST", "/api/budgets", &raul, body).await.status, StatusCode::OK);
    let (_, reply) = say(&app, "m1", RAUL, "18 reais pastel saida").await;
    assert!(reply.contains("90% do limite"), "{reply}");

    let path = format!("/api/categories/{food}");
    assert_eq!(call(&app, "DELETE", &path, &raul, json!({})).await.status, StatusCode::OK);
    let list = call(&app, "GET", "/api/transactions?q=pastel", &raul, json!({})).await.body;
    let other: i64 = app
        .db()
        .query_row("SELECT id FROM categories WHERE name = 'Outros' AND kind = 'out'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(list["items"][0]["category_id"], other);
    // Coringas do LIKE são tratados como texto.
    assert_eq!(call(&app, "GET", "/api/transactions?q=%25", &raul, json!({})).await.body["totals"]["count"], 0);
}

#[test]
fn backup_e_limpeza() {
    let dir = std::env::temp_dir().join(format!("financeiro-teste-{}", std::process::id()));
    let path = dir.join("financeiro.db");
    let conn = db::open(&path).unwrap();
    db::maintenance(&conn, &path).unwrap();
    db::maintenance(&conn, &path).unwrap();
    let copies = std::fs::read_dir(dir.join("backups")).unwrap().count();
    assert_eq!(copies, 1);
    drop(conn);
    std::fs::remove_dir_all(dir).unwrap();
}
