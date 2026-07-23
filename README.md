# Carteira de Investimentos 

Aplicação full-stack em Rust para gerenciar uma carteira de investimentos

## O que o projeto faz:

- Login/Registro de usuários (autenticação por JWT armazenado em cookie).
- Exibe os ativos da carteira com preço unitário, quantidade e subtotal.
- Cálculo automático do valor total da carteira (soma de `preço × quantidade`).
- Cadastro e edição de ativos através de formulários (protegidos por uma chave de admin).

## Para rodar a aplicação:
- Tenha rust instalado
- O projeto está usando Neon para banco de dados
- cargo install sqlx-cli --no-default-features --features postgres
- add string de conexão do banco no .env
- rodar as migrations: sqlx migrate run
- cargo run

## Tecnologias usadas
- Linguagem: Rust
- Web framework: Axum
- Banco de dados: PostgreSQL
- Estilização: TailwindCSS


## Melhorias:
1. Adicionei o campo quantity aos ativos.
2. Criei um dashboard completo.
3. Cálculo do valor total da carteira.
4. Adicionei formulários de cadastro e edição de ativos.
5. Adicionei rota de logout e protegi o `.env` (removido do versionamento).

Nesse projeto aprendi a linguagem Rust do 0, com uma boa didática e exemplos práticos.
