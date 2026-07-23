# Carteira de Investimentos 💹

Aplicação full-stack em **Rust** para gerenciar uma carteira de investimentos: você cadastra
seus ativos (nome, preço unitário e quantidade) e a aplicação calcula automaticamente o
**valor total da carteira** e o subtotal de cada ativo, tudo em um dashboard web.

> Projeto desenvolvido a partir do desafio do bootcamp da **DIO** e personalizado por
> **SEU NOME** ([github.com/seu-usuario](https://github.com/seu-usuario)).

---

## 📌 O que o projeto faz

- **Login/registro** de usuários (autenticação por JWT armazenado em cookie).
- **Dashboard** que lista os ativos da carteira com preço unitário, quantidade e subtotal.
- **Cálculo automático do valor total** da carteira (soma de `preço × quantidade`).
- **Cadastro e edição de ativos** através de formulários (protegidos por uma chave de admin).
- **API REST** em `/api/assets` (`GET`, `POST`, `PATCH`).

---

## 🚀 Como executar a aplicação

### Pré-requisitos
- [Rust](https://www.rust-lang.org/tools/install) (edição 2024)
- Um banco **PostgreSQL** — use o Docker local **ou** um banco gratuito no [Neon](https://neon.com/)
- `sqlx-cli` para rodar as migrations: `cargo install sqlx-cli --no-default-features --features postgres`

### 1. Configurar o banco de dados
Copie o arquivo de exemplo e preencha a connection string:

```bash
cp .env.example .env
```

- **Local (Docker):** suba o Postgres com `docker compose up -d` e use a URL local.
- **Neon:** cole a connection string do painel do Neon (mantenha `?sslmode=require`).
  Use o **endpoint direto** (sem `-pooler` no host): o endpoint com pooler não suporta
  os *prepared statements* usados pelo SQLx.

> Observação: este projeto usa o backend `pure-rust` do `jwt-simple` e o TLS `rustls-ring`
> do SQLx, então **não é preciso ter `cmake`/compilador C** instalado para compilar.

### 2. Rodar as migrations

```bash
sqlx migrate run
```

### 3. Iniciar a aplicação

```bash
cargo run
```

Acesse **http://localhost:3000**. O primeiro login com um usuário inexistente já o registra.

---

## 🛠️ Tecnologias usadas

| Camada        | Tecnologia |
|---------------|------------|
| Linguagem     | Rust (edição 2024) |
| Web framework | [Axum](https://github.com/tokio-rs/axum) |
| Banco de dados| PostgreSQL + [SQLx](https://github.com/launchbadge/sqlx) |
| Templates     | [Askama](https://github.com/askama-rs/askama) |
| Estilo        | Tailwind CSS (via CDN) |
| Autenticação  | JWT (`jwt-simple`) + hash de senha (`password-auth`) |
| Runtime async | [Tokio](https://tokio.rs/) |
| Testes        | `sqlx::test` + snapshots com [insta](https://insta.rs/) |

---

## ✨ Qual melhoria eu implementei

Partindo do projeto base (que só listava ativos com nome e preço e exibia um simples
`"Hello, usuário"`), eu:

1. **Adicionei o campo `quantity`** (quantidade) aos ativos — nova migration, model,
   repository, API e testes atualizados.
2. **Criei um dashboard completo** no lugar da página em branco: cards de resumo, tabela
   de ativos com subtotais e botão de edição.
3. **Implementei o cálculo do valor total da carteira** (`Σ preço × quantidade`),
   exibido em destaque no dashboard.
4. **Adicionei formulários de cadastro e edição** de ativos, que consomem a API via
   `fetch`, mantendo a proteção por chave de admin já existente.
5. **Adicionei rota de logout** e protegi o `.env` (removido do versionamento).

---

## 🧪 Como testar a minha versão

### Testes automatizados
Os testes usam `sqlx::test` (criam bancos temporários) e snapshots do `insta`:

```bash
cargo test
```

### Teste manual pela interface
1. Rode a aplicação e faça login (qualquer usuário novo é registrado).
2. No dashboard, informe a **chave de admin** no painel de administração.
3. Cadastre um ativo (ex.: `Bitcoin`, preço `350000`, quantidade `2`).
4. Veja o ativo aparecer na tabela e o **valor total** ser recalculado.
5. Clique em **editar** em uma linha para alterar preço/quantidade.

### Teste pela API (exemplo)

```bash
# Listar ativos
curl http://localhost:3000/api/assets

# Cadastrar (precisa do header de admin)
curl -X POST http://localhost:3000/api/assets \
  -H "Authorization: <chave-admin>" \
  -H "Content-Type: application/json" \
  -d '{"name":"Bitcoin","unit_value":350000,"quantity":2}'
```

---

## 📚 O que eu aprendi durante o desafio

- Como estruturar uma aplicação **full-stack em Rust** com Axum, separando rotas, modelos,
  repositório e autenticação.
- O funcionamento das **macros do SQLx** (`query_as!`), que validam as queries em tempo de
  compilação contra o schema real do banco — e como isso muda o fluxo de desenvolvimento.
- Como criar e evoluir o schema com **migrations** e refletir a mudança em todas as camadas.
- Como renderizar HTML no servidor com **Askama** e integrar com uma API via `fetch`.
- A importância de **não versionar segredos** (`.env`) e de manter os testes/snapshots
  atualizados após uma mudança de modelo.
