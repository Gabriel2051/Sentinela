import { useState } from 'react';
import {
  ClipboardCheck,
  FileSearch,
  Link2,
  ShieldCheck,
  Trash2,
} from 'lucide-react';
import { sentinelaApi } from '@/services/sentinelaApi';
import type {
  ClipboardInspectionResult,
  DownloadScanResult,
  FimReport,
  LinkAnalysisResult,
} from '@/types/sentinela';
import { SeverityBadge } from './StatusBadge';

interface Marco2ToolsPanelProps {
  onDataChanged: () => void;
}

export function Marco2ToolsPanel({ onDataChanged }: Marco2ToolsPanelProps) {
  const [filePath, setFilePath] = useState('');
  const [scanResult, setScanResult] = useState<DownloadScanResult | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);

  const [urlInput, setUrlInput] = useState('');
  const [linkResult, setLinkResult] = useState<LinkAnalysisResult | null>(null);
  const [linkError, setLinkError] = useState<string | null>(null);

  const [fimStatus, setFimStatus] = useState<string | null>(null);
  const [fimReport, setFimReport] = useState<FimReport | null>(null);

  const [clipboardResult, setClipboardResult] =
    useState<ClipboardInspectionResult | null>(null);
  const [clipboardMsg, setClipboardMsg] = useState<string | null>(null);

  const handleScanFile = async () => {
    setScanError(null);
    setScanResult(null);
    const res = await sentinelaApi.scanDownloadFile(filePath.trim());
    if (!res.ok || !res.data) {
      setScanError(res.error ?? 'Não foi possível analisar o arquivo.');
      return;
    }
    setScanResult(res.data);
    onDataChanged();
  };

  const handleQuarantine = async () => {
    if (!scanResult) return;
    const res = await sentinelaApi.quarantineDownloadFile(scanResult.file_path);
    if (!res.ok) {
      setScanError(res.error ?? 'Falha ao mover para quarentena.');
      return;
    }
    setScanError('Arquivo movido para quarentena segura.');
    setScanResult(null);
    onDataChanged();
  };

  const handleAnalyzeUrl = async () => {
    setLinkError(null);
    setLinkResult(null);
    const res = await sentinelaApi.analyzeLinkUrl(urlInput.trim());
    if (!res.ok || !res.data) {
      setLinkError(res.error ?? 'Não foi possível analisar a URL.');
      return;
    }
    setLinkResult(res.data);
    onDataChanged();
  };

  const handleCaptureBaseline = async () => {
    setFimStatus(null);
    const res = await sentinelaApi.captureFimBaseline();
    if (!res.ok || !res.data) {
      setFimStatus(res.error ?? 'Falha ao capturar linha de base.');
      return;
    }
    setFimStatus(
      `Linha de base salva com ${res.data.length} arquivo(s) monitorado(s).`,
    );
    onDataChanged();
  };

  const handleCheckIntegrity = async () => {
    setFimStatus(null);
    const res = await sentinelaApi.checkFimIntegrity();
    if (!res.ok || !res.data) {
      setFimStatus(res.error ?? 'Falha ao verificar integridade.');
      return;
    }
    setFimReport(res.data);
    onDataChanged();
  };

  const handleInspectClipboard = async () => {
    setClipboardMsg(null);
    const res = await sentinelaApi.inspectClipboard();
    if (!res.ok || !res.data) {
      setClipboardMsg(res.error ?? 'Falha ao inspecionar clipboard.');
      return;
    }
    setClipboardResult(res.data);
    onDataChanged();
  };

  const handleClearClipboard = async () => {
    const res = await sentinelaApi.clearClipboard();
    if (!res.ok) {
      setClipboardMsg(res.error ?? 'Falha ao limpar clipboard.');
      return;
    }
    setClipboardResult(null);
    setClipboardMsg('Área de transferência limpa com sucesso.');
    onDataChanged();
  };

  return (
    <section className="space-y-4">
      <div>
        <h2 className="text-sm font-semibold text-sentinela-text">
          Ferramentas de Proteção Funcional (Marco 2)
        </h2>
        <p className="text-xs text-sentinela-textMuted">
          Execuções reais locais integradas ao Sentinela Intelligence e registradas no SQLite.
        </p>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        {/* Inspetor de Downloads */}
        <div className="sentinela-card p-4">
          <div className="flex items-center gap-2">
            <FileSearch className="h-4 w-4 text-sentinela-blueLight" />
            <h3 className="text-sm font-semibold text-sentinela-text">
              Inspetor de Downloads
            </h3>
          </div>
          <p className="mt-1 text-xs text-sentinela-textMuted">
            Informe o caminho completo de um arquivo para análise estática (nunca executa o arquivo).
          </p>
          <div className="mt-3 flex gap-2">
            <input
              type="text"
              value={filePath}
              onChange={(e) => setFilePath(e.target.value)}
              placeholder="C:\Users\...\Downloads\arquivo.pdf.exe"
              className="flex-1 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3 py-1.5 text-xs text-sentinela-text placeholder:text-sentinela-textMuted focus:border-sentinela-blue focus:outline-none"
            />
            <button
              type="button"
              onClick={() => void handleScanFile()}
              className="rounded-lg bg-sentinela-blue px-3 py-1.5 text-xs font-medium text-white hover:bg-sentinela-blueLight"
            >
              Analisar
            </button>
          </div>
          {scanError && (
            <p className="mt-2 text-xs text-sentinela-yellow">{scanError}</p>
          )}
          {scanResult && (
            <div className="mt-3 space-y-2 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3 text-xs">
              <div className="flex items-center justify-between gap-2">
                <span className="truncate font-semibold text-sentinela-text">
                  {scanResult.file_name}
                </span>
                <SeverityBadge severity={scanResult.risk_level} />
              </div>
              <p className="text-sentinela-textMuted">
                Formato real: {scanResult.detected_format} • SHA-256:{' '}
                <code className="text-[11px] text-sentinela-blueLight">
                  {scanResult.sha256.slice(0, 16)}…
                </code>
              </p>
              <p className="text-sentinela-text">{scanResult.classification}</p>
              {scanResult.findings.map((f, i) => (
                <p key={i} className="text-sentinela-orange">
                  • {f}
                </p>
              ))}
              {scanResult.risk_level !== 'info' && (
                <button
                  type="button"
                  onClick={() => void handleQuarantine()}
                  className="mt-2 rounded-lg border border-sentinela-red/40 bg-sentinela-red/10 px-3 py-1 text-[11px] font-medium text-sentinela-red hover:bg-sentinela-red/20"
                >
                  Mover para quarentena
                </button>
              )}
            </div>
          )}
        </div>

        {/* Escudo de Links */}
        <div className="sentinela-card p-4">
          <div className="flex items-center gap-2">
            <Link2 className="h-4 w-4 text-sentinela-blueLight" />
            <h3 className="text-sm font-semibold text-sentinela-text">
              Escudo de Links
            </h3>
          </div>
          <p className="mt-1 text-xs text-sentinela-textMuted">
            Analisa URLs com heurísticas locais (phishing, punycode, IP direto, HTTP e redirecionamentos).
          </p>
          <div className="mt-3 flex gap-2">
            <input
              type="text"
              value={urlInput}
              onChange={(e) => setUrlInput(e.target.value)}
              placeholder="https://exemplo.com/login"
              className="flex-1 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3 py-1.5 text-xs text-sentinela-text placeholder:text-sentinela-textMuted focus:border-sentinela-blue focus:outline-none"
            />
            <button
              type="button"
              onClick={() => void handleAnalyzeUrl()}
              className="rounded-lg bg-sentinela-blue px-3 py-1.5 text-xs font-medium text-white hover:bg-sentinela-blueLight"
            >
              Verificar
            </button>
          </div>
          {linkError && (
            <p className="mt-2 text-xs text-sentinela-yellow">{linkError}</p>
          )}
          {linkResult && (
            <div className="mt-3 space-y-2 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3 text-xs">
              <div className="flex items-center justify-between gap-2">
                <span className="truncate font-semibold text-sentinela-text">
                  {linkResult.normalized_host}
                </span>
                <SeverityBadge severity={linkResult.risk_level} />
              </div>
              <p className="text-sentinela-text">{linkResult.classification}</p>
              {linkResult.findings.map((f, i) => (
                <p key={i} className="text-sentinela-textMuted">
                  • {f}
                </p>
              ))}
              <p className="text-[11px] text-sentinela-blueLight">
                {linkResult.recommendation}
              </p>
            </div>
          )}
        </div>

        {/* Mini-FIM */}
        <div className="sentinela-card p-4">
          <div className="flex items-center gap-2">
            <ShieldCheck className="h-4 w-4 text-sentinela-blueLight" />
            <h3 className="text-sm font-semibold text-sentinela-text">
              Mini-FIM (Integridade)
            </h3>
          </div>
          <p className="mt-1 text-xs text-sentinela-textMuted">
            Monitora o arquivo hosts e itens da pasta de inicialização usando hashes SHA-256.
          </p>
          <div className="mt-3 flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => void handleCaptureBaseline()}
              className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3 py-1.5 text-xs font-medium text-sentinela-text hover:border-sentinela-blue"
            >
              Capturar linha de base
            </button>
            <button
              type="button"
              onClick={() => void handleCheckIntegrity()}
              className="rounded-lg bg-sentinela-blue px-3 py-1.5 text-xs font-medium text-white hover:bg-sentinela-blueLight"
            >
              Verificar integridade
            </button>
          </div>
          {fimStatus && (
            <p className="mt-2 text-xs text-sentinela-blueLight">{fimStatus}</p>
          )}
          {fimReport && (
            <div className="mt-3 space-y-1.5 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3 text-xs">
              <p className="font-medium text-sentinela-text">
                {fimReport.changed_count === 0
                  ? 'Nenhuma alteração detectada.'
                  : `${fimReport.changed_count} alteração(ões) detectada(s).`}
              </p>
              {fimReport.items.map((item) => (
                <p key={item.path} className="truncate text-[11px] text-sentinela-textMuted">
                  [{item.status}] {item.path}
                </p>
              ))}
            </div>
          )}
        </div>

        {/* Guardião de Clipboard */}
        <div className="sentinela-card p-4">
          <div className="flex items-center gap-2">
            <ClipboardCheck className="h-4 w-4 text-sentinela-blueLight" />
            <h3 className="text-sm font-semibold text-sentinela-text">
              Guardião de Clipboard
            </h3>
          </div>
          <p className="mt-1 text-xs text-sentinela-textMuted">
            Detecta padrões Pix, carteiras cripto, tokens e cartões sem salvar conteúdo em texto puro.
          </p>
          <div className="mt-3 flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => void handleInspectClipboard()}
              className="rounded-lg bg-sentinela-blue px-3 py-1.5 text-xs font-medium text-white hover:bg-sentinela-blueLight"
            >
              Inspecionar agora
            </button>
            <button
              type="button"
              onClick={() => void handleClearClipboard()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3 py-1.5 text-xs font-medium text-sentinela-text hover:border-sentinela-red"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Limpar clipboard
            </button>
          </div>
          {clipboardMsg && (
            <p className="mt-2 text-xs text-sentinela-blueLight">{clipboardMsg}</p>
          )}
          {clipboardResult && (
            <div className="mt-3 space-y-1.5 rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3 text-xs">
              {clipboardResult.possible_hijack_warning && (
                <p className="font-medium text-sentinela-orange">
                  {clipboardResult.possible_hijack_warning}
                </p>
              )}
              {clipboardResult.findings.length === 0 ? (
                <p className="text-sentinela-text">
                  Nenhum padrão sensível identificado no clipboard atual.
                </p>
              ) : (
                clipboardResult.findings.map((f) => (
                  <p key={f.fingerprint} className="text-sentinela-yellow">
                    • {f.label} (id: {f.fingerprint})
                  </p>
                ))
              )}
              <p className="text-[11px] text-sentinela-textMuted">
                {clipboardResult.os_limitation_note}
              </p>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
