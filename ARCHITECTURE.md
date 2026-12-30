# Arquitetura — Sentinela

## Camadas

1. **Apresentação (`src/`)** — React + TypeScript + Tailwind CSS. Sem lógica privilegiada e sem acesso direto ao sistema operacional.
2. **IPC (`src-tauri/src/ipc/`)** — Comandos Tauri tipados retornando `ApiResponse<T>` com `request_id` único e validação estrita de entradas.
3. **Aplicação e Serviços (`src-tauri/src/services/`)** — `AppState` coordena banco, registro de módulos, auditoria e motor de inteligência.
4. **Núcleo de Segurança (`src-tauri/src/core/`)**:
   - `registry.rs`: ciclo de vida e isolamento de falhas dos 11 módulos.
   - `intelligence.rs`: **Sentinela Intelligence** — correlaciona eventos de múltiplos módulos por sujeito (`processo`, `arquivo`, `domínio`) dentro de uma janela de 15 minutos, exigindo evidência de pelo menos 2 módulos e confiabilidade mínima para evitar falsos positivos.
5. **Integração com o SO (`src-tauri/src/integrations/`)** — Traits de abstração (`FileMonitor`, `ProcessMonitor`, `NetworkMonitor`, `ClipboardMonitor`, `UsbMonitor`, `DeviceAccessMonitor`, `FirewallController`) isolando implementações do Windows 11.
6. **Persistência (`src-tauri/src/database/`)** — SQLite com `WAL`, `foreign_keys`, consultas parametrizadas e migração versionada.
7. **Segurança (`src-tauri/src/security/`)** — Proteção contra path traversal, lista branca de chaves de configuração e redação de dados sensíveis em logs.
