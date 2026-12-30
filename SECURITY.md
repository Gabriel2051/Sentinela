# Segurança — Sentinela

## Princípios adotados

- **Menor privilégio:** o aplicativo principal roda em modo usuário comum. Operações privilegiadas futuras (firewall, USB, contenção) deverão residir em um serviço separado via IPC autenticado.
- **Zero dados fictícios:** módulos não implementados aparecem explicitamente como *Planejado* e permanecem desabilitados para ativação.
- **Privacidade local:** sem telemetria oculta e sem envio de arquivos pessoais sem consentimento explícito.
- **Proteções ativas no código:**
  - Consultas SQLite 100% parametrizadas (prevenção de SQL injection).
  - Rejeição de `..` e bytes nulos em caminhos (`reject_path_traversal`).
  - Redação de possíveis senhas/tokens/chaves antes de gravar em auditoria (`redact_sensitive`).
  - Lista branca de chaves de configuração (`is_allowed_setting_key`).
  - CSP restritiva configurada em `src-tauri/tauri.conf.json`.
  - Permissões mínimas em `src-tauri/capabilities/default.json`.
