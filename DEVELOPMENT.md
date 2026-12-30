# Guia de Desenvolvimento — Sentinela

## Pré-requisitos (Windows 11)

- Node.js 20+ e npm
- WebView2 Runtime (já presente no Windows 11)
- Rust via `rustup` (`stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (workload C++ Desktop + Windows SDK)

## Estrutura

```text
sentinela/
├── src/                  # React + TypeScript + Tailwind
│   ├── app/
│   ├── components/
│   ├── pages/
│   ├── services/
│   ├── styles/
│   ├── types/
│   └── utils/
├── src-tauri/            # Núcleo Rust + Tauri v2
│   ├── capabilities/
│   ├── icons/
│   └── src/
│       ├── core/
│       ├── database/
│       ├── integrations/
│       ├── ipc/
│       ├── modules/
│       ├── security/
│       └── services/
└── tests/
    └── unit/
```

## Padrões

- TypeScript em modo `strict` (incluindo `noUncheckedIndexedAccess` e `noUnusedLocals`).
- Rust com tratamento explícito de erros (`Result`/`thiserror`), sem `unwrap()` indiscriminado em caminhos críticos.
- Toda funcionalidade nova deve incluir testes unitários e atualizar `MODULES.md`.
