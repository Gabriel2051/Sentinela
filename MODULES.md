# Catálogo e Estado dos Módulos — Sentinela

| Módulo | Camada | Privilégio | Marco | Estado atual |
|---|---|---|---|---|
| **Gerenciador de Proteções** | Diagnóstico e Controle | Usuário comum | Marco 1 | **Implementado e funcional** |
| **Inspetor de Downloads** | Entrada | Usuário comum | Marco 2 | **Implementado** (análise estática SHA-256, extensão dupla, RTLO, magic bytes, EICAR e quarentena segura) |
| **Mini-FIM (Integridade)** | Contenção Ativa | Elevação opcional | Marco 2 | **Implementado** (linha de base SHA-256 de `hosts` e inicialização, detecção de drift) |
| **Escudo de Links** | Entrada | Usuário comum | Marco 2 | **Parcial** (heurísticas locais e extensão MV3 prontas; pareamento Native Messaging opcional futuro) |
| **Guardião de Clipboard** | Periféricos | Usuário comum | Marco 2 | **Parcial** (detecção Pix/cripto/tokens/cartões + limpeza real; Windows não informa o processo escritor) |
| Diagnóstico de Segurança | Diagnóstico e Controle | Usuário comum | Marco 3 | Planejado |
| Mini-Firewall Visual | Contenção Ativa | Serviço privilegiado | Marco 3 | Planejado |
| Vigília de Webcam e Microfone | Periféricos | Elevação opcional | Marco 3 | Planejado |
| Trava de USB | Periféricos | Serviço privilegiado | Marco 3 | Planejado |
| Anti-Ransomware / Honeypots | Contenção Ativa | Elevação opcional | Marco 3 | Planejado |
| Ambiente Seguro / Sandbox | Entrada | Windows Sandbox/Hyper-V | Marco 3 | Planejado |
