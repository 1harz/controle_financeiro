from typing import Dict, List


class CategoriaService:
    """Serviço para categorização automática de gastos."""

    def __init__(self):
        """Inicializa o serviço com mapeamento de palavras-chave."""
        self.mapeamento_categorias = {
            "Comida": [
                "lanche",
                "lanchar",
                "restaurante",
                "comida",
                "alimentação",
                "almoço",
                "jantar",
                "café",
                "mercado",
                "supermercado",
                "pizza",
                "hambúrguer",
                "refeição",
            ],
            "Transporte": [
                "uber",
                "99",
                "taxi",
                "ônibus",
                "busão",
                "metrô",
                "trem",
                "gasolina",
                "combustível",
                "estacionamento",
                "pedágio",
                "transporte",
            ],
            "Contas": [
                "aluguel",
                "luz",
                "energia",
                "água",
                "internet",
                "wifi",
                "telefone",
                "celular",
                "condomínio",
                "iptu",
                "ipva",
                "conta",
            ],
            "Lazer": [
                "cinema",
                "filme",
                "jogo",
                "games",
                "viagem",
                "viajar",
                "show",
                "concerto",
                "teatro",
                "parque",
                "shopping",
                "entretenimento",
            ],
        }

    def categorizar_despesa(self, descricao: str) -> str:
        """
        Categoriza automaticamente uma despesa baseada na descrição.

        Args:
            descricao: Descrição da despesa

        Returns:
            Categoria identificada ou "Outros" se não encontrar correspondência
        """
        descricao_lower = descricao.lower()

        for categoria, palavras_chave in self.mapeamento_categorias.items():
            for palavra_chave in palavras_chave:
                if palavra_chave in descricao_lower:
                    return categoria

        return "Outros"

    def get_categorias_disponiveis(self) -> List[str]:
        """Retorna a lista de categorias disponíveis."""
        return list(self.mapeamento_categorias.keys()) + ["Outros"]

    def atualizar_mapeamento(self, categoria: str, palavras_chave: List[str]) -> None:
        """
        Adiciona ou atualiza palavras-chave para uma categoria.

        Args:
            categoria: Nome da categoria
            palavras_chave: Lista de palavras-chave
        """
        if categoria not in self.mapeamento_categorias:
            self.mapeamento_categorias[categoria] = []

        self.mapeamento_categorias[categoria].extend(palavras_chave)
        # Remove duplicatas
        self.mapeamento_categorias[categoria] = list(
            set(self.mapeamento_categorias[categoria])
        )


# Instância global do serviço de categorização
categoria_service = CategoriaService()