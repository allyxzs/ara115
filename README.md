# ARA 115 · APIs Explicadas

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="84" alt="logo do ARA 115 — setas de requisição e resposta">

**O que é uma API e como consumir a primeira — monte a requisição, envie, inspecione a resposta.**

Uma API é um cardápio de pedidos que um programa aceita de outro: você manda
uma **requisição** (método + caminho + corpo opcional) e recebe uma
**resposta** (status + cabeçalhos + corpo, quase sempre em JSON). O ARA 115
traz uma API fictícia rodando na sua máquina — usuários, produtos e pedidos —
para você fazer os primeiros pedidos sem medo: ler um usuário, filtrar
produtos pela URL, criar um pedido e até errar de propósito para conhecer o
404 pelo nome.

Tudo roda local e privado, só em `127.0.0.1:1150`, sem rede externa, sem CDN e
sem nenhuma crate — só a biblioteca padrão do Rust (inclusive o JSON, escrito
à mão neste repositório).

## O que ele faz

- **Requisição × resposta lado a lado**: escolha método (GET/POST/DELETE) e
  caminho em pílulas, edite o corpo em JSON e envie; a resposta mostra o
  status em número gigante com brilho neon, os cabeçalhos, o JSON formatado e
  a explicação do que acabou de acontecer, parte por parte.
- **Cardápio da API fictícia**:
  - `GET /usuarios` e `GET /usuarios/{id}` — ler (200, ou 404 explicado)
  - `DELETE /usuarios/{id}` — apagar (204 No Content, sem corpo)
  - `GET /produtos?categoria=arte` — filtrar pela consulta depois do `?`
  - `POST /pedidos` com `{"produto_id": 2, "quantidade": 3}` — criar
    (201 Created + cabeçalho `Location` + total calculado)
  - método errado no caminho certo → 405 com cabeçalho `Allow`; corpo
    incompleto → 400 com dica; rota desconhecida → 404 com o cardápio inteiro.
- **Anatomia da conversa**: método é o verbo, caminho é o recurso, consulta
  filtra, corpo carrega dados, cabeçalhos são metadados e o status conta como
  terminou (2xx deu certo, 4xx o pedido tinha problema, 5xx o servidor
  tropeçou).

## Demonstração (trecho real de `./bin/ara115 demo`)

```text
→ POST /pedidos
  corpo: {"produto_id":2,"quantidade":3}
← 201 Created · 99 ms (latência simulada)
  Content-Type: application/json; charset=utf-8
  Location: /pedidos/101
  {
    "pedido_id": 101,
    "produto": "Tinta acrílica 250 ml",
    "quantidade": 3,
    "total": 83.7,
    "status": "criado"
  }

→ GET /usuarios/99
← 404 Not Found · 42 ms (latência simulada)
  {
    "erro": "usuário não encontrado",
    "dica": "Confira o id: existem 1, 2 e 3. ..."
  }
```

![print da interface](assets/print.png)

![gráfico: status dos cenários da demo](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Nenhuma crate é baixada.

```sh
./bin/ara115 demo                                      # 4 requisições simuladas, explicadas
./bin/ara115 requisitar exemplo/requisicao-exemplo.json
./bin/ara115 grafico assets/grafico.svg                # gráfico determinístico
./bin/ara115 serve                                     # página em http://127.0.0.1:1150
make check                                             # testes + gráfico + demo + exemplo
```

Uma requisição sua é um JSON simples:

```json
{ "metodo": "POST", "caminho": "/pedidos", "corpo": { "produto_id": 3, "quantidade": 2 } }
```

## API local (127.0.0.1:1150)

| Rota | O que devolve |
|---|---|
| `GET /` | a página interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara115","porta":1150}` |
| `GET /api/demo` | os 4 cenários da demonstração já executados |
| `POST /api/requisitar` | executa a requisição simulada enviada; 400 explicado se inválida |

## Testes

```sh
cargo test   # ou: make test
```

12 testes de integração cobrindo cada status (200/201/204/400/404/405), o
filtro por consulta, o total do pedido, o JSON próprio (ida e volta), a
validação da requisição, demo e gráfico determinísticos e o servidor HTTP de
verdade (health/demo/POST/página via socket local).

## Privacidade

Nada sai da sua máquina: o servidor escuta só em `127.0.0.1`, a página não
carrega nada de fora e nenhum dado é gravado. A API de usuários/produtos é
fictícia e embutida — nenhum pedido real é feito a serviço nenhum, e a
latência exibida é simulada (determinística), não medida de rede.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
