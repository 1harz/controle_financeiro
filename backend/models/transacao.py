import uuid
from datetime import datetime


class Transacao:
    """Modelo de dados para transações financeiras."""

    def __init__(
        self,
        descricao,
        valor,
        tipo,
        id=None,
        categoria=None,
        data=None,
    ):
        """Inicializa uma nova transação."""
        self.id = id or str(uuid.uuid4())
        self.descricao = descricao
        self.valor = valor
        self.tipo = tipo
        self.categoria = categoria
        self.data = data or datetime.now().isoformat()

    def to_dict(self):
        """Converte a transação para dicionário."""
        return {
            "id": self.id,
            "descricao": self.descricao,
            "valor": self.valor,
            "tipo": self.tipo,
            "categoria": self.categoria,
            "data": self.data,
        }

    @classmethod
    def from_dict(cls, data):
        """Cria uma transação a partir de um dicionário."""
        return cls(
            id=data.get("id"),
            descricao=data.get("descricao"),
            valor=data.get("valor"),
            tipo=data.get("tipo"),
            categoria=data.get("categoria"),
            data=data.get("data"),
        )

    def is_valid(self):
        """Valida os campos da transação."""
        if not self.descricao or len(self.descricao.strip()) == 0:
            return False, "Descrição é obrigatória"
        if len(self.descricao) > 200:
            return False, "Descrição deve ter no máximo 200 caracteres"
        if self.valor == 0:
            return False, "Valor não pode ser zero"
        if self.tipo not in ["ganho", "gasto"]:
            return False, "Tipo deve ser 'ganho' ou 'gasto'"
        if self.tipo == "gasto" and not self.categoria:
            return False, "Categoria é obrigatória para gastos"
        return True, ""