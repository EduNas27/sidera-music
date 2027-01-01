// Outras línguas no Sidera Música. O código segue em português, e o texto em português é a chave do dicionário
// (src/idiomas/<língua>.json). Usado pelo processo principal (bandeja, janelas de arquivo) e pela janela.
// "{0}" guarda o que varia; "Texto§musica" vale só aqui. Texto sem tradução aparece em português.
(function (raiz) {
  function criar(dic, pular = () => false) {
    const mapa = new Map(); const moldes = []; const feitas = new Map();
    for (const [k, v] of Object.entries(dic || {})) {
      if (k[0] === '_' || !v) continue;
      if (/\{\d\}/.test(k)) moldes.push({ re: new RegExp('^' + k.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\{\d\}/g, '(.+?)') + '$', 's'), peso: k.length, v });
      else mapa.set(k, v);
    }
    moldes.sort((a, b) => b.peso - a.peso);
    const acha = (s) => {
      if (pular(s)) return null;
      const d = mapa.get(s + '§musica') ?? mapa.get(s); if (d !== undefined) return d;
      for (const x of moldes) { const m = x.re.exec(s); if (m) return x.v.replace(/\{(\d)\}/g, (_, i) => acha(m[+i + 1]) ?? m[+i + 1]); }
      const i = s.indexOf(': '); if (i > 0) { const a = acha(s.slice(0, i)); const b = acha(s.slice(i + 2)); if (a !== null || b !== null) return `${a ?? s.slice(0, i)}: ${b ?? s.slice(i + 2)}`; }
      if (s.includes(' · ')) { const p = s.split(' · '); const t = p.map(acha); if (t.some((x) => x !== null)) return p.map((x, j) => t[j] ?? x).join(' · '); }
      return null;
    };
    return (s) => {
      if (!mapa.size || typeof s !== 'string' || !/\p{L}/u.test(s)) return s;
      if (feitas.has(s)) return feitas.get(s);
      const [, a, t, b] = /^(\s*)([\s\S]*?)(\s*)$/.exec(s); const v = acha(t); const r = v === null ? s : a + v + b;
      if (feitas.size > 5000) feitas.clear(); feitas.set(s, r); return r;
    };
  }
  if (typeof module !== 'undefined') { module.exports = { criar }; return; }

  // ---------- na janela: troca os textos assim que entram na tela ----------
  const L = raiz.sidera && raiz.sidera.lingua; const meus = new Set();
  // nomes de músicas, artistas e playlists são da pessoa: nunca se traduzem
  raiz.preservar = (...nomes) => { for (const n of nomes) if (n) meus.add(String(n).trim()); };
  if (!L || L.cod === 'pt') return;
  const t = criar(L.textos, (s) => meus.has(s)); const AT = ['aria-label', 'title', 'placeholder', 'alt'];
  document.documentElement.lang = L.cod; const local = { en: 'en-GB' }[L.cod] || L.cod;
  for (const P of [Number.prototype, Date.prototype]) for (const k of ['toLocaleString', 'toLocaleDateString', 'toLocaleTimeString']) if (Object.hasOwn(P, k)) { const f = P[k]; P[k] = function (l, o) { return f.call(this, l === 'pt-BR' ? local : l, o); }; }
  const texto = (n) => {
    const p = n.parentElement; if (!p || /^(SCRIPT|STYLE|TEXTAREA)$/.test(p.tagName)) return; const v = t(n.data); if (v === n.data) return;
    if (p.tagName === 'OPTION' && !p.hasAttribute('value')) p.setAttribute('value', p.value); n.data = v; // sem value, o valor da opção é o próprio texto
  };
  const atributos = (e) => { for (const a of AT) { const o = e.getAttribute(a); if (o) { const v = t(o); if (v !== o) e.setAttribute(a, v); } } };
  const anda = (n) => { if (n.nodeType === 3) return texto(n); if (n.nodeType !== 1) return; atributos(n); n.childNodes.forEach(anda); };
  new MutationObserver((l) => { for (const m of l) { if (m.type === 'characterData') texto(m.target); else if (m.type === 'attributes') atributos(m.target); else m.addedNodes.forEach(anda); } })
    .observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: AT });
  anda(document.documentElement);
})(typeof window === 'undefined' ? globalThis : window);
