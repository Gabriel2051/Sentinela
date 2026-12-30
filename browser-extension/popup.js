const SUSPICIOUS_TLDS = new Set(['zip', 'mov', 'xyz', 'top', 'click', 'tk', 'ml', 'gq', 'cf']);

function analyzeUrlLocal(rawUrl) {
  let parsed;
  try {
    parsed = new URL(rawUrl);
  } catch {
    return { label: 'URL não analisável', notes: ['Abra uma página HTTP ou HTTPS.'] };
  }
  const notes = [];
  if (parsed.username || parsed.password) {
    notes.push("Contém '@' antes do domínio real.");
  }
  if (parsed.protocol === 'http:') {
    notes.push('Conexão sem HTTPS.');
  }
  if (parsed.hostname.includes('xn--')) {
    notes.push('Domínio com caracteres especiais (punycode/xn--).');
  }
  const tld = parsed.hostname.split('.').pop()?.toLowerCase() ?? '';
  if (SUSPICIOUS_TLDS.has(tld)) {
    notes.push(`Domínio .${tld} exige atenção redobrada.`);
  }
  if (notes.length === 0) {
    return {
      label: 'Sem sinais suspeitos nas heurísticas locais',
      notes: ['Esta checagem não garante ausência total de ameaças.'],
    };
  }
  return { label: 'Atenção recomendada', notes };
}

chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
  const urlEl = document.getElementById('url');
  const resultEl = document.getElementById('result');
  const activeUrl = tabs[0]?.url ?? '';
  if (urlEl) urlEl.textContent = activeUrl || 'Nenhuma URL disponível';
  const analysis = analyzeUrlLocal(activeUrl);
  if (resultEl) {
    resultEl.innerHTML = '';
    const title = document.createElement('strong');
    title.textContent = analysis.label;
    resultEl.appendChild(title);
    analysis.notes.forEach((n) => {
      const p = document.createElement('p');
      p.style.margin = '6px 0 0';
      p.style.color = '#94a3b8';
      p.textContent = n;
      resultEl.appendChild(p);
    });
  }
});
