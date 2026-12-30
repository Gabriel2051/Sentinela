# Sentinela — Plataforma Modular de Segurança Digital e Proteção Ativa

Aplicativo desktop de cibersegurança em **pt-BR**, desenvolvido inicialmente para **Windows 11** com arquitetura modular preparada para futura expansão ao Linux.

## Estado atual — Marco 1 (Sentinela Core)

- **Núcleo Rust + Tauri v2** com registro de módulos, isolamento de falhas e respostas IPC padronizadas.
- **Sentinela Intelligence**: motor central de correlação de eventos ponderada por confiabilidade e janela temporal.
- **Persistência SQLite local** com migrações, estado de módulos, eventos, alertas correlacionados, configurações e logs de auditoria.
- **Interface React + TypeScript (strict) + Tailwind CSS** seguindo o design system escuro definido no prompt.
- **Transparência total**: apenas o Gerenciador de Proteções está implementado no Marco 1; os demais módulos aparecem explicitamente como **Planejado** e não simulam proteção ativa.

## Tecnologias

- Rust + Tokio + Tauri v2
- React 18 + TypeScript 5 + Vite 6 + Tailwind CSS 3
- SQLite (`rusqlite` bundled)
- Vitest + Testing Library

## Comandos principais

```bash
npm install
npm run build
npm test
npm run tauri dev
```

Para compilar o núcleo Rust no Windows é necessário `rustup` (toolchain `x86_64-pc-windows-msvc`) e **Visual Studio Build Tools** (Desktop C++ + Windows SDK).
