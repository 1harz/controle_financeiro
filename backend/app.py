from flask import Flask, request, jsonify
from flask_cors import CORS
from models.transacao import Transacao
from services.data_service import data_service
from services.categoria_service import categoria_service

app = Flask(__name__)
CORS(app, origins=["http://localhost:3000"])


@app.route("/")
def hello():
    return "API do Gestor Financeiro Pessoal"


@app.route("/api/transacoes", methods=["GET"])
def get_transacoes():
    """Retorna todas as transações."""
    transacoes = data_service.get_all_transacoes()
    return jsonify([t.to_dict() for t in transacoes])


@app.route("/api/transacoes", methods=["POST"])
def create_transacao():
    """Cria uma nova transação."""
    data = request.get_json()

    # Validação básica
    if not data or not all(k in data for k in ["descricao", "valor", "tipo"]):
        return jsonify({"erro": "Dados incompletos"}), 400

    # Cria a transação
    transacao = Transacao(
        descricao=data["descricao"],
        valor=data["valor"],
        tipo=data["tipo"],
    )

    # Aplica categorização automática para gastos
    if transacao.tipo == "gasto":
        transacao.categoria = categoria_service.categorizar_despesa(
            transacao.descricao)

    # Valida a transação
    is_valid, error_msg = transacao.is_valid()
    if not is_valid:
        return jsonify({"erro": error_msg}), 400

    # Salva a transação
    data_service.add_transacao(transacao)
    return jsonify(transacao.to_dict()), 201


@app.route("/api/transacoes/<transacao_id>", methods=["GET"])
def get_transacao(transacao_id):
    """Retorna uma transação específica."""
    transacao = data_service.get_transacao_by_id(transacao_id)
    if not transacao:
        return jsonify({"erro": "Transação não encontrada"}), 404
    return jsonify(transacao.to_dict())


@app.route("/api/transacoes/<transacao_id>", methods=["PUT"])
def update_transacao(transacao_id):
    """Atualiza uma transação existente."""
    data = request.get_json()

    if not data:
        return jsonify({"erro": "Dados incompletos"}), 400

    # Validação básica
    if not all(k in data for k in ["descricao", "valor", "tipo"]):
        return jsonify({"erro": "Dados incompletos"}), 400

    # Atualiza a transação
    transacao = data_service.update_transacao(transacao_id, data)
    if not transacao:
        return jsonify({"erro": "Transação não encontrada"}), 404

    # Recalcula categoria se for um gasto e a descrição mudou
    if transacao.tipo == "gasto" and "descricao" in data:
        transacao.categoria = categoria_service.categorizar_despesa(
            transacao.descricao)
        data_service._save_data()  # Salva a categoria atualizada

    # Valida a transação atualizada
    is_valid, error_msg = transacao.is_valid()
    if not is_valid:
        return jsonify({"erro": error_msg}), 400

    return jsonify(transacao.to_dict())


@app.route("/api/transacoes/<transacao_id>", methods=["DELETE"])
def delete_transacao(transacao_id):
    """Remove uma transação."""
    if not data_service.delete_transacao(transacao_id):
        return jsonify({"erro": "Transação não encontrada"}), 404
    return "", 204


@app.route("/api/saldo", methods=["GET"])
def get_saldo():
    """Retorna o saldo atual."""
    saldo = data_service.calcular_saldo()
    return jsonify(saldo)


if __name__ == "__main__":
    app.run(debug=True, port=5000)