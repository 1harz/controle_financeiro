import json
import os
from typing import List, Optional
from models.transacao import Transacao


class DataService:
    """Serviço para gerenciamento de dados em arquivo data.txt."""

    def __init__(self, data_file="data.txt"):
        """Inicializa o serviço com o caminho do arquivo de dados."""
        # Usa caminho absoluto para garantir que o arquivo seja salvo no diretório correto
        self.data_file = os.path.join(os.path.dirname(__file__), "..", data_file)
        self.transacoes = []
        self._load_data()

    def _load_data(self):
        """Carrega os dados do arquivo para a memória."""
        try:
            if os.path.exists(self.data_file):
                with open(self.data_file, "r", encoding="utf-8") as file:
                    data = json.load(file)
                    self.transacoes = [
                        Transacao.from_dict(transacao) for transacao in data
                    ]
            else:
                self.transacoes = []
        except (json.JSONDecodeError, FileNotFoundError):
            self.transacoes = []

    def _save_data(self):
        """Salva os dados da memória para o arquivo."""
        with open(self.data_file, "w", encoding="utf-8") as file:
            data = [transacao.to_dict() for transacao in self.transacoes]
            json.dump(data, file, ensure_ascii=False, indent=2)

    def get_all_transacoes(self) -> List[Transacao]:
        """Retorna todas as transações em ordem cronológica inversa."""
        return sorted(self.transacoes, key=lambda t: t.data, reverse=True)

    def get_transacao_by_id(self, transacao_id: str) -> Optional[Transacao]:
        """Retorna uma transação pelo ID."""
        for transacao in self.transacoes:
            if transacao.id == transacao_id:
                return transacao
        return None

    def add_transacao(self, transacao: Transacao) -> Transacao:
        """Adiciona uma nova transação."""
        self.transacoes.append(transacao)
        self._save_data()
        return transacao

    def update_transacao(self, transacao_id: str, transacao_data: dict) -> Optional[Transacao]:
        """Atualiza uma transação existente."""
        transacao = self.get_transacao_by_id(transacao_id)
        if transacao:
            transacao.descricao = transacao_data.get("descricao", transacao.descricao)
            transacao.valor = transacao_data.get("valor", transacao.valor)
            transacao.tipo = transacao_data.get("tipo", transacao.tipo)
            transacao.categoria = transacao_data.get("categoria", transacao.categoria)
            self._save_data()
            return transacao
        return None

    def delete_transacao(self, transacao_id: str) -> bool:
        """Remove uma transação pelo ID."""
        for i, transacao in enumerate(self.transacoes):
            if transacao.id == transacao_id:
                del self.transacoes[i]
                self._save_data()
                return True
        return False

    def calcular_saldo(self) -> dict:
        """Calcula o saldo total (ganhos - gastos)."""
        ganhos = sum(t.valor for t in self.transacoes if t.tipo == "ganho")
        gastos = sum(abs(t.valor) for t in self.transacoes if t.tipo == "gasto")
        saldo = ganhos - gastos

        return {
            "valor": saldo,
            "ganhos": ganhos,
            "gastos": gastos,
        }


# Instância global do serviço de dados
data_service = DataService()