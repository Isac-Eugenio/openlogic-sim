/* OpenLogic Lab — biblioteca de símbolos SVG normativos (desenhados do zero).
 *
 * Referências de geometria/convenção (sem afirmar certificação oficial):
 * - IEC 60617 / ABNT NBR 5444: contatos NA/NF, atuadores de pulsador com trava,
 *   cogumelo de emergência, disjuntor com marca de disparo, chave indutiva,
 *   resistor variável (potenciômetro), sinalizador luminoso, motor M / 3~.
 * - ISA 5.1: balões circulares com letras de função acima e número do laço abaixo
 *   (sem linha = campo; linha contínua = painel acessível; tracejada = auxiliar).
 * - ISO 14617-6 / P&ID: tanques, válvulas on-off com atuador, válvulas de controle
 *   com membrana e posição, bombas centrífugas, silo com funil (hopper) e bombas
 *   de saneamento (sucção/captação, recalque e poço submersível).
 * - ISO 1219-1 (portas 1=P, 2=A, 4=B, 3=R, 5=S conforme ISO 11727): envelopes
 *   deslizantes 3/2 e 5/2, cilindros de simples e dupla ação, unidade FRL.
 */
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  let uidSeq = 1;

  function h(tag, attrs, parent) {
    const el = document.createElementNS(NS, tag);
    if (attrs) {
      for (const key of Object.keys(attrs)) {
        const val = attrs[key];
        if (val !== null && val !== undefined) el.setAttribute(key, String(val));
      }
    }
    if (parent) parent.appendChild(el);
    return el;
  }

  function setA(el, name, value) {
    if (!el) return;
    const str = String(value);
    if (el.getAttribute(name) !== str) el.setAttribute(name, str);
  }

  function setT(el, value) {
    if (!el) return;
    const str = String(value);
    if (el.textContent !== str) el.textContent = str;
  }

  function parseHexColor(raw) {
    if (typeof raw !== 'string') return null;
    const m = raw.trim().match(/^#([0-9a-fA-F]{6})$/);
    if (!m) return null;
    return [
      parseInt(m[1].slice(0, 2), 16),
      parseInt(m[1].slice(2, 4), 16),
      parseInt(m[1].slice(4, 6), 16),
    ];
  }

  // Interpola duas cores #RRGGBB; usado na cor por faixa dos analógicos.
  function mixHexColor(low, high, t) {
    const a = parseHexColor(low) || [56, 189, 248];
    const b = parseHexColor(high) || [239, 68, 68];
    const k = Math.max(0, Math.min(1, Number.isFinite(t) ? t : 0));
    const parts = a.map((v, i) => Math.round(v + (b[i] - v) * k));
    return '#' + parts.map((v) => v.toString(16).padStart(2, '0')).join('');
  }

  // Unidade/sufixo configurável do instrumento (ex.: °C, bar, mca, %).
  function unitOf(s) {
    const raw = s && s.obj && s.obj.params ? s.obj.params.unit : '';
    return typeof raw === 'string' ? raw.trim() : '';
  }

  function ln(parent, x1, y1, x2, y2, attrs) {
    return h('line', Object.assign({
      x1, y1, x2, y2,
      stroke: 'currentColor',
      'stroke-width': 1.8,
      'stroke-linecap': 'round',
    }, attrs || {}), parent);
  }

  function txt(parent, x, y, str, size, attrs) {
    const el = h('text', Object.assign({
      x, y,
      'text-anchor': 'middle',
      'dominant-baseline': 'middle',
      fill: 'currentColor',
      stroke: 'none',
      'font-size': size || 10,
      'font-family': 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
    }, attrs || {}), parent);
    el.textContent = str === undefined ? '' : String(str);
    return el;
  }

  // Triângulo de seta apontando na direção (angleDeg em graus: 0 = direita, -90 = cima).
  function arrowHead(parent, tipX, tipY, angleDeg, size) {
    const s = size || 6;
    return h('polygon', {
      // Ponta na origem local, posicionada/rotacionada pelo transform.
      points: `0,0 ${-s},${-s * 0.55} ${-s},${s * 0.55}`,
      transform: `translate(${tipX} ${tipY}) rotate(${angleDeg})`,
      fill: 'currentColor',
      stroke: 'none',
    }, parent);
  }

  function pathArrow(parent, d, tipX, tipY, angleDeg, attrs) {
    const p = h('path', Object.assign({
      d,
      fill: 'none',
      stroke: 'currentColor',
      'stroke-width': 1.8,
      'stroke-linecap': 'round',
      'stroke-linejoin': 'round',
    }, attrs || {}), parent);
    arrowHead(parent, tipX, tipY, angleDeg, 6.5);
    return p;
  }

  // Seta interna de envelope ISO 1219-1: haste + ponta alinhada ao vetor (retorna <g>).
  function flowArrow(parent, x1, y1, x2, y2) {
    const g = h('g', {}, parent);
    const dx = x2 - x1, dy = y2 - y1;
    const len = Math.hypot(dx, dy) || 1;
    const ux = dx / len, uy = dy / len;
    const pull = Math.min(8.5, len * 0.25);
    const tx = x2 - ux * pull;
    const ty = y2 - uy * pull;
    ln(g, x1, y1, tx, ty, { 'stroke-width': 1.8 });
    const bx = tx - ux * 7, by = ty - uy * 7;
    const nx = -uy * 3.8, ny = ux * 3.8;
    h('polygon', {
      points: `${tx.toFixed(2)},${ty.toFixed(2)} ${(bx + nx).toFixed(2)},${(by + ny).toFixed(2)} ${(bx - nx).toFixed(2)},${(by - ny).toFixed(2)}`,
      fill: 'currentColor', stroke: 'none',
    }, g);
    return g;
  }

  // Orifício bloqueado ISO 1219-1 (⊥): linha curta com barra transversal.
  function blockedPort(parent, x, y, fromBottom) {
    const inner = fromBottom ? y - 7 : y + 7;
    ln(parent, x, y, x, inner, { 'stroke-width': 1.8 });
    ln(parent, x - 6, inner, x + 6, inner, { 'stroke-width': 2.2 });
  }

  function springPoints(x1, x2, y, turns) {
    const n = turns || 6;
    const step = (x2 - x1) / n;
    const pts = [`${x1.toFixed(1)},${y}`];
    for (let i = 1; i < n; i++) {
      const px = x1 + step * i;
      const py = i % 2 === 1 ? y - 5 : y + 5;
      pts.push(`${px.toFixed(1)},${py.toFixed(1)}`);
    }
    pts.push(`${x2.toFixed(1)},${y}`);
    return pts.join(' ');
  }

  // Balão ISA 5.1: letras acima, número do laço abaixo.
  // lineMode: 'field' (sem linha), 'panel' (contínua), 'aux' (tracejada).
  function isaBalloon(parent, cx, cy, r, lineMode) {
    const g = h('g', {}, parent);
    h('circle', {
      cx, cy, r,
      fill: 'var(--sym-bg)',
      stroke: 'currentColor',
      'stroke-width': 1.7,
    }, g);
    const line = ln(g, cx - r * 0.86, cy, cx + r * 0.86, cy, { 'stroke-width': 1.3 });
    const letters = txt(g, cx, cy - r * 0.40, '', r > 20 ? 11 : 9, { 'font-weight': '700' });
    const loop = txt(g, cx, cy + r * 0.44, '', r > 20 ? 11.5 : 9);
    function updateBalloon(lettersText, loopText, mode) {
      setT(letters, lettersText);
      setT(loop, loopText);
      const m = mode || lineMode || 'field';
      if (m === 'panel') {
        setA(line, 'display', '');
        setA(line, 'stroke-dasharray', '');
      } else if (m === 'aux') {
        setA(line, 'display', '');
        setA(line, 'stroke-dasharray', '4 3');
      } else {
        setA(line, 'display', 'none');
      }
      // Sem linha: letras e número ficam levemente mais afastados do centro.
      if (r < 20) {
        setA(letters, 'font-size', 8);
        setA(loop, 'font-size', 8);
        setA(letters, 'y', m === 'field' ? cy - 6.0 : cy - 6.4);
        setA(loop, 'y', m === 'field' ? cy + 6.4 : cy + 6.8);
      } else if (m === 'field') {
        setA(letters, 'y', cy - r * 0.34);
        setA(loop, 'y', cy + r * 0.38);
      } else {
        setA(letters, 'y', cy - r * 0.40);
        setA(loop, 'y', cy + r * 0.44);
      }
    }
    updateBalloon('', '', lineMode || 'field');
    return { g, update: updateBalloon };
  }

  function splitDesignation(desig, fallbackLetters, fallbackLoop) {
    const raw = (desig || '').trim();
    const m = raw.match(/^([A-Za-z]{1,4})[-\s]?(\d+)?$/);
    if (m) {
      return [m[1].toUpperCase(), m[2] || fallbackLoop];
    }
    const letters = raw.match(/[A-Za-z]+/);
    const digits = raw.match(/\d+/);
    return [
      (letters ? letters[0] : fallbackLetters).toUpperCase().slice(0, 4),
      digits ? digits[0] : fallbackLoop,
    ];
  }

  function shortTagDesignation(raw) {
    return (raw || '').trim().slice(0, 12);
  }

  // Metadados compartilhados com a dashboard (UI, paleta, propriedades).
  const META = {
    button: {
      label: 'Botão pulsador NA', shortLabel: 'Pulsador NA', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S1', defaultColor: '#2ea85a', min: 0, max: 100,
      zone: 'Entrada digital · Elétrica',
      description: 'Pulsador NA (contato de fechamento IEC 60617). Verdadeiro enquanto pressionado; solto volta a false.',    },
    switch: {
      label: 'Chave seletora c/ trava', shortLabel: 'Chave c/ trava', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S2', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Entrada digital · Elétrica',
      description: 'Chave seletora com posição retida (trava). Cada clique alterna entre true e false.',    },
    lamp: {
      label: 'Sinalizador luminoso', shortLabel: 'Sinalizador', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-H1', defaultColor: '#f5b400', min: 0, max: 100,
      zone: 'Indicação · Elétrica',
      description: 'Sinalizador luminoso IEC 60617. Aceso quando a variável Bool está em true. Cor da lente configurável.',    },
    counter: {
      label: 'Totalizador', shortLabel: 'Totalizador', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: false, hasLineMode: true,
      hasUnit: true, defaultUnit: '',
      defaultDesignation: 'FQ-101', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Indicação numérica · P&ID',
      description: 'Totalizador com balão ISA 5.1 (padrão FQ) e visor do valor atual da variável numérica. Sufixo opcional (ex.: m³, un).',    },
    gauge: {
      label: 'Indicador (PI/FI/LI)', shortLabel: 'Indicador PI', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasUnit: true, defaultUnit: '%', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#f59e0b',
      defaultDesignation: 'PI-101', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Indicação · P&ID',
      description: 'Indicador ISA 5.1 com balão (letras configuráveis: PI, FI, LI...), escala linear entre Mín. e Máx. e unidade editável.',    },
    slider: {
      label: 'Controlador manual (HC)', shortLabel: 'Slider HC', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#22c55e',
      defaultDesignation: 'HC-101', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Entrada analógica · P&ID',
      description: 'Estação de controle manual HC ISA 5.1: arraste o cursor na régua para escrever entre Mín. e Máx.',    },
    speedometer: {
      label: 'Indicador de velocidade', shortLabel: 'Velocímetro SI', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: 'rpm', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#f59e0b',
      defaultDesignation: 'SI-101', defaultColor: '#5aaaff', min: 0, max: 3000,
      zone: 'Indicação · P&ID',
      description: 'Indicador de velocidade SI-101 com agulha proporcional entre Mín. e Máx. e unidade editável (padrão rpm).',    },
    potentiometer: {
      label: 'Potenciômetro', shortLabel: 'Potenciôm.', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      defaultDesignation: '-RP1', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Entrada analógica · Elétrica',
      description: 'Resistor variável -RP1 IEC 60617 com cursor. Arraste verticalmente para ajustar o valor.',    },
    tank: {
      label: 'Tanque / reservatório', shortLabel: 'Tanque TK', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasUnit: true, defaultUnit: '%', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#1d4ed8',
      defaultDesignation: 'TK-101', defaultColor: '#38a3f8', min: 0, max: 100,
      zone: 'Processo · P&ID',
      description: 'Reservatório ISO 14617-6 com nível proporcional entre Mín. e Máx., unidade e balão de indicação TK.',    },
    thermometer: {
      label: 'Temperatura (TI)', shortLabel: 'Termôm. TI', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasUnit: true, defaultUnit: '°C', hasRangeColor: true, rangeLow: '#3b82f6', rangeHigh: '#ef4444',
      defaultDesignation: 'TI-101', defaultColor: '#ef4444', min: 0, max: 100,
      zone: 'Processo · P&ID',
      description: 'Termômetro com bulbo e balão TI ISA 5.1. Coluna proporcional entre Mín. e Máx., unidade/sufixo editável (padrão °C) e cor por faixa.',    },
    motor: {
      label: 'Motor trifásico', shortLabel: 'Motor M 3~', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-M1', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Atuador · Elétrica',
      description: 'Motor assíncrono trifásico IEC 60617 (M, 3~). Rotor anima enquanto a variável Bool está ligada.',    },
    valve: {
      label: 'Válvula on-off (XV)', shortLabel: 'Válvula XV', norm: 'pid', std: 'P&ID / ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: true, hasText: false, hasRange: false, hasLineMode: true,
      defaultDesignation: 'XV-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Atuador · P&ID',
      description: 'Válvula de bloqueio on-off P&ID com atuador pneumático. Bool true = aberta, false = fechada. Clique alterna manualmente.',    },
    botoeira: {
      label: 'Botoeira industrial', shortLabel: 'Botoeira', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: true, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S1', defaultColor: '#2ea85a', min: 0, max: 100,
      zone: 'Entrada digital · Elétrica',
      description: 'Botoeira industrial com cap protetor e contato NA IEC 60617. Mantém Bool true enquanto pressionada.',    },
    sinaleira: {
      label: 'Torre luminosa (HL)', shortLabel: 'Sinaleira HL', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-HL1', defaultColor: '#f5b400', min: 0, max: 100,
      zone: 'Indicação · Elétrica',
      description: 'Coluna/torre luminosa -HL1. O módulo principal acende na cor configurada quando Bool está em true.',    },
    incrementer: {
      label: 'Estação HC ▲/▼', shortLabel: 'HC ▲/▼', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true, hasPasso: true,
      hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#22c55e',
      defaultDesignation: 'HC-101', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Entrada analógica · P&ID',
      description: 'Controlador manual HC ISA 5.1 com botões ▲/▼ que ajustam a variável no passo configurado (padrão 1).',    },
    button_nc: {
      label: 'Pulsador NF (contato abertura)', shortLabel: 'Pulsador NF', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S3', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Entrada digital · Elétrica',
      description: 'Pulsador NF (contato de abertura IEC 60617): solto mantém a variável em true; pressionado leva a false.',    },
    emergency_stop: {
      label: 'Botão de emergência c/ trava', shortLabel: 'Emergência', norm: 'eletrica', std: 'IEC 60617 / ISO 13850',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S0', defaultColor: '#e02424', min: 0, max: 100,
      zone: 'Segurança · Elétrica',
      description: 'Botão cogumelo NF com trava mecânica. Clique trava (tag = false); clique novamente destrava (tag = true).',    },
    breaker: {
      label: 'Disjuntor (-Q)', shortLabel: 'Disjuntor Q', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-Q1', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Proteção · Elétrica',
      description: 'Disjuntor IEC 60617 com marca de disparo e alavanca retida. Alterna o Bool entre ligado (true) e desligado (false).',    },
    proximity_sensor: {
      label: 'Sensor de proximidade indutivo', shortLabel: 'Sensor prox.', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-B1', defaultColor: '#f5b400', min: 0, max: 100,
      zone: 'Sensor · Elétrica',
      description: 'Sensor indutivo com LED. Clique simula chegada/saída do alvo metálico, alternando a variável Bool.',    },
    valve_3_2: {
      label: 'Válvula direcional 3/2', shortLabel: 'Válvula 3/2', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '1V1', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Pneumática · ISO 1219-1',
      description: 'Válvula 3/2 vias ISO 1219-1 com envelopes deslizantes, portas 1(P), 2(A), 3(R) e mola de retorno. Bool false = repouso (2→3); true = acionada (1→2).',    },
    valve_5_2: {
      label: 'Válvula direcional 5/2', shortLabel: 'Válvula 5/2', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '1V1', defaultColor: '#5aaaff', min: 0, max: 100,
      zone: 'Pneumática · ISO 1219-1',
      description: 'Válvula 5/2 vias ISO 1219-1 (portas ISO 11727: 1=P, 2=A, 3=R, 4=B, 5=S). Repouso: 1→2 (P→A) e 4→5; acionada: 1→4 (P→B) e 2→3. Clique alterna.',    },
    cylinder_sa: {
      label: 'Cilindro simples ação', shortLabel: 'Cil. S. Ação', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false, hasStroke: true,
      defaultDesignation: '1A1', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Pneumática · ISO 1219-1',
      description: 'Cilindro de simples ação com mola de retorno ISO 1219-1. Avança no Bool true e retorna pela mola no false, respeitando tempo_curso_ms.',    },
    cylinder_da: {
      label: 'Cilindro dupla ação', shortLabel: 'Cil. D. Ação', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false, hasStroke: true,
      defaultDesignation: '1A1', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Pneumática · ISO 1219-1',
      description: 'Cilindro de dupla ação ISO 1219-1 com dois portos. Curso proporcional no mesmo scan (curso_mm e tempo_curso_ms configuráveis).',    },
    frl: {
      label: 'Unidade de conservação (FRL)', shortLabel: 'Lubrefil FRL', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: 'bar', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#ef4444',
      defaultDesignation: '1Z1', defaultColor: '#38bdf8', min: 0, max: 10,
      zone: 'Preparação de ar · Pneumática',
      description: 'Filtro + regulador com manômetro + lubrificador ISO 1219-1. Arraste na unidade para ajustar a pressão entre Mín. e Máx.; unidade/sufixo editável (padrão bar).',    },
    control_valve: {
      label: 'Válvula de controle (FV/LV/TV)', shortLabel: 'Válv. controle', norm: 'pid', std: 'ISA 5.1 / P&ID',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#f59e0b',
      defaultDesignation: 'FV-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Atuador final · P&ID',
      description: 'Válvula globo com atuador de membrana e indicação de posição 0–100%. Designação editável (FV, LV, TV...).',    },
    pump: {
      label: 'Bomba centrífuga', shortLabel: 'Bomba P-101', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'instrumentacao',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'P-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Equipamento · P&ID',
      description: 'Bomba centrífuga ISO 14617-6. Indica funcionamento quando Bool é true. Clique alterna o estado manualmente.',    },
    manometer: {
      label: 'Manômetro (PI)', shortLabel: 'Manômetro PI', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasUnit: true, defaultUnit: 'bar', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#ef4444',
      defaultDesignation: 'PI-101', defaultColor: '#5aaaff', min: 0, max: 10,
      zone: 'Indicação local · P&ID',
      description: 'Manômetro de pressão PI ISA 5.1 com agulha proporcional entre Mín. e Máx., unidade/sufixo editável (bar, mca, kPa...) e linha de balão configurável.',    },
    process_switch: {
      label: 'Chave de processo (LSH/PSH...)', shortLabel: 'Chave proc.', norm: 'pid', std: 'ISA 5.1',
      category: 'processos', process: 'instrumentacao',
      bool: true, hasText: false, hasRange: false, hasLineMode: true, hasSwitchParams: true,
      defaultDesignation: 'LSH-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Alarme/intertravamento · P&ID',
      description: 'Chave de processo ISA 5.1 (LSH, LSL, PSH, PSL, TSH, TSL): lê variável numérica de origem, compara com setpoint e histerese e escreve Bool na variável de saída.',    },
    silo: {
      label: 'Silo / funil', shortLabel: 'Silo / funil', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'silo',
      bool: false, hasText: false, hasRange: true, hasLineMode: true,
      hasUnit: true, defaultUnit: '%', hasRangeColor: true, rangeLow: '#fbbf24', rangeHigh: '#b45309',
      defaultDesignation: 'SL-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Armazenamento · Saneamento',
      description: 'Silo com corpo cilíndrico e funil cônico (hopper) ISO 14617-6, descarga no fundo e balão SL. Nível de material proporcional entre Mín. e Máx.',    },
    pump_suction: {
      label: 'Bomba de sucção (captação)', shortLabel: 'Bomba sucção', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BS-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Captação · Saneamento',
      description: 'Bomba centrífuga de sucção com poço de captação e válvula de pé ISO 14617-6. Clique alterna o Bool de operação.',    },
    pump_discharge: {
      label: 'Bomba de recalque', shortLabel: 'Bomba recalque', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BR-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Recalque · Saneamento',
      description: 'Bomba centrífuga de recalque com linha de descarga, válvula de retenção e seta de fluxo ISO 14617-6. Clique alterna o Bool de operação.',    },
    well_pump: {
      label: 'Bomba de poço (submersível)', shortLabel: 'Bomba poço', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BP-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Poço tubular · Saneamento',
      description: 'Bomba submersível em poço tubular com filtro, coluna de recalque e cabeça de poço ISO 14617-6. Clique alterna o Bool de operação.',    },
    coil: {
      label: 'Bobina / contator', shortLabel: 'Bobina -K', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-K1', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Acionamento · Elétrica',
      description: 'Bobina de contator/relé -K IEC 60617. Clique alterna a variável Bool; energizada destaca o enrolamento.',
    },
    motor_dc: {
      label: 'Motor CC', shortLabel: 'Motor CC', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-M2', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Acionamento · Elétrica',
      description: 'Motor de corrente contínua IEC 60617 (M com indicação CC). Clique alterna a variável Bool.',
    },
    servo_motor: {
      label: 'Servo motor', shortLabel: 'Servo -M', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-M3', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Acionamento · Elétrica',
      description: 'Servo motor IEC 60617 com acionador SV. Clique alterna a variável Bool.',
    },
    fan: {
      label: 'Ventilador / exaustor', shortLabel: 'Ventilador', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-M4', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Acionamento · Elétrica',
      description: 'Ventilador/exaustor IEC 60617 com pás giratórias. Clique alterna a variável Bool.',
    },
    limit_switch: {
      label: 'Chave fim de curso', shortLabel: 'Fim de curso', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S4', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Comando · Elétrica',
      description: 'Chave fim de curso com rolete IEC 60617, contato NA em repouso. Clique alterna o estado (atuada/repoiso).',
    },
    pressure_switch: {
      label: 'Pressostato', shortLabel: 'Pressostato', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-S5', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Comando · Elétrica',
      description: 'Pressostato como chave de processo elétrica (contato com atuador de pressão). Clique alterna o estado.',
    },
    sinaleira_3: {
      label: 'Torre luminosa tripla', shortLabel: 'Torre tripla', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-HL2', defaultColor: '#f5b400', min: 0, max: 100,
      zone: 'Sinalização · Elétrica',
      description: 'Torre luminosa de 3 módulos (vermelho/âmbar/verde). Bool true acende o verde; false acende o vermelho.',
    },
    buzzer: {
      label: 'Sinaleiro sonoro (buzina)', shortLabel: 'Buzina', norm: 'eletrica', std: 'IEC 60617',
      category: 'eletrica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '-H2', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Sinalização · Elétrica',
      description: 'Sinaleiro sonoro/buzina IEC 60617. Clique alterna o Bool; ativo emite ondas sonoras.',
    },
    compressor: {
      label: 'Compressor de ar', shortLabel: 'Compressor', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '1C1', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Geração de ar · Pneumática',
      description: 'Compressor de ar ISO 1219-1. Clique alterna o Bool (OPERANDO/PARADA).',
    },
    air_receiver: {
      label: 'Reservatório de ar (pulmão)', shortLabel: 'Reserv. de ar', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: 'bar', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#ef4444',
      defaultDesignation: '1T1', defaultColor: '#38bdf8', min: 0, max: 10,
      zone: 'Armazenamento de ar · Pneumática',
      description: 'Reservatório de ar ISO 1219-1 com indicação de pressão (padrão bar, unidade editável).',
    },
    flow_control_valve: {
      label: 'Válvula de fluxo unidirecional', shortLabel: 'Válv. fluxo', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '1V2', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Controle de fluxo · Pneumática',
      description: 'Válvula reguladora de fluxo unidirecional ISO 1219-1 (estrangulamento com retenção). Clique alterna o Bool.',
    },
    vacuum_generator: {
      label: 'Gerador de vácuo (ejetor)', shortLabel: 'Gerador vácuo', norm: 'pneumatica', std: 'ISO 1219-1',
      category: 'pneumatica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: '1G1', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Vácuo · Pneumática',
      description: 'Gerador de vácuo tipo venturi/ejetor ISO 1219-1. Clique alterna o Bool (vácuo ativo).',
    },
    hyd_pump: {
      label: 'Bomba hidráulica', shortLabel: 'Bomba hidrául.', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'HP-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Geração · Hidráulica',
      description: 'Bomba hidráulica ISO 1219-1 (círculo com triângulo cheio apontando para fora). Clique alterna o Bool.',
    },
    hyd_motor: {
      label: 'Motor hidráulico', shortLabel: 'Motor hidrául.', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'HM-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Atuador rotativo · Hidráulica',
      description: 'Motor hidráulico ISO 1219-1 (círculo com triângulo cheio apontando para dentro). Clique alterna o Bool.',
    },
    hyd_cylinder: {
      label: 'Cilindro hidráulico dupla ação', shortLabel: 'Cil. hidráulico', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      hasStroke: true,
      defaultDesignation: 'HY-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Atuador linear · Hidráulica',
      description: 'Cilindro hidráulico de dupla ação ISO 1219-1 com curso animado por tempo_curso_ms, inclusive em STOP.',
    },
    hyd_valve_4_3: {
      label: 'Válvula direcional 4/3 vias', shortLabel: 'Válvula 4/3', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'HV-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Controle direcional · Hidráulica',
      description: 'Válvula direcional 4/3 vias ISO 1219-1 (portas P, T, A, B). Bool true = posição B; false = centro. Clique alterna.',
    },
    hyd_relief_valve: {
      label: 'Válvula de alívio', shortLabel: 'Válv. alívio', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'HV-102', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Proteção · Hidráulica',
      description: 'Válvula de alívio/segurança ISO 1219-1 com mola. Clique alterna o Bool (aliviando/fechada).',
    },
    hyd_accumulator: {
      label: 'Acumulador hidráulico', shortLabel: 'Acumulador', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: 'bar', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#ef4444',
      defaultDesignation: 'HA-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Armazenamento · Hidráulica',
      description: 'Acumulador hidráulico ISO 1219-1 com indicação de pressão (padrão bar, unidade editável).',
    },
    hyd_filter: {
      label: 'Filtro hidráulico', shortLabel: 'Filtro hidrául.', norm: 'hidraulica', std: 'ISO 1219-1',
      category: 'hidraulica', process: '',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: '%', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#ef4444',
      defaultDesignation: 'HF-101', defaultColor: '#f97316', min: 0, max: 100,
      zone: 'Condicionamento · Hidráulica',
      description: 'Filtro hidráulico ISO 1219-1 com indicação de saturação em % (unidade editável, cor por faixa).',
    },
    bucket_elevator: {
      label: 'Elevador de caçambas', shortLabel: 'Elev. caçambas', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'silo',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BE-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Transporte vertical · Silo',
      description: 'Elevador de caçambas para sólidos a granel ISO 14617-6. Clique alterna o Bool (OPERANDO/PARADA).',
    },
    screw_conveyor: {
      label: 'Rosca transportadora', shortLabel: 'Rosca transp.', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'silo',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'SC-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Transporte horizontal · Silo',
      description: 'Rosca transportadora (conveyor de parafuso) ISO 14617-6. Clique alterna o Bool.',
    },
    rotary_valve: {
      label: 'Válvula rotativa (eclusa)', shortLabel: 'Eclusa rotativa', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'silo',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'RV-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Descarga · Silo',
      description: 'Válvula rotativa/eclusa de descarga ISO 14617-6. Clique alterna o Bool; o rotor gira quando ativa.',
    },
    screen: {
      label: 'Gradeamento / peneira', shortLabel: 'Gradeamento', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'GR-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Pré-tratamento · Saneamento',
      description: 'Gradeamento/peneira de saneamento ISO 14617-6. Bool true = fluxo livre/limpo; false = obstruído (clique alterna).',
    },
    blower: {
      label: 'Soprador / aerador', shortLabel: 'Soprador', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BL-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Aeração · Saneamento',
      description: 'Soprador/aerador de lodo ISO 14617-6. Clique alterna o Bool (OPERANDO/PARADA).',
    },
    clarifier: {
      label: 'Decantador / sedimentador', shortLabel: 'Decantador', norm: 'saneamento', std: 'ISO 14617-6',
      category: 'processos', process: 'saneamento',
      bool: false, hasText: false, hasRange: true, hasLineMode: false,
      hasUnit: true, defaultUnit: '%', hasRangeColor: true, rangeLow: '#38bdf8', rangeHigh: '#b45309',
      defaultDesignation: 'DC-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Tratamento · Saneamento',
      description: 'Decantador/sedimentador ISO 14617-6 com indicação de nível de lodo em % (unidade editável).',
    },
    mixer: {
      label: 'Misturador / agitador', shortLabel: 'Misturador', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'producao',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'MX-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Processo · Produção',
      description: 'Misturador/agitador de tanque ISO 14617-6. Clique alterna o Bool (OPERANDO/PARADA).',
    },
    conveyor: {
      label: 'Esteira transportadora', shortLabel: 'Esteira', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'producao',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'CV-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Transporte · Produção',
      description: 'Esteira transportadora ISO 14617-6. Clique alterna o Bool; a correia se move quando ativa.',
    },
    filling_machine: {
      label: 'Envasadora / dosadora', shortLabel: 'Envasadora', norm: 'pid', std: 'ISO 14617-6',
      category: 'processos', process: 'producao',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'FM-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Envase · Produção',
      description: 'Envasadora/dosadora ISO 14617-6. Clique alterna o Bool (ENCHENDO/PARADA).',
    },
    traffic_light: {
      label: 'Semáforo veicular', shortLabel: 'Semáforo', norm: 'automacao', std: 'Automação viária',
      category: 'processos', process: 'transito',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'TL-101', defaultColor: '#22c55e', min: 0, max: 100,
      zone: 'Trânsito · Automação',
      description: 'Semáforo veicular (simbologia didática de automação viária). Bool true = verde/livre; false = vermelho/pare.',
    },
    barrier: {
      label: 'Cancela automática', shortLabel: 'Cancela', norm: 'automacao', std: 'Automação viária',
      category: 'processos', process: 'transito',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'BG-101', defaultColor: '#f59e0b', min: 0, max: 100,
      zone: 'Trânsito · Automação',
      description: 'Cancela automática (simbologia didática de automação viária). Bool true = aberta; false = fechada.',
    },
    loop_detector: {
      label: 'Detector de laço indutivo', shortLabel: 'Laço indutivo', norm: 'automacao', std: 'Automação viária',
      category: 'processos', process: 'transito',
      bool: true, hasText: false, hasRange: false, hasLineMode: false,
      defaultDesignation: 'LD-101', defaultColor: '#38bdf8', min: 0, max: 100,
      zone: 'Trânsito · Automação',
      description: 'Detector de laço indutivo embutido no pavimento. Clique alterna a presença de veículo (Bool).',
    },
  };

  // Construtores de símbolo para o canvas (DOM persistente + update por atributos).
  // Cada builder recebe (root, ctx) e retorna função update(s).
  // s = { obj, tag, num, on, pos01, letters, loop, color }

  const BUILDERS = {
    button(root, ctx) {
      const contactArm = ln(root, 36, 66, 84, 50, { 'stroke-width': 2.2 });
      ln(root, 12, 66, 36, 66);
      ln(root, 84, 66, 108, 66);
      h('circle', { cx: 36, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 84, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);

      const mech = h('g', { 'data-act': 'press', style: 'cursor:pointer' }, root);
      ln(mech, 60, 56, 60, 30, { 'stroke-width': 1.8 });
      ln(mech, 47, 30, 73, 30, { 'stroke-width': 2.4 });
      h('rect', {
        x: 44, y: 17, width: 32, height: 11, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, mech);
      const capTop = h('rect', {
        x: 48, y: 20, width: 24, height: 4, rx: 1,
        fill: ctx.color, stroke: 'none',
      }, mech);
      // Área de clique confortável sobre botão.
      h('rect', { x: 16, y: 12, width: 88, height: 64, fill: 'transparent', stroke: 'none' }, mech);
      const desig = txt(root, 60, 8, '-S1', 10, { 'font-weight': '600' });

      return function update(s) {
        ctx.color = s.color;
        const pressed = s.pressed;
        // Pressionado fecha contato NA.
        setA(contactArm, 'x2', 84);
        setA(contactArm, 'y2', pressed ? 66 : 49);
        setA(contactArm, 'stroke', pressed ? s.color : 'currentColor');
        setA(mech, 'transform', pressed ? 'translate(0 5)' : 'translate(0 0)');
        setA(capTop, 'fill', pressed ? s.color : 'var(--sym-accent-soft, currentColor)');
        setA(capTop, 'fill', pressed ? s.color : s.color);
        setA(capTop, 'opacity', pressed ? 1 : 0.55);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S1');
      };
    },

    botoeira(root, ctx) {
      const contactArm = ln(root, 36, 70, 84, 53, { 'stroke-width': 2.2 });
      ln(root, 12, 70, 36, 70);
      ln(root, 84, 70, 108, 70);
      h('circle', { cx: 36, cy: 70, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 84, cy: 70, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);

      const mech = h('g', { 'data-act': 'press', style: 'cursor:pointer' }, root);
      // Base/collet industrial fixa.
      h('rect', {
        x: 34, y: 26, width: 52, height: 9, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, mech);
      ln(mech, 60, 36, 60, 62, { 'stroke-width': 2 });
      // Cap móvel.
      const cap = h('g', {}, mech);
      h('rect', {
        x: 42, y: 10, width: 36, height: 15, rx: 4,
        fill: sFill(ctx.color), stroke: 'currentColor', 'stroke-width': 1.8,
      }, cap);
      const capInner = h('rect', {
        x: 45, y: 13, width: 30, height: 9, rx: 2.5,
        fill: ctx.color, stroke: 'none',
      }, cap);
      const textLabel = txt(mech, 60, 17.5, '', 7.5, {
        fill: '#ffffff', 'font-weight': '700', 'font-family': 'sans-serif',
      });
      h('rect', { x: 16, y: 6, width: 88, height: 72, fill: 'transparent', stroke: 'none' }, mech);
      const desig = txt(root, 60, 6, '-S1', 9.5, { 'font-weight': '600' });

      return function update(s) {
        ctx.color = s.color;
        const pressed = s.pressed;
        setA(contactArm, 'y2', pressed ? 70 : 53);
        setA(contactArm, 'stroke', pressed ? s.color : 'currentColor');
        setA(cap, 'transform', pressed ? 'translate(0 5)' : 'translate(0 0)');
        setA(capInner, 'fill', s.color);
        setA(textLabel, 'y', 17.5);
        const t = (s.obj.text || '').trim();
        setT(textLabel, t ? t.slice(0, 6).toUpperCase() : '');
        setA(textLabel, 'y', pressed ? 22.5 : 17.5);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S1');
      };
    },

    button_nc(root, ctx) {
      // Contato NF: em repouso fechado, pressionado abre. Marca de contato fixo (barra vertical).
      const contactArm = ln(root, 36, 66, 84, 66, { 'stroke-width': 2.2 });
      ln(root, 12, 66, 36, 66);
      ln(root, 84, 66, 108, 66);
      ln(root, 84, 61, 84, 71, { 'stroke-width': 2.4 });
      h('circle', { cx: 36, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);

      const mech = h('g', { 'data-act': 'press', style: 'cursor:pointer' }, root);
      ln(mech, 60, 56, 60, 30, { 'stroke-width': 1.8 });
      ln(mech, 47, 30, 73, 30, { 'stroke-width': 2.4 });
      h('rect', {
        x: 44, y: 17, width: 32, height: 11, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, mech);
      const capTop = h('rect', {
        x: 48, y: 20, width: 24, height: 4, rx: 1, fill: ctx.color, stroke: 'none',
      }, mech);
      h('rect', { x: 16, y: 12, width: 88, height: 64, fill: 'transparent', stroke: 'none' }, mech);
      const desig = txt(root, 48, 8, '-S3', 10, { 'font-weight': '600' });
      txt(root, 99, 8, 'NF', 8.5, { fill: '#f59e0b', 'font-weight': '700' });

      return function update(s) {
        const pressed = s.pressed;
        setA(contactArm, 'y2', pressed ? 50 : 66);
        setA(contactArm, 'stroke', pressed ? 'currentColor' : s.color);
        setA(mech, 'transform', pressed ? 'translate(0 5)' : 'translate(0 0)');
        setA(capTop, 'fill', s.color);
        setA(capTop, 'opacity', pressed ? 1 : 0.55);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S3');
      };
    },

    emergency_stop(root, ctx) {
      // NF com trava: contato fechado em repouso (!latched), abre ao travar.
      const contactArm = ln(root, 36, 74, 84, 74, { 'stroke-width': 2.2 });
      ln(root, 12, 74, 36, 74);
      ln(root, 84, 74, 108, 74);
      ln(root, 84, 69, 84, 79, { 'stroke-width': 2.4 });
      h('circle', { cx: 36, cy: 74, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);

      // Base/collet com anel de retenção.
      h('rect', {
        x: 30, y: 32, width: 60, height: 8, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      ln(root, 60, 40, 60, 68, { 'stroke-width': 2 });

      const head = h('g', { 'data-act': 'toggle-latch', style: 'cursor:pointer' }, root);
      const dome = h('path', {
        d: 'M 28 29 C 28 14 40 11 60 11 C 80 11 92 14 92 29 Z',
        fill: ctx.color, stroke: 'currentColor', 'stroke-width': 1.8,
      }, head);
      const domeFill = h('path', {
        d: 'M 30 27 C 30 15 41 13 60 13 C 79 13 90 15 90 27 Z',
        fill: ctx.color, stroke: 'none',
      }, head);
      // Marca de seta de destravamento (girar) no colar.
      const latchMark = h('g', {}, root);
      txt(latchMark, 99, 36, '↻', 12, { fill: '#f59e0b', 'font-weight': '700' });
      h('rect', { x: 18, y: 8, width: 92, height: 74, fill: 'transparent', stroke: 'none' }, head);

      const desig = txt(root, 44, 6, '-S0', 9.5, { 'font-weight': '600' });
      txt(root, 102, 6, 'NF', 8.5, { fill: '#f59e0b', 'font-weight': '700' });
      const stateTxt = txt(root, 60, 90, '', 8.5, { 'font-weight': '700' });

      return function update(s) {
        const latched = s.latched;
        setA(domeFill, 'fill', s.color);
        setA(domeFill, 'transform', latched ? 'translate(0 5)' : 'translate(0 0)');
        setA(dome, 'transform', latched ? 'translate(0 5)' : 'translate(0 0)');
        setA(contactArm, 'y2', latched ? 60 : 74);
        setA(contactArm, 'stroke', latched ? 'currentColor' : s.color);
        setA(latchMark, 'opacity', latched ? 1 : 0.25);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S0');
        setT(stateTxt, latched ? 'TRAVADO · FALSE' : 'LIVRE · TRUE');
        setA(stateTxt, 'fill', latched ? '#f87171' : '#4ade80');
      };
    },

    switch(root, ctx) {
      const contactArm = ln(root, 36, 66, 84, 50, { 'stroke-width': 2.2 });
      ln(root, 12, 66, 36, 66);
      ln(root, 84, 66, 108, 66);
      h('circle', { cx: 36, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 84, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);

      const mech = h('g', { 'data-act': 'toggle', style: 'cursor:pointer' }, root);
      // Chave seletora com trava: manípulo giratório com entalhe de retenção.
      h('circle', {
        cx: 60, cy: 28, r: 13,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, mech);
      const lever = h('g', {}, mech);
      ln(lever, 60, 28, 60, 14, { 'stroke-width': 4.5 });
      // Entalhe de trava (símbolo de detenção).
      h('path', {
        d: 'M 74 20 L 78 24 L 74 28',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6,
      }, mech);
      ln(mech, 60, 41, 60, 56, { 'stroke-width': 1.6, 'stroke-dasharray': '3 2' });
      h('rect', { x: 16, y: 10, width: 88, height: 66, fill: 'transparent', stroke: 'none' }, mech);
      const desig = txt(root, 44, 7, '-S2', 10, { 'font-weight': '600' });
      const stateTxt = txt(root, 94, 30, 'I/O', 8.5, { 'font-weight': '700' });

      return function update(s) {
        const on = s.on;
        setA(contactArm, 'y2', on ? 66 : 50);
        setA(contactArm, 'stroke', on ? s.color : 'currentColor');
        setA(lever, 'transform', `rotate(${on ? 42 : -42} 60 28)`);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S2');
        setT(stateTxt, on ? 'I' : 'O');
        setA(stateTxt, 'fill', on ? s.color : 'currentColor');
      };
    },

    breaker(root, ctx) {
      const contactArm = ln(root, 36, 66, 84, 50, { 'stroke-width': 2.4 });
      ln(root, 12, 66, 36, 66);
      ln(root, 84, 66, 108, 66);
      h('circle', { cx: 36, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 84, cy: 66, r: 2.6, fill: 'currentColor', stroke: 'none' }, root);
      // Marca de disparo automático (x) do disjuntor IEC 60617.
      ln(root, 56, 49, 64, 57, { 'stroke-width': 1.8 });
      ln(root, 64, 49, 56, 57, { 'stroke-width': 1.8 });

      const lever = h('g', { 'data-act': 'toggle', style: 'cursor:pointer' }, root);
      const handle = ln(lever, 60, 66, 48, 32, { 'stroke-width': 4.5, 'stroke-linecap': 'round' });
      h('rect', {
        x: 42, y: 24, width: 18, height: 9, rx: 2,
        fill: ctx.color, stroke: 'currentColor', 'stroke-width': 1.4,
      }, lever);
      h('rect', { x: 16, y: 18, width: 88, height: 58, fill: 'transparent', stroke: 'none' }, lever);

      const desig = txt(root, 44, 10, '-Q1', 10, { 'font-weight': '600' });
      const stateTxt = txt(root, 94, 30, '', 8.5, { 'font-weight': '700' });

      return function update(s) {
        const on = s.on;
        setA(contactArm, 'y2', on ? 66 : 50);
        setA(contactArm, 'stroke', on ? s.color : 'currentColor');
        setA(handle, 'x2', on ? 72 : 48);
        setA(handle, 'y2', 32);
        setA(lever.querySelector('rect'), 'x', on ? 63 : 39);
        setA(lever.querySelector('rect'), 'y', 24);
        setA(lever.querySelector('rect'), 'fill', on ? s.color : 'var(--sym-bg)');
        setT(desig, shortTagDesignation(s.obj.designation) || '-Q1');
        setT(stateTxt, on ? 'LIG' : 'DES');
        setA(stateTxt, 'fill', on ? s.color : 'currentColor');
      };
    },

    proximity_sensor(root, ctx) {
      // Corpo do sensor indutivo + face sensível + LED + alvo metálico móvel.
      h('rect', {
        x: 22, y: 28, width: 48, height: 38, rx: 3,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      // Linhas de face sensível / campo magnético (símbolo de proximidade).
      ln(root, 72, 32, 72, 62, { 'stroke-width': 2.6 });
      h('path', {
        d: 'M 78 35 Q 85 47 78 59',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4,
        'stroke-dasharray': '2 2',
      }, root);
      const led = h('circle', { cx: 33, cy: 39, r: 4, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.3 }, root);
      // Contato interno simbólico com losango (chave de proximidade IEC 60617).
      h('path', {
        d: 'M 45 55 L 51 49 L 57 55 L 51 61 Z',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4,
      }, root);
      ln(root, 30, 55, 43, 55);
      ln(root, 59, 55, 66, 55);

      const target = h('g', {}, root);
      h('rect', {
        x: 98, y: 33, width: 14, height: 28, rx: 1.5,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, target);
      ln(target, 101, 38, 109, 38, { 'stroke-width': 1 });
      ln(target, 101, 47, 109, 47, { 'stroke-width': 1 });
      ln(target, 101, 56, 109, 56, { 'stroke-width': 1 });

      // Clique no corpo ou no alvo alterna presença do alvo.
      h('rect', {
        'data-act': 'toggle',
        x: 18, y: 24, width: 98, height: 46, rx: 4,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      const desig = txt(root, 45, 15, '-B1', 10, { 'font-weight': '600' });
      const stateTxt = txt(root, 62, 79, '', 8.5, { 'font-weight': '700' });

      return function update(s) {
        const present = s.pressed || s.on;
        setA(target, 'transform', present ? 'translate(-18 0)' : 'translate(0 0)');
        setA(led, 'fill', present ? s.color : 'var(--sym-bg)');
        setT(desig, shortTagDesignation(s.obj.designation) || '-B1');
        setT(stateTxt, present ? 'ALVO DETECTADO' : 'SEM ALVO');
        setA(stateTxt, 'fill', present ? s.color : 'currentColor');
      };
    },

    potentiometer(root, ctx) {
      // Resistor IEC 60617 retangular com cursor (seta) + botão giratório.
      ln(root, 12, 66, 32, 66);
      ln(root, 88, 66, 108, 66);
      h('rect', {
        x: 32, y: 57, width: 56, height: 18,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      // Resistência graduada interna (trilha).
      ln(root, 36, 66, 84, 66, { 'stroke-width': 1.1, stroke: ctx.color, opacity: 0.65 });

      const knob = h('g', { 'data-drag-value': 'vertical', style: 'cursor:ns-resize' }, root);
      h('circle', {
        cx: 60, cy: 25, r: 14,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6,
      }, knob);
      const notch = ln(knob, 60, 25, 60, 13, { 'stroke-width': 2.6, stroke: ctx.color });
      ln(knob, 40, 11, 40, 13, { 'stroke-width': 1.2 });
      // Cursor do resistor ligado ao eixo do potenciômetro.
      const wiper = h('path', {
        d: 'M 60 39 L 60 49 L 52 56 M 52 56 L 58 54 M 52 56 L 55 50',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6, 'stroke-linecap': 'round',
      }, root);
      h('rect', { x: 36, y: 8, width: 48, height: 70, fill: 'transparent', stroke: 'none' }, knob);

      const desig = txt(root, 95, 24, '-RP1', 9.5, { 'font-weight': '600' });
      const valTxt = txt(root, 60, 87, '', 9, { fill: ctx.color, 'font-weight': '700' });

      return function update(s) {
        const deg = -135 + s.pos01 * 270;
        setA(notch, 'transform', `rotate(${deg.toFixed(1)} 60 25)`);
        // Ponto do cursor desliza sobre o resistor conforme posição.
        const wx = 36 + s.pos01 * 48;
        setA(wiper, 'd', `M 60 39 L ${wx.toFixed(1)} 50 L ${wx.toFixed(1)} 56 M ${(wx - 5).toFixed(1)} 53 L ${wx.toFixed(1)} 57 L ${(wx + 5).toFixed(1)} 53`);
        setT(desig, shortTagDesignation(s.obj.designation) || '-RP1');
        setT(valTxt, Number.isFinite(s.num) ? String(Number(s.num.toFixed(2))) : '—');
      };
    },

    lamp(root, ctx) {
      const glow = h('circle', {
        cx: 60, cy: 42, r: 31, fill: 'var(--obj-color)', opacity: 0, stroke: 'none',
      }, root);
      const body = h('circle', {
        cx: 60, cy: 42, r: 25, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      const cross1 = ln(root, 42.3, 24.3, 77.7, 59.7, { 'stroke-width': 1.8 });
      const cross2 = ln(root, 77.7, 24.3, 42.3, 59.7, { 'stroke-width': 1.8 });
      ln(root, 12, 42, 35, 42);
      ln(root, 85, 42, 108, 42);

      return function update(s) {
        setA(body, 'fill', s.on ? s.color : 'var(--sym-bg)');
        setA(glow, 'opacity', s.on ? 0.28 : 0);
        setA(cross1, 'stroke', s.on ? '#111111' : 'currentColor');
        setA(cross2, 'stroke', s.on ? '#111111' : 'currentColor');
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
      };
    },

    sinaleira(root, ctx) {
      // Torre de 3 módulos com módulo principal (central) controlado pelo Bool.
      ln(root, 60, 86, 60, 98, { 'stroke-width': 4 });
      h('rect', {
        x: 44, y: 98, width: 32, height: 7, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      h('rect', {
        x: 40, y: 14, width: 40, height: 7, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      // Lentes superior e inferior (desligadas, estrutura da coluna).
      h('rect', {
        x: 42, y: 22, width: 36, height: 18, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      ln(root, 42, 41, 78, 41, { 'stroke-width': 1.4 });
      h('rect', {
        x: 42, y: 62, width: 36, height: 21, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      // Módulo central: lente ativa.
      const glow = h('ellipse', {
        cx: 60, cy: 51, rx: 28, ry: 20, fill: 'var(--obj-color)', opacity: 0, stroke: 'none',
      }, root);
      const lens = h('rect', {
        x: 42, y: 42, width: 36, height: 19, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.7,
      }, root);
      const desig = txt(root, 100, 26, '-HL1', 9.5, { 'font-weight': '600' });
      const st = txt(root, 100, 51, '', 8.5, { 'font-weight': '700' });

      return function update(s) {
        setA(lens, 'fill', s.on ? s.color : 'var(--sym-bg)');
        setA(lens, 'stroke', s.on ? s.color : 'currentColor');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.24 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-HL1');
        setT(st, s.on ? 'ON' : 'OFF');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    motor(root, ctx) {
      // IEC 60617: círculo M + 3~ e três terminais U/V/W.
      const glow = h('circle', {
        cx: 60, cy: 48, r: 34, fill: 'none', stroke: 'var(--obj-color)',
        'stroke-width': 2, 'stroke-dasharray': '8 6', opacity: 0,
      }, root);
      const body = h('circle', {
        cx: 60, cy: 48, r: 29, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      const mTxt = txt(root, 60, 41, 'M', 19, { 'font-weight': '700' });
      const phTxt = txt(root, 60, 63, '3~', 11, { 'font-weight': '700' });
      ln(root, 48, 77, 48, 90, { 'stroke-width': 1.8 });
      ln(root, 60, 77, 60, 90, { 'stroke-width': 1.8 });
      ln(root, 72, 77, 72, 90, { 'stroke-width': 1.8 });
      txt(root, 41, 92, 'U', 7.5);
      txt(root, 53, 92, 'V', 7.5);
      txt(root, 65, 92, 'W', 7.5);
      const desig = txt(root, 103, 28, '-M1', 9.5, { 'font-weight': '600' });
      const st = txt(root, 103, 48, '', 8.5, { 'font-weight': '700' });

      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(mTxt, 'fill', s.on ? s.color : 'currentColor');
        setA(phTxt, 'fill', s.on ? s.color : 'currentColor');
        setA(glow, 'stroke', s.color);
        setA(glow, 'opacity', s.on ? 0.8 : 0);
        setA(glow, 'class', s.on ? 'sym-spin-ring' : '');
        setT(desig, shortTagDesignation(s.obj.designation) || '-M1');
        setT(st, s.on ? 'GIRANDO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    valve(root, ctx) {
      // Válvula de bloqueio on-off P&ID: corpo bowtie + atuador pneumático + haste/porta móvel.
      ln(root, 8, 74, 28, 74);
      ln(root, 92, 74, 112, 74);
      const leftTri = h('path', {
        d: 'M 28 60 L 60 74 L 28 88 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      const rightTri = h('path', {
        d: 'M 92 60 L 60 74 L 92 88 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      const flowFillL = h('path', { d: 'M 30 62 L 58 74 L 30 86 Z', fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const flowFillR = h('path', { d: 'M 90 62 L 62 74 L 90 86 Z', fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      // Haste e porta móvel (sobe ao abrir).
      const stem = ln(root, 60, 74, 60, 40, { 'stroke-width': 2.2 });
      const gate = ln(root, 46, 74, 74, 74, { 'stroke-width': 4, 'stroke': '#ef4444' });
      // Atuador pneumático de diafragma.
      h('path', {
        d: 'M 36 38 A 24 16 0 0 1 84 38 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      ln(root, 60, 38, 60, 24, { 'stroke-width': 1.6 });
      // Bobina solenoide auxiliar (piloto XV).
      h('rect', {
        x: 82, y: 26, width: 14, height: 12,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.4,
      }, root);
      ln(root, 84, 44, 84, 22, { 'stroke-width': 1.2 });
      ln(root, 78, 44, 90, 44, { 'stroke-width': 1.2 });

      const bubble = isaBalloon(root, 22, 22, 15, 'field');
      const st = txt(root, 60, 102, '', 9, { 'font-weight': '700' });
      const click = h('rect', {
        'data-act': 'toggle',
        x: 8, y: 20, width: 104, height: 76, fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        const open = s.on;
        const gateY = open ? 58 : 74;
        setA(gate, 'y1', gateY);
        setA(gate, 'y2', gateY);
        setA(gate, 'stroke', open ? s.color : '#ef4444');
        setA(stem, 'y1', gateY);
        setA(flowFillL, 'fill', s.color);
        setA(flowFillR, 'fill', s.color);
        setA(flowFillL, 'opacity', open ? 0.45 : 0);
        setA(flowFillR, 'opacity', open ? 0.45 : 0);
        setA(leftTri, 'stroke', open ? s.color : 'currentColor');
        setA(rightTri, 'stroke', open ? s.color : 'currentColor');
        bubble.update(s.letters || 'XV', s.loop || loopNumber(s.obj.designation, '101'), s.obj.params ? s.obj.params.line_mode : 'field');
        setT(st, open ? 'ABERTA' : 'FECHADA');
        setA(st, 'fill', open ? s.color : '#f87171');
        void click;
      };
    },

    valve_3_2(root, ctx) {
      // ISO 1219-1 + ISO 11727 (1=P, 2=A, 3=R): envelopes deslizantes sob portas fixas.
      // Solenoide fixa à esquerda empurra carretel p/ direita (+EW): envelope acionado
      // (à esquerda em repouso) entra sob as portas. Mola à direita retorna ao soltar.
      const EW = 40;
      const PX = 72;            // envelope de repouso: [PX, PX+EW] sob as portas fixas
      const ax = PX - EW;       // envelope acionado em repouso: [PX-EW, PX]
      const topY = 28, botY = 68;
      const o1 = 8, o2 = 20, o3 = 30;   // posições relativas dentro de cada envelope
      const yMid = (topY + botY) / 2;
      const springFree = 74;    // comprimido: 74 - 40 = 34px (sem sobrepor voltas)
      const capX = PX + EW + springFree;
      const turns = 4;

      // Conexões externas fixas e numeração ISO 11727 sobre o envelope de repouso.
      ln(root, PX + o2, topY, PX + o2, 13);
      txt(root, PX + o2, 7, '2', 10, { 'font-weight': '700' });
      ln(root, PX + o1, botY, PX + o1, 82);
      txt(root, PX + o1, 92, '1', 10, { 'font-weight': '700' });
      txt(root, PX + o1 - 11, 82, 'P', 7.5, { opacity: 0.7 });
      ln(root, PX + o3, botY, PX + o3, 79);
      h('path', {
        d: `M ${PX + o3 - 5} 79 L ${PX + o3 + 5} 79 L ${PX + o3} 86 Z`,
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.3,
      }, root);
      txt(root, PX + o3, 94, '3', 10, { 'font-weight': '700' });
      txt(root, PX + o3 + 12, 81, 'R', 7.5, { opacity: 0.7 });

      const spool = h('g', {}, root);

      // Envelope acionado (à esquerda em repouso): 1 → 2 (P→A), 3 bloqueado.
      const actBoxBg = h('rect', {
        x: ax, y: topY, width: EW, height: botY - topY,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, spool);
      const actTint = h('rect', {
        x: ax, y: topY, width: EW, height: botY - topY,
        fill: ctx.color, opacity: 0, stroke: 'none',
      }, spool);
      const actF = flowArrow(spool, ax + o1, botY - 1, ax + o2, topY + 1);
      blockedPort(spool, ax + o3, botY, true);

      // Envelope de repouso: 1 bloqueado, 2 → 3 (A→R).
      const restBoxBg = h('rect', {
        x: PX, y: topY, width: EW, height: botY - topY,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, spool);
      const restTint = h('rect', {
        x: PX, y: topY, width: EW, height: botY - topY,
        fill: ctx.color, opacity: 0.12, stroke: 'none',
      }, spool);
      blockedPort(spool, PX + o1, botY, true);
      const restF = flowArrow(spool, PX + o2, topY + 1, PX + o3, botY - 1);

      // Solenoide (esquerda, fixa) e haste de empurrar.
      h('rect', {
        x: ax - 26, y: topY + 11, width: 24, height: botY - topY - 22,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.7,
      }, root);
      ln(root, ax - 14, topY + 11, ax - 14, botY - 11, { 'stroke-width': 1.1 });
      txt(root, ax - 14, yMid, 'Y', 8, { opacity: 0.75 });
      const pushPin = ln(root, ax - 2, yMid, ax, yMid, { 'stroke-width': 1.8 });

      // Mola de retorno (direita) contra parede de referência fixa.
      ln(root, capX, topY + 9, capX, botY - 9, { 'stroke-width': 2 });
      ln(root, capX, yMid, capX + 7, yMid, { 'stroke-width': 1.5 });
      const spring = h('polyline', {
        points: springPoints(PX + EW, capX, yMid, turns),
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6,
      }, root);

      const desig = txt(root, 150, 11, '1V1', 9.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 0, y: 0, width: 198, height: 100,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      function paintFlow(g, col) {
        setA(g.firstChild, 'stroke', col);
        setA(g.lastChild, 'fill', col);
      }

      return function update(s) {
        const act = s.on;
        const shift = act ? EW : 0;
        setA(spool, 'transform', `translate(${shift} 0)`);
        setA(pushPin, 'x2', ax + shift);
        setA(spring, 'points', springPoints(PX + EW + shift, capX, yMid, turns));
        setA(actTint, 'fill', s.color);
        setA(restTint, 'fill', s.color);
        setA(actTint, 'opacity', act ? 0.12 : 0);
        setA(restTint, 'opacity', act ? 0 : 0.12);
        paintFlow(actF, act ? s.color : 'currentColor');
        paintFlow(restF, act ? 'currentColor' : s.color);
        setA(actBoxBg, 'stroke', act ? s.color : 'currentColor');
        setA(restBoxBg, 'stroke', act ? 'currentColor' : s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '1V1');
      };
    },

    valve_5_2(root, ctx) {
      // ISO 1219-1 + ISO 11727: 1=P, 2=A, 3=R, 4=B, 5=S.
      // Repouso: 1→2 (P→A) e 4→5 (B→S), 3 bloqueado.
      // Acionada: 1→4 (P→B) e 2→3 (A→R), 5 bloqueado. Sem cruzamento de linhas.
      const EW = 62;
      const PX = 88;            // envelope de repouso: [88, 150]
      const ax = PX - EW;       // envelope acionado: [26, 88]
      const topY = 28, botY = 72;
      const o2 = 16, o4 = 46, o3 = 16, o1 = 31, o5 = 46;
      const yMid = (topY + botY) / 2;
      const springFree = 96;    // comprimido: 96 - 62 = 34px
      const capX = PX + EW + springFree;
      const turns = 5;

      // Portas externas fixas alinhadas com o envelope de repouso.
      ln(root, PX + o2, topY, PX + o2, 13);
      ln(root, PX + o4, topY, PX + o4, 13);
      txt(root, PX + o2, 7, '2', 10, { 'font-weight': '700' });
      txt(root, PX + o4, 7, '4', 10, { 'font-weight': '700' });
      txt(root, PX + o2 - 11, 15, 'A', 7.5, { opacity: 0.7 });
      txt(root, PX + o4 + 11, 15, 'B', 7.5, { opacity: 0.7 });

      ln(root, PX + o3, botY, PX + o3, 84);
      ln(root, PX + o1, botY, PX + o1, 88);
      ln(root, PX + o5, botY, PX + o5, 84);
      txt(root, PX + o3 - 4, 96, '3', 10, { 'font-weight': '700' });
      txt(root, PX + o1, 99, '1', 10, { 'font-weight': '700' });
      txt(root, PX + o5 + 4, 96, '5', 10, { 'font-weight': '700' });
      txt(root, PX + o1 - 10, 84, 'P', 7.5, { opacity: 0.7 });
      txt(root, PX + o3 - 13, 82, 'R', 7.5, { opacity: 0.7 });
      txt(root, PX + o5 + 13, 82, 'S', 7.5, { opacity: 0.7 });

      const spool = h('g', {}, root);

      // Envelope acionado (esquerda em repouso): 1 → 4 (P→B), 2 → 3 (A→R), 5 bloqueado.
      const actBoxBg = h('rect', {
        x: ax, y: topY, width: EW, height: botY - topY,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, spool);
      const actTint = h('rect', {
        x: ax, y: topY, width: EW, height: botY - topY,
        fill: ctx.color, opacity: 0, stroke: 'none',
      }, spool);
      const actF1 = flowArrow(spool, ax + o1, botY - 1, ax + o4, topY + 1);
      const actF2 = flowArrow(spool, ax + o2, topY + 1, ax + o3, botY - 1);
      blockedPort(spool, ax + o5, botY, true);

      // Envelope de repouso (sob as portas): 1 → 2 (P→A), 4 → 5 (B→S), 3 bloqueado.
      const restBoxBg = h('rect', {
        x: PX, y: topY, width: EW, height: botY - topY,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, spool);
      const restTint = h('rect', {
        x: PX, y: topY, width: EW, height: botY - topY,
        fill: ctx.color, opacity: 0.12, stroke: 'none',
      }, spool);
      const restF1 = flowArrow(spool, PX + o1, botY - 1, PX + o2, topY + 1);
      const restF2 = flowArrow(spool, PX + o4, topY + 1, PX + o5, botY - 1);
      blockedPort(spool, PX + o3, botY, true);

      // Solenoide à esquerda (fixa) e mola à direita (contra parede fixa).
      h('rect', {
        x: ax - 26, y: topY + 11, width: 24, height: botY - topY - 22,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.7,
      }, root);
      ln(root, ax - 14, topY + 11, ax - 14, botY - 11, { 'stroke-width': 1.1 });
      txt(root, ax - 14, yMid, 'Y', 8, { opacity: 0.75 });
      const pushPin = ln(root, ax - 2, yMid, ax, yMid, { 'stroke-width': 1.8 });
      ln(root, capX, topY + 9, capX, botY - 9, { 'stroke-width': 2 });
      ln(root, capX, yMid, capX + 7, yMid, { 'stroke-width': 1.5 });
      const spring = h('polyline', {
        points: springPoints(PX + EW, capX, yMid, turns),
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6,
      }, root);

      const desig = txt(root, capX - 42, 11, '1V1', 9.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: ax - 30, y: 0, width: capX - ax + 44, height: 104,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      function paintFlow(g, col) {
        setA(g.firstChild, 'stroke', col);
        setA(g.lastChild, 'fill', col);
      }

      return function update(s) {
        const act = s.on;
        const shift = act ? EW : 0;
        setA(spool, 'transform', `translate(${shift} 0)`);
        setA(pushPin, 'x2', ax + shift);
        setA(spring, 'points', springPoints(PX + EW + shift, capX, yMid, turns));
        setA(actTint, 'fill', s.color);
        setA(restTint, 'fill', s.color);
        setA(actTint, 'opacity', act ? 0.12 : 0);
        setA(restTint, 'opacity', act ? 0 : 0.12);
        paintFlow(actF1, act ? s.color : 'currentColor');
        paintFlow(actF2, act ? s.color : 'currentColor');
        paintFlow(restF1, act ? 'currentColor' : s.color);
        paintFlow(restF2, act ? 'currentColor' : s.color);
        setA(actBoxBg, 'stroke', act ? s.color : 'currentColor');
        setA(restBoxBg, 'stroke', act ? 'currentColor' : s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '1V1');
      };
    },

    cylinder_sa(root, ctx) {
      // Corpo do cilindro + êmbolo + haste + mola de retorno interna.
      ln(root, 18, 48, 32, 48);
      h('rect', {
        x: 32, y: 32, width: 62, height: 32,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      const spring = h('polyline', {
        points: '', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      const piston = ln(root, 46, 33, 46, 63, { 'stroke-width': 4.5, 'stroke-linecap': 'butt' });
      const rod = ln(root, 46, 48, 104, 48, { 'stroke-width': 5, 'stroke-linecap': 'butt' });
      txt(root, 18, 66, '1', 10, { 'font-weight': '700' });
      const desig = txt(root, 62, 17, '1A1', 10, { 'font-weight': '700' });
      const st = txt(root, 62, 79, '', 8.5, { 'font-weight': '700' });

      // Área clicável (alterna comando de ar manualmente).
      h('rect', {
        'data-act': 'toggle', x: 28, y: 24, width: 116, height: 48,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        const pos = Math.max(0, Math.min(1, s.pos));
        const px = 45 + pos * 32;       // êmbolo: 45 (recolhido) .. 77 (avançado)
        const rodTip = 96 + pos * 42;   // ponta da haste
        setA(piston, 'x1', px);
        setA(piston, 'x2', px);
        setA(rod, 'x1', px);
        setA(rod, 'x2', rodTip);
        setA(rod, 'stroke', pos > 0.02 ? s.color : 'currentColor');
        setA(spring, 'points', springPoints(px + 2.5, 91, 48, 6));
        setT(desig, shortTagDesignation(s.obj.designation) || '1A1');
        setT(st, `curso ${Math.round(pos * 100)}%`);
      };
    },

    cylinder_da(root, ctx) {
      ln(root, 18, 48, 32, 48);
      ln(root, 84, 64, 84, 75);
      h('rect', {
        x: 32, y: 32, width: 62, height: 32,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      const piston = ln(root, 46, 33, 46, 63, { 'stroke-width': 4.5, 'stroke-linecap': 'butt' });
      const rod = ln(root, 46, 48, 104, 48, { 'stroke-width': 5, 'stroke-linecap': 'butt' });
      txt(root, 18, 62, '1', 10, { 'font-weight': '700' });
      txt(root, 91, 73, '2', 10, { 'font-weight': '700' });
      const desig = txt(root, 62, 17, '1A1', 10, { 'font-weight': '700' });
      const st = txt(root, 56, 89, '', 8.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 28, y: 24, width: 116, height: 46,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        const pos = Math.max(0, Math.min(1, s.pos));
        const px = 45 + pos * 32;
        const rodTip = 96 + pos * 42;
        setA(piston, 'x1', px);
        setA(piston, 'x2', px);
        setA(rod, 'x1', px);
        setA(rod, 'x2', rodTip);
        setA(rod, 'stroke', pos > 0.02 ? s.color : 'currentColor');
        setT(desig, shortTagDesignation(s.obj.designation) || '1A1');
        const curso = s.obj.params ? s.obj.params.curso_mm : 100;
        setT(st, `${Math.round(pos * curso)} / ${Math.round(curso)} mm`);
      };
    },

    frl(root, ctx) {
      // Unidade FRL ISO 1219-1: filtro + regulador (com manômetro) + lubrificador em cercado tracejado.
      ln(root, 2, 58, 18, 58, { 'stroke-width': 2 });
      ln(root, 106, 58, 124, 58, { 'stroke-width': 2 });
      txt(root, 7, 48, '1', 9, { 'font-weight': '700' });
      txt(root, 120, 48, '2', 9, { 'font-weight': '700' });

      h('rect', {
        x: 14, y: 36, width: 96, height: 44, rx: 3,
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.1,
        'stroke-dasharray': '7 2 1.5 2',
      }, root);
      // Filtro (20..46)
      h('rect', { x: 20, y: 42, width: 26, height: 32, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      ln(root, 24, 63, 42, 63, { 'stroke-width': 1.2, 'stroke-dasharray': '2 2' });
      const drop1 = h('path', { d: 'M 33 65 C 30 70 30 72 33 72 C 36 72 36 70 33 65 Z', fill: ctx.color, stroke: 'none', opacity: 0.8 }, root);
      // Regulador (52..78) com diafragma e mola
      h('rect', { x: 52, y: 42, width: 26, height: 32, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      ln(root, 53, 53, 77, 53, { 'stroke-width': 1.8 });
      ln(root, 65, 46, 65, 42, { 'stroke-width': 1.4 });
      ln(root, 56, 46, 74, 46, { 'stroke-width': 1.4 });
      // Linha piloto do regulador
      ln(root, 65, 53, 65, 70, { 'stroke-width': 1.1, 'stroke-dasharray': '2 2' });
      // Lubrificador (84..110 -> caixa 84..106? ajuste dentro do cercado: x=82..106)
      h('rect', { x: 82, y: 42, width: 24, height: 32, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      const drop2 = h('path', { d: 'M 94 49 C 90 55 90 59 94 59 C 98 59 98 55 94 49 Z', fill: ctx.color, stroke: 'none', opacity: 0.85 }, root);
      ln(root, 86, 66, 102, 66, { 'stroke-width': 1.1 });

      // Conexões internas horizontais entre módulos.
      ln(root, 46, 58, 52, 58, { 'stroke-width': 1.8 });
      ln(root, 78, 58, 82, 58, { 'stroke-width': 1.8 });

      // Manômetro acima do regulador com agulha em bar.
      ln(root, 65, 42, 65, 33, { 'stroke-width': 1.6 });
      const gCircle = h('circle', { cx: 65, cy: 20, r: 13, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      const needle = ln(root, 65, 20, 65, 10, { 'stroke-width': 1.6, stroke: ctx.color });
      h('circle', { cx: 65, cy: 20, r: 1.8, fill: 'currentColor', stroke: 'none' }, root);

      const desig = txt(root, 116, 16, '1Z1', 9, { 'font-weight': '600' });
      const val = txt(root, 65, 94, '', 10, { 'font-weight': '700' });
      const hint = txt(root, 65, 106, 'arraste p/ ajustar', 7.5, { opacity: 0.7, 'font-family': 'sans-serif' });

      h('rect', {
        'data-drag-value': 'vertical', x: 2, y: 30, width: 124, height: 50,
        fill: 'transparent', stroke: 'none', style: 'cursor:ns-resize',
      }, root);

      return function update(s) {
        const deg = -120 + s.pos01 * 240;
        const u = unitOf(s);
        setA(needle, 'transform', `rotate(${deg.toFixed(1)} 65 20)`);
        setA(needle, 'stroke', s.color);
        setA(gCircle, 'stroke', s.color);
        setA(drop1, 'fill', s.color);
        setA(drop2, 'fill', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '1Z1');
        const valStr = Number.isFinite(s.num) ? s.num.toFixed(2) : '0.00';
        setT(val, u ? `${valStr} ${u}` : valStr);
        setA(val, 'fill', s.color);
        setA(val, 'font-size', (valStr.length + u.length > 10) ? 8.5 : 10);
        void hint;
      };
    },

    counter(root, ctx) {
      const bubble = isaBalloon(root, 60, 28, 24, 'field');
      ln(root, 60, 52, 60, 62, { 'stroke-width': 1.4 });
      h('rect', {
        x: 12, y: 62, width: 96, height: 30, rx: 4,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      const val = txt(root, 60, 77.5, '0', 16, { 'font-weight': '700' });
      const st = txt(root, 60, 102, '', 8.5, { opacity: 0.85 });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        bubble.update(s.letters || 'FQ', s.loop || '101', lm);
        const raw = s.tag && s.tag.value !== null && s.tag.value !== undefined ? s.tag.value : '—';
        const u = unitOf(s);
        const txtVal = u ? `${raw} ${u}` : String(raw);
        setT(val, txtVal);
        setA(val, 'fill', s.color);
        setA(val, 'font-size', txtVal.length > 10 ? 9.5 : (txtVal.length > 6 ? 12 : 16));
        setT(st, s.obj.tag_name || '');
      };
    },

    gauge(root, ctx) {
      const bubble = isaBalloon(root, 60, 28, 25, 'field');
      ln(root, 60, 53, 60, 62, { 'stroke-width': 1.3 });
      // Régua com ponteiro e ticks.
      h('rect', {
        x: 14, y: 62, width: 92, height: 14, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6,
      }, root);
      const fill = h('rect', { x: 16, y: 64, width: 0, height: 10, fill: ctx.color, opacity: 0.35 }, root);
      for (let i = 0; i <= 4; i++) {
        const tx = 14 + (92 * i) / 4;
        ln(root, tx, 76, tx, 80, { 'stroke-width': 1.2 });
      }
      const pointer = h('path', {
        d: 'M -5 0 L 5 0 L 0 -7 Z',
        fill: ctx.color, stroke: 'none',
      }, root);
      txt(root, 14, 87, '', 7.5);
      const minTxt = txt(root, 14, 88, '', 7.5);
      const maxTxt = txt(root, 106, 88, '', 7.5);
      const val = txt(root, 60, 102, '', 10.5, { 'font-weight': '700' });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        bubble.update(s.letters || 'PI', s.loop || '101', lm);
        const x = 16 + s.pos01 * 88;
        setA(fill, 'width', Math.max(0, x - 16).toFixed(1));
        setA(fill, 'fill', s.color);
        setA(pointer, 'transform', `translate(${x.toFixed(1)} 84)`);
        setA(pointer, 'fill', s.color);
        setT(minTxt, String(s.obj.min));
        setT(maxTxt, String(s.obj.max));
        const u = unitOf(s);
        const numStr = Number.isFinite(s.num) ? String(Number(s.num.toFixed(2))) : '—';
        const valStr = u ? `${numStr} ${u}` : numStr;
        setT(val, valStr);
        setA(val, 'fill', s.color);
        setA(val, 'font-size', valStr.length > 10 ? 8.5 : 10.5);
      };
    },

    manometer(root, ctx) {
      // Manômetro PI ISA 5.1 em bar com agulha e escala radial.
      const cx = 60, cy = 54, r = 34;
      const glow = h('circle', { cx, cy, r: r + 4, fill: 'none', stroke: ctx.color, 'stroke-width': 2, opacity: 0.15 }, root);
      h('circle', { cx, cy, r, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      // Escala circular superior (de -135° a +135° partindo de cima).
      for (let i = 0; i <= 10; i++) {
        const a = ((-135 + i * 27 - 90) * Math.PI) / 180;
        const major = i % 5 === 0;
        const r1 = major ? 23 : 26;
        const r2 = 30;
        ln(root,
          cx + r1 * Math.cos(a), cy + r1 * Math.sin(a),
          cx + r2 * Math.cos(a), cy + r2 * Math.sin(a),
          { 'stroke-width': major ? 1.8 : 1.1 });
      }
      const piLabel = txt(root, 60, 42, 'PI', 10, { 'font-weight': '700' });
      const needle = ln(root, 60, 60, 60, 27, { 'stroke-width': 2.4, stroke: ctx.color, 'stroke-linecap': 'round' });
      h('circle', { cx: 60, cy: 60, r: 3, fill: 'currentColor', stroke: 'none' }, root);
      const val = txt(root, 60, 74, '', 9, { 'font-weight': '700' });
      const unit = txt(root, 60, 99, 'bar', 9, { opacity: 0.85 });
      const desig = txt(root, 102, 18, '', 8.5);

      // Linha externa do balão ISA (acima do instrumento): nenhuma / contínua / tracejada.
      const extLine = ln(root, 60, 20, 60, 6, { 'stroke-width': 1.5 });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        const deg = -135 + s.pos01 * 270;
        setA(needle, 'transform', `rotate(${deg.toFixed(1)} 60 60)`);
        setA(needle, 'stroke', s.color);
        setA(glow, 'stroke', s.color);
        setT(piLabel, (s.letters || 'PI').slice(0, 3));
        setT(val, Number.isFinite(s.num) ? s.num.toFixed(1) : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 7 ? 7.5 : 9);
        setT(desig, s.loop || '');
        if (lm === 'panel') {
          setA(extLine, 'display', '');
          setA(extLine, 'stroke-dasharray', '');
        } else if (lm === 'aux') {
          setA(extLine, 'display', '');
          setA(extLine, 'stroke-dasharray', '4 3');
        } else {
          setA(extLine, 'display', 'none');
        }
      };
    },

    slider(root, ctx) {
      const bubble = isaBalloon(root, 60, 26, 23, 'field');
      ln(root, 60, 49, 60, 58, { 'stroke-width': 1.3 });
      // Trilho do slider (arraste horizontal direto sobre a régua).
      h('rect', {
        x: 12, y: 64, width: 96, height: 12, rx: 6,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      const fill = h('rect', { x: 14, y: 66, width: 0, height: 8, rx: 4, fill: ctx.color, opacity: 0.45 }, root);
      const knob = h('g', {}, root);
      h('rect', {
        x: -5, y: -12, width: 10, height: 24, rx: 3,
        fill: ctx.color, stroke: 'currentColor', 'stroke-width': 1.4,
      }, knob);
      for (let i = 0; i <= 4; i++) {
        const tx = 12 + (96 * i) / 4;
        ln(root, tx, 79, tx, 82, { 'stroke-width': 1.1 });
      }
      h('rect', {
        'data-drag-value': 'horizontal-track', 'data-x0': '14', 'data-x1': '106',
        x: 4, y: 52, width: 112, height: 36, fill: 'transparent', stroke: 'none', style: 'cursor:ew-resize',
      }, root);
      const val = txt(root, 60, 96, '', 10, { 'font-weight': '700' });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        bubble.update(s.letters || 'HC', s.loop || '101', lm);
        const x = 14 + s.pos01 * 92;
        setA(fill, 'width', Math.max(0, x - 14).toFixed(1));
        setA(fill, 'fill', s.color);
        setA(knob, 'transform', `translate(${x.toFixed(1)} 70)`);
        setA(knob.firstChild, 'fill', s.color);
        setT(val, Number.isFinite(s.num) ? String(Number(s.num.toFixed(2))) : '—');
      };
    },

    incrementer(root, ctx) {
      const bubble = isaBalloon(root, 44, 30, 23, 'field');
      // Botões ▲ e ▼ com área de clique ampla.
      const up = h('g', { 'data-act': 'step', 'data-dir': '1', style: 'cursor:pointer' }, root);
      h('rect', { x: 76, y: 6, width: 36, height: 26, rx: 4, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5 }, up);
      h('path', { d: 'M 86 25 L 94 13 L 102 25 Z', fill: ctx.color, stroke: 'none' }, up);

      const down = h('g', { 'data-act': 'step', 'data-dir': '-1', style: 'cursor:pointer' }, root);
      h('rect', { x: 76, y: 36, width: 36, height: 26, rx: 4, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5 }, down);
      const downTri = h('path', { d: 'M 86 43 L 94 55 L 102 43 Z', fill: ctx.color, stroke: 'none' }, down);

      h('rect', {
        x: 14, y: 64, width: 62, height: 24, rx: 3,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      const val = txt(root, 45, 76.5, '0', 13, { 'font-weight': '700' });
      const passoTxt = txt(root, 96, 74, '', 8);

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        bubble.update(s.letters || 'HC', s.loop || '101', lm);
        const raw = s.tag && s.tag.value !== null ? s.tag.value : '—';
        setT(val, String(raw));
        setA(val, 'fill', s.color);
        const passo = s.obj.params ? s.obj.params.passo : 1;
        setT(passoTxt, `Δ${passo}`);
        setA(up.querySelector('path'), 'fill', s.color);
        setA(downTri, 'fill', s.color);
      };
    },

    speedometer(root, ctx) {
      const cx = 60, cy = 58, r = 36;
      h('circle', { cx, cy, r, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      // Arco de escala de -120° a +120° (de cima).
      const startA = (-120 - 90) * Math.PI / 180;
      const endA = (120 - 90) * Math.PI / 180;
      const rArc = 29;
      const x1 = cx + rArc * Math.cos(startA), y1 = cy + rArc * Math.sin(startA);
      const x2 = cx + rArc * Math.cos(endA), y2 = cy + rArc * Math.sin(endA);
      const arc = h('path', {
        d: `M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${rArc} ${rArc} 0 1 1 ${x2.toFixed(2)} ${y2.toFixed(2)}`,
        fill: 'none', stroke: ctx.color, 'stroke-width': 2.5, opacity: 0.45,
      }, root);
      for (let i = 0; i <= 8; i++) {
        const a = ((-120 + i * 30 - 90) * Math.PI) / 180;
        ln(root, cx + 25 * Math.cos(a), cy + 25 * Math.sin(a), cx + 31 * Math.cos(a), cy + 31 * Math.sin(a), { 'stroke-width': 1.4 });
      }
      txt(root, 60, 40, 'SI', 10, { 'font-weight': '700' });
      const needle = ln(root, 60, 62, 60, 31, { 'stroke-width': 2.5, stroke: ctx.color, 'stroke-linecap': 'round' });
      h('circle', { cx: 60, cy: 62, r: 3.4, fill: 'currentColor', stroke: 'none' }, root);
      const val = txt(root, 60, 77, '', 9.5, { 'font-weight': '700' });
      const unitTxt = txt(root, 60, 103, 'rpm', 9, { opacity: 0.85 });
      const loop = txt(root, 98, 16, '', 8);

      return function update(s) {
        const deg = -120 + s.pos01 * 240;
        const u = unitOf(s);
        setA(arc, 'stroke', s.color);
        setA(needle, 'transform', `rotate(${deg.toFixed(1)} 60 62)`);
        setA(needle, 'stroke', s.color);
        setT(val, Number.isFinite(s.num) ? String(Math.round(s.num)) : '—');
        setA(val, 'fill', s.color);
        setT(unitTxt, u);
        setA(unitTxt, 'font-size', u.length > 8 ? 7.5 : 9);
        setT(loop, s.loop || '');
      };
    },

    tank(root, ctx) {
      const uid = `tank-clip-${uidSeq++}`;
      const defs = h('defs', {}, root);
      const cp = h('clipPath', { id: uid }, defs);
      h('path', {
        d: 'M 22 24 Q 48 10 74 24 L 74 104 Q 48 118 22 104 Z',
        // Corpo cilíndrico vertical com fundo/topo elípticos suaves.
      }, cp);
      // Redefine path do clip com geometria simples e precisa.
      cp.firstChild.setAttribute('d', 'M 24 22 H 74 V 106 H 24 Z');

      h('path', {
        d: 'M 24 22 H 74 V 100 A 25 11 0 0 1 24 100 Z',
        fill: 'var(--sym-bg)', stroke: 'none',
      }, root);
      const fillGroup = h('g', { 'clip-path': `url(#${uid})` }, root);
      const liquid = h('rect', { x: 24, y: 100, width: 50, height: 20, fill: ctx.color, opacity: 0.42 }, fillGroup);
      const surface = ln(root, 24, 100, 74, 100, { 'stroke-width': 2, stroke: ctx.color });

      // Contorno do reservatório por cima do líquido.
      h('path', {
        d: 'M 24 22 H 74 V 100 A 25 11 0 0 1 24 100 Z',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      h('ellipse', {
        cx: 49, cy: 22, rx: 25, ry: 6,
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);

      // Escala lateral de nível.
      for (let i = 0; i <= 4; i++) {
        const ty = 96 - i * 16;
        ln(root, 75, ty, 80, ty, { 'stroke-width': 1.2 });
      }

      const bubble = isaBalloon(root, 106, 34, 19, 'field');
      ln(root, 74, 32, 88, 32, { 'stroke-width': 1.2 });
      const val = txt(root, 49, 122, '', 10, { 'font-weight': '700' });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        const topY = 98 - s.pos01 * 72; // entre y=26 (100%) e y=98 (0%)
        setA(liquid, 'y', topY.toFixed(1));
        setA(liquid, 'height', Math.max(0, 112 - topY).toFixed(1));
        setA(liquid, 'fill', s.color);
        setA(surface, 'y1', topY.toFixed(1));
        setA(surface, 'y2', topY.toFixed(1));
        setA(surface, 'stroke', s.color);
        bubble.update(s.letters || 'TK', s.loop || '101', lm);
        const u = unitOf(s);
        const numStr = Number.isFinite(s.num) ? s.num.toFixed(1) : '—';
        const valStr = u ? `${numStr} ${u}` : numStr;
        setT(val, valStr);
        setA(val, 'fill', s.color);
        setA(val, 'font-size', valStr.length > 9 ? 8.5 : 10);
      };
    },

    thermometer(root, ctx) {
      // Bulbo + coluna + balão TI.
      ln(root, 30, 94, 44, 94, { 'stroke-width': 1.4 });
      ln(root, 30, 68, 42, 68, { 'stroke-width': 1.2 });
      ln(root, 30, 42, 42, 42, { 'stroke-width': 1.2 });
      txt(root, 22, 42, '', 7);

      h('rect', {
        x: 50, y: 18, width: 14, height: 72, rx: 7,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      const column = h('rect', {
        x: 54, y: 86, width: 6, height: 4, fill: ctx.color, rx: 2,
      }, root);
      const bulb = h('circle', { cx: 57, cy: 94, r: 12, fill: ctx.color, stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const bulbInner = h('circle', { cx: 57, cy: 94, r: 9, fill: ctx.color, stroke: 'none' }, root);
      ln(root, 57, 86, 57, 90, { 'stroke-width': 1.2, stroke: '#ffffff', opacity: 0.6 });

      const bubble = isaBalloon(root, 100, 34, 19, 'field');
      ln(root, 64, 32, 82, 32, { 'stroke-width': 1.2, 'stroke-dasharray': '3 2' });
      const val = txt(root, 100, 76, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 100, 91, '°C', 9, { opacity: 0.85 });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        const topY = 84 - s.pos01 * 62;
        setA(column, 'y', topY.toFixed(1));
        setA(column, 'height', Math.max(3, 92 - topY).toFixed(1));
        setA(column, 'fill', s.color);
        setA(bulb, 'fill', s.color);
        setA(bulbInner, 'fill', s.color);
        bubble.update(s.letters || 'TI', s.loop || '101', lm);
        setT(val, Number.isFinite(s.num) ? Number(s.num.toFixed(1)).toString() : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 6 ? 7.5 : 9);
      };
    },

    pump(root, ctx) {
      // Bomba centrífuga ISO 14617-6: círculo com voluta/aresta de descarga e seta de rotação.
      ln(root, 10, 62, 30, 62, { 'stroke-width': 2.4 });
      ln(root, 58, 12, 58, 32, { 'stroke-width': 2.4 });
      h('path', {
        d: 'M 48 12 H 68',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 2.2,
      }, root);
      const glow = h('circle', { cx: 58, cy: 62, r: 33, fill: 'var(--obj-color)', opacity: 0, stroke: 'none' }, root);
      const body = h('circle', {
        cx: 58, cy: 62, r: 29, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      // Triângulo cheio de sentido (impulsor) no lado de descarga.
      const impeller = h('path', {
        d: 'M 42 44 L 78 52 L 54 78 Z',
        fill: 'currentColor', stroke: 'none',
      }, root);
      const desig = txt(root, 102, 34, 'P-101', 9.5, { 'font-weight': '700' });
      const st = txt(root, 100, 62, '', 8.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 18, y: 24, width: 88, height: 76,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(impeller, 'fill', s.on ? s.color : 'currentColor');
        setA(impeller, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.18 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'P-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    control_valve(root, ctx) {
      // Válvula globo P&ID + atuador de membrana com mola + barra de posição 0–100%.
      ln(root, 20, 80, 38, 80);
      ln(root, 82, 80, 100, 80);
      h('path', { d: 'M 38 66 L 60 80 L 38 94 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      h('path', { d: 'M 82 66 L 60 80 L 82 94 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      // Atuador de membrana (cúpula) + mola.
      h('path', {
        d: 'M 38 42 A 22 15 0 0 1 82 42 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      ln(root, 42, 48, 78, 48, { 'stroke-width': 1.5 });
      ln(root, 60, 48, 60, 30, { 'stroke-width': 1.4, 'stroke-dasharray': '2 2' });

      const stem = ln(root, 60, 36, 60, 74, { 'stroke-width': 2.2 });
      const plug = ln(root, 52, 74, 68, 74, { 'stroke-width': 3.4, stroke: ctx.color });
      const flow = ln(root, 22, 80, 98, 80, { 'stroke-width': 2.4, stroke: ctx.color, opacity: 0 });

      // Barra lateral de posição 0–100%.
      h('rect', {
        x: 104, y: 36, width: 10, height: 56, rx: 2,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.4,
      }, root);
      const barFill = h('rect', { x: 105.5, y: 90, width: 7, height: 0, fill: ctx.color }, root);
      const pctTxt = txt(root, 112, 103, '', 8, { 'font-weight': '700' });

      const bubble = isaBalloon(root, 20, 22, 15, 'field');
      const desigLoop = loopNumber(ctx.obj ? ctx.obj.designation : '', '101');
      void desigLoop;

      return function update(s) {
        const p = s.pos01;
        const openY = 86 - p * 26; // sobe (abre) com percentual
        setA(stem, 'y1', openY);
        setA(plug, 'y1', openY);
        setA(plug, 'y2', openY);
        setA(plug, 'stroke', s.color);
        setA(flow, 'stroke', s.color);
        setA(flow, 'opacity', (p * 0.75).toFixed(2));
        setA(barFill, 'y', (90 - p * 52).toFixed(1));
        setA(barFill, 'height', (p * 52).toFixed(1));
        setA(barFill, 'fill', s.color);
        bubble.update((s.letters || 'FV').slice(0, 3), s.loop || '101', s.obj.params ? s.obj.params.line_mode : 'field');
        setT(pctTxt, `${Math.round(p * 100)}%`);
      };
    },

    silo(root, ctx) {
      // Silo / funil (hopper) ISO 14617-6: corpo cilíndrico, cone de descarga e comporta.
      const uid = `silo-clip-${uidSeq++}`;
      const defs = h('defs', {}, root);
      const cp = h('clipPath', { id: uid }, defs);
      const silhouette = 'M 26 24 H 88 V 82 L 66 122 H 48 L 26 82 Z';
      h('path', { d: silhouette }, cp);

      h('path', { d: silhouette, fill: 'var(--sym-bg)' }, root);
      const fillGroup = h('g', { 'clip-path': `url(#${uid})` }, root);
      const material = h('rect', { x: 24, y: 118, width: 66, height: 10, fill: ctx.color, opacity: 0.38 }, fillGroup);
      const surface = ln(root, 24, 118, 90, 118, { 'stroke-width': 2, stroke: ctx.color });

      // Contorno externo do silo e abertura do topo.
      h('path', {
        d: silhouette, fill: 'none', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linejoin': 'round',
      }, root);
      h('ellipse', {
        cx: 57, cy: 24, rx: 31, ry: 7,
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6,
      }, root);
      h('ellipse', {
        cx: 57, cy: 24, rx: 21, ry: 4.2,
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1, opacity: 0.65,
      }, root);
      // Pernas de apoio e sapatas.
      ln(root, 28, 82, 28, 140, { 'stroke-width': 1.8 });
      ln(root, 86, 82, 86, 140, { 'stroke-width': 1.8 });
      ln(root, 20, 140, 36, 140, { 'stroke-width': 1.8 });
      ln(root, 78, 140, 94, 140, { 'stroke-width': 1.8 });
      // Comporta de descarga no bico do funil.
      h('rect', {
        x: 48, y: 122, width: 18, height: 10,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.4,
      }, root);
      ln(root, 43, 127, 71, 127, { 'stroke-width': 1.6 });
      // Escala de nível lateral.
      for (let i = 0; i < 4; i++) {
        const ty = 76 - i * 15;
        ln(root, 21, ty, 26, ty, { 'stroke-width': 1.2 });
      }

      // Balão ISA 5.1 à direita, valor e unidade.
      ln(root, 88, 36, 94, 36, { 'stroke-width': 1.2 });
      const bubble = isaBalloon(root, 112, 36, 18, 'field');
      const val = txt(root, 112, 63, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 112, 77, '', 8.5, { opacity: 0.85 });

      return function update(s) {
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        const topY = 118 - s.pos01 * 90;
        setA(material, 'y', topY.toFixed(1));
        setA(material, 'height', Math.max(0, 124 - topY).toFixed(1));
        setA(material, 'fill', s.color);
        setA(surface, 'y1', topY.toFixed(1));
        setA(surface, 'y2', topY.toFixed(1));
        setA(surface, 'stroke', s.color);
        bubble.update(s.letters || 'SL', s.loop || '101', lm);
        setT(val, Number.isFinite(s.num) ? Number(s.num.toFixed(1)).toString() : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 8 ? 7.5 : 8.5);
      };
    },

    pump_suction(root, ctx) {
      // Bomba de sucção / captação ISO 14617-6: poço de captação, válvula de pé e voluta.
      h('path', {
        d: 'M 8 62 V 104 H 42 V 62',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.8, 'stroke-linejoin': 'round',
      }, root);
      ln(root, 10, 80, 40, 80, { 'stroke-width': 1.1, 'stroke-dasharray': '4 3', opacity: 0.8 });
      // Tubo de sucção + válvula de pé/crivo no fundo do poço.
      ln(root, 25, 54, 25, 86, { 'stroke-width': 2.2 });
      ln(root, 25, 54, 62, 54, { 'stroke-width': 2.2 });
      h('path', {
        d: 'M 18 86 H 32 L 29 95 H 21 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.4, 'stroke-linejoin': 'round',
      }, root);
      ln(root, 21, 90, 29, 90, { 'stroke-width': 1 });
      ln(root, 23, 93, 27, 93, { 'stroke-width': 1 });
      // Bomba centrífuga (voluta + impulsor).
      const glow = h('circle', { cx: 84, cy: 54, r: 27, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('circle', { cx: 84, cy: 54, r: 22, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const impeller = h('path', { d: 'M 70 38 L 100 47 L 80 70 Z', fill: 'currentColor', stroke: 'none' }, root);
      // Descarga vertical com seta de fluxo.
      ln(root, 84, 32, 84, 12, { 'stroke-width': 2.2 });
      arrowHead(root, 84, 7, -90, 6);
      const desig = txt(root, 116, 18, 'BS-101', 9, { 'font-weight': '700' });
      const st = txt(root, 84, 94, '', 8.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 28, y: 30, width: 98, height: 76,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(impeller, 'fill', s.on ? s.color : 'currentColor');
        setA(impeller, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.18 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'BS-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    pump_discharge(root, ctx) {
      // Bomba de recalque ISO 14617-6: sucção axial, recalque com válvula de retenção e seta.
      ln(root, 6, 72, 20, 72, { 'stroke-width': 2.4 });
      const glow = h('circle', { cx: 44, cy: 72, r: 28, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('circle', { cx: 44, cy: 72, r: 24, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const impeller = h('path', { d: 'M 30 56 L 62 66 L 42 88 Z', fill: 'currentColor', stroke: 'none' }, root);
      // Linha de recalque (sobe e segue horizontal) + seta de fluxo.
      h('path', {
        d: 'M 44 48 V 28 H 140',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 2.4, 'stroke-linejoin': 'round',
      }, root);
      // Válvula de retenção (triângulo + batente).
      h('path', {
        d: 'M 80 21 V 35 L 92 28 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5, 'stroke-linejoin': 'round',
      }, root);
      ln(root, 93, 21, 93, 35, { 'stroke-width': 1.8 });
      arrowHead(root, 142, 28, 0, 6.5);
      const desig = txt(root, 118, 12, 'BR-101', 9, { 'font-weight': '700' });
      const st = txt(root, 44, 112, '', 8.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 4, y: 16, width: 136, height: 96,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(impeller, 'fill', s.on ? s.color : 'currentColor');
        setA(impeller, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.18 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'BR-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    well_pump(root, ctx) {
      // Bomba de poço (submersível) ISO 14617-6: poço tubular com filtro, coluna e cabeça.
      // Linha do terreno e hachuras.
      ln(root, 6, 30, 134, 30, { 'stroke-width': 1.6 });
      ln(root, 12, 30, 6, 38, { 'stroke-width': 1.1 });
      ln(root, 24, 30, 18, 38, { 'stroke-width': 1.1 });
      ln(root, 116, 30, 110, 38, { 'stroke-width': 1.1 });
      ln(root, 128, 30, 122, 38, { 'stroke-width': 1.1 });
      // Revestimento do poço (paredes sólidas + trecho filtrante tracejado).
      ln(root, 48, 32, 48, 104, { 'stroke-width': 1.8 });
      ln(root, 92, 32, 92, 104, { 'stroke-width': 1.8 });
      ln(root, 48, 104, 48, 121, { 'stroke-width': 1.8, 'stroke-dasharray': '3 3' });
      ln(root, 92, 104, 92, 121, { 'stroke-width': 1.8, 'stroke-dasharray': '3 3' });
      h('path', {
        d: 'M 48 122 Q 48 126 54 126 H 86 Q 92 126 92 122',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      // Cabeça do poço (tampa no nível do terreno).
      h('rect', {
        x: 40, y: 26, width: 60, height: 6, rx: 1.5,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5,
      }, root);
      // Coluna de recalque saindo da bomba e acima da cabeça com seta.
      h('rect', {
        x: 64, y: 8, width: 12, height: 78,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6,
      }, root);
      arrowHead(root, 70, 5, -90, 5.5);
      // Bomba submersível (corpo + estágios + tomada).
      const glow = h('rect', { x: 54, y: 78, width: 32, height: 44, rx: 6, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const pumpBody = h('rect', {
        x: 58, y: 82, width: 24, height: 36, rx: 3,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      const stage1 = ln(root, 61, 92, 79, 92, { 'stroke-width': 1.2 });
      const stage2 = ln(root, 61, 99, 79, 99, { 'stroke-width': 1.2 });
      const stage3 = ln(root, 61, 106, 79, 106, { 'stroke-width': 1.2 });
      const intake = h('path', {
        d: 'M 64 111 V 116 M 70 111 V 116 M 76 111 V 116',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.3,
      }, root);
      const desig = txt(root, 116, 54, 'BP-101', 9, { 'font-weight': '700' });
      const st = txt(root, 116, 70, '', 8.5, { 'font-weight': '700' });
      h('rect', {
        'data-act': 'toggle', x: 44, y: 24, width: 52, height: 104,
        fill: 'transparent', stroke: 'none', style: 'cursor:pointer',
      }, root);

      return function update(s) {
        const col = s.on ? s.color : 'currentColor';
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.18 : 0);
        setA(pumpBody, 'stroke', col);
        setA(stage1, 'stroke', col);
        setA(stage2, 'stroke', col);
        setA(stage3, 'stroke', col);
        setA(intake, 'stroke', col);
        setT(desig, shortTagDesignation(s.obj.designation) || 'BP-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    coil(root, ctx) {
      // Bobina de contator/relé IEC 60617 (-K): retângulo com terminais.
      ln(root, 10, 46, 36, 46, { 'stroke-width': 2 });
      ln(root, 94, 46, 120, 46, { 'stroke-width': 2 });
      const glow = h('rect', { x: 34, y: 30, width: 62, height: 32, rx: 3, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('rect', {
        x: 34, y: 30, width: 62, height: 32, rx: 3,
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8,
      }, root);
      const desig = txt(root, 65, 46, 'K1', 10, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 20, y: 22, width: 90, height: 48, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.2 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-K1');
        setA(desig, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    motor_dc(root, ctx) {
      // Motor de corrente contínua IEC 60617 (M + CC).
      ln(root, 8, 58, 28, 58, { 'stroke-width': 2.2 });
      ln(root, 88, 58, 112, 58, { 'stroke-width': 2.2 });
      const glow = h('circle', { cx: 58, cy: 58, r: 34, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const ring = h('circle', { cx: 58, cy: 58, r: 34, fill: 'none', stroke: ctx.color, 'stroke-width': 1.6, 'stroke-dasharray': '6 8', opacity: 0.55 }, root);
      const body = h('circle', { cx: 58, cy: 58, r: 29, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      txt(root, 50, 57, 'M', 15, { 'font-weight': '700' });
      txt(root, 70, 57, '=', 13, { 'font-weight': '700' });
      const desig = txt(root, 104, 20, '-M2', 9, { 'font-weight': '700' });
      const st = txt(root, 58, 100, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 18, y: 22, width: 96, height: 74, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(ring, 'stroke', s.color);
        setA(ring, 'class', s.on ? 'sym-spin-ring' : '');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-M2');
        setT(st, s.on ? 'GIRANDO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    servo_motor(root, ctx) {
      // Servo motor IEC 60617 (M + acionador SV).
      ln(root, 8, 58, 24, 58, { 'stroke-width': 2.2 });
      ln(root, 76, 58, 94, 58, { 'stroke-width': 2.2 });
      const glow = h('circle', { cx: 50, cy: 58, r: 32, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const ring = h('circle', { cx: 50, cy: 58, r: 32, fill: 'none', stroke: ctx.color, 'stroke-width': 1.5, 'stroke-dasharray': '5 7', opacity: 0.55 }, root);
      const body = h('circle', { cx: 50, cy: 58, r: 27, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      txt(root, 50, 58, 'M', 15, { 'font-weight': '700' });
      const drive = h('rect', { x: 94, y: 44, width: 26, height: 28, rx: 2, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      const sv = txt(root, 107, 58, 'SV', 9, { 'font-weight': '700' });
      const desig = txt(root, 104, 18, '-M3', 9, { 'font-weight': '700' });
      const st = txt(root, 50, 100, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 14, y: 22, width: 110, height: 74, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(drive, 'stroke', s.on ? s.color : 'currentColor');
        setA(ring, 'stroke', s.color);
        setA(ring, 'class', s.on ? 'sym-spin-ring' : '');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-M3');
        setT(st, s.on ? 'GIRANDO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
        void sv;
      };
    },

    fan(root, ctx) {
      // Ventilador/exaustor IEC: carcaça circular com pás giratórias.
      const glow = h('circle', { cx: 60, cy: 54, r: 35, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const housing = h('circle', { cx: 60, cy: 54, r: 32, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const blades = h('g', {}, root);
      const bladePath = 'M 60 54 C 68 42 78 32 86 38 C 82 46 74 52 60 54 Z';
      const bladesEl = [];
      for (let i = 0; i < 4; i++) {
        bladesEl.push(h('path', {
          d: bladePath, fill: ctx.color, stroke: 'currentColor', 'stroke-width': 1,
          transform: `rotate(${i * 90} 60 54)`,
        }, blades));
      }
      h('circle', { cx: 60, cy: 54, r: 5, fill: 'currentColor', stroke: 'none' }, root);
      const desig = txt(root, 110, 18, '-M4', 9, { 'font-weight': '700' });
      const st = txt(root, 60, 100, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 24, y: 18, width: 76, height: 74, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(housing, 'stroke', s.on ? s.color : 'currentColor');
        for (const el of bladesEl) setA(el, 'fill', s.on ? s.color : 'currentColor');
        setA(blades, 'opacity', s.on ? 1 : 0.45);
        setA(blades, 'class', s.on ? 'sym-spin-ring' : '');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-M4');
        setT(st, s.on ? 'GIRANDO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    limit_switch(root, ctx) {
      // Chave fim de curso com rolete (contato NA em repouso).
      ln(root, 12, 62, 34, 62, { 'stroke-width': 2 });
      ln(root, 70, 62, 118, 62, { 'stroke-width': 2 });
      h('circle', { cx: 38, cy: 62, r: 2.2, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 66, cy: 62, r: 2.2, fill: 'currentColor', stroke: 'none' }, root);
      const blade = ln(root, 38, 62, 74, 42, { 'stroke-width': 2, stroke: ctx.color });
      h('circle', { cx: 82, cy: 38, r: 7, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      ln(root, 76, 43, 78, 45, { 'stroke-width': 1.4 });
      const desig = txt(root, 65, 16, '-S4', 9, { 'font-weight': '700' });
      const st = txt(root, 65, 88, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 10, y: 18, width: 110, height: 66, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        if (s.on) {
          setA(blade, 'x2', '66'); setA(blade, 'y2', '62');
        } else {
          setA(blade, 'x2', '74'); setA(blade, 'y2', '42');
        }
        setA(blade, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S4');
        setT(st, s.on ? 'ATUADA' : 'REPOUSO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    pressure_switch(root, ctx) {
      // Pressostato: câmara de pressão (PS) + contato elétrico.
      ln(root, 12, 84, 36, 84, { 'stroke-width': 2 });
      ln(root, 96, 84, 120, 84, { 'stroke-width': 2 });
      h('circle', { cx: 66, cy: 28, r: 14, fill: 'var(--sym-bg)', stroke: ctx.color, 'stroke-width': 1.8 }, root);
      txt(root, 66, 28, 'PS', 10, { 'font-weight': '700' });
      ln(root, 66, 42, 66, 62, { 'stroke-width': 1.8 });
      ln(root, 46, 62, 86, 62, { 'stroke-width': 1.4, stroke: 'currentColor', opacity: 0.7 });
      h('circle', { cx: 38, cy: 84, r: 2.2, fill: 'currentColor', stroke: 'none' }, root);
      h('circle', { cx: 64, cy: 84, r: 2.2, fill: 'currentColor', stroke: 'none' }, root);
      const blade = ln(root, 38, 84, 74, 64, { 'stroke-width': 2, stroke: ctx.color });
      const desig = txt(root, 112, 16, '-S5', 9, { 'font-weight': '700' });
      const st = txt(root, 66, 100, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 10, y: 14, width: 112, height: 78, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        if (s.on) {
          setA(blade, 'x2', '64'); setA(blade, 'y2', '84');
        } else {
          setA(blade, 'x2', '74'); setA(blade, 'y2', '64');
        }
        setA(blade, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '-S5');
        setT(st, s.on ? 'ATUADO' : 'REPOUSO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    sinaleira_3(root, ctx) {
      // Torre luminosa de 3 módulos (vermelho/âmbar/verde).
      h('rect', { x: 46, y: 18, width: 34, height: 78, rx: 7, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const red = h('circle', { cx: 63, cy: 34, r: 9, fill: '#ef4444', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      const amber = h('circle', { cx: 63, cy: 57, r: 9, fill: '#f59e0b', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      const green = h('circle', { cx: 63, cy: 80, r: 9, fill: '#22c55e', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      ln(root, 63, 96, 63, 114, { 'stroke-width': 2 });
      ln(root, 48, 114, 78, 114, { 'stroke-width': 2 });
      const desig = txt(root, 63, 9, '-HL2', 8.5, { 'font-weight': '700' });
      const st = txt(root, 63, 122, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 38, y: 12, width: 50, height: 92, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(red, 'opacity', s.on ? 0.22 : 1);
        setA(amber, 'opacity', 0.25);
        setA(green, 'opacity', s.on ? 1 : 0.22);
        setT(desig, shortTagDesignation(s.obj.designation) || '-HL2');
        setT(st, s.on ? 'VERDE' : 'VERMELHO');
        setA(st, 'fill', s.on ? '#22c55e' : '#ef4444');
      };
    },

    buzzer(root, ctx) {
      // Sinaleiro sonoro/buzina com ondas sonoras.
      const glow = h('circle', { cx: 58, cy: 66, r: 30, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const dome = h('path', {
        d: 'M 34 76 A 24 24 0 0 1 82 76 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linejoin': 'round',
      }, root);
      ln(root, 34, 76, 82, 76, { 'stroke-width': 2 });
      ln(root, 58, 76, 58, 88, { 'stroke-width': 2 });
      const wave1 = h('path', { d: 'M 90 54 Q 100 66 90 78', fill: 'none', stroke: ctx.color, 'stroke-width': 1.8, opacity: 0.25 }, root);
      const wave2 = h('path', { d: 'M 98 46 Q 114 66 98 86', fill: 'none', stroke: ctx.color, 'stroke-width': 1.8, opacity: 0.25 }, root);
      const desig = txt(root, 58, 18, '-H2', 9, { 'font-weight': '700' });
      const st = txt(root, 58, 100, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 26, y: 36, width: 80, height: 56, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(dome, 'stroke', s.on ? s.color : 'currentColor');
        setA(wave1, 'opacity', s.on ? 1 : 0.25);
        setA(wave2, 'opacity', s.on ? 1 : 0.25);
        setA(wave1, 'stroke', s.color);
        setA(wave2, 'stroke', s.color);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.14 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '-H2');
        setT(st, s.on ? 'SONANDO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    compressor(root, ctx) {
      // Compressor de ar ISO 1219-1: voluta com descarga.
      ln(root, 10, 62, 32, 62, { 'stroke-width': 2.2 });
      ln(root, 78, 62, 126, 62, { 'stroke-width': 2.2 });
      arrowHead(root, 132, 62, 0, 6);
      const glow = h('circle', { cx: 56, cy: 62, r: 28, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('circle', { cx: 56, cy: 62, r: 24, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const tri = h('path', { d: 'M 44 74 L 68 62 L 44 50 Z', fill: ctx.color, stroke: 'none' }, root);
      const desig = txt(root, 108, 18, '1C1', 9, { 'font-weight': '700' });
      const st = txt(root, 108, 38, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 20, y: 34, width: 112, height: 56, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(tri, 'fill', s.on ? s.color : 'currentColor');
        setA(tri, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || '1C1');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    air_receiver(root, ctx) {
      // Reservatório de ar (pulmão) ISO 1219-1 com pressão analógica.
      const uid = `arrec-clip-${uidSeq++}`;
      const defs = h('defs', {}, root);
      const cp = h('clipPath', { id: uid }, defs);
      h('rect', { x: 32, y: 26, width: 48, height: 76, rx: 12 }, cp);
      ln(root, 56, 8, 56, 24, { 'stroke-width': 2 });
      ln(root, 56, 102, 56, 118, { 'stroke-width': 1.8 });
      ln(root, 38, 102, 34, 116, { 'stroke-width': 1.5 });
      ln(root, 74, 102, 78, 116, { 'stroke-width': 1.5 });
      h('rect', { x: 30, y: 24, width: 52, height: 78, rx: 12, fill: 'var(--sym-bg)' }, root);
      const fillGroup = h('g', { 'clip-path': `url(#${uid})` }, root);
      const fill = h('rect', { x: 30, y: 90, width: 52, height: 12, fill: ctx.color, opacity: 0.4 }, fillGroup);
      const surface = ln(root, 30, 90, 82, 90, { 'stroke-width': 2, stroke: ctx.color });
      h('rect', { x: 30, y: 24, width: 52, height: 78, rx: 12, fill: 'none', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const desig = txt(root, 112, 24, '1T1', 9, { 'font-weight': '700' });
      const val = txt(root, 112, 54, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 112, 70, '', 8.5, { opacity: 0.85 });
      return function update(s) {
        const topY = 96 - s.pos01 * 66;
        setA(fill, 'y', topY.toFixed(1));
        setA(fill, 'height', Math.max(0, 100 - topY).toFixed(1));
        setA(fill, 'fill', s.color);
        setA(surface, 'y1', topY.toFixed(1));
        setA(surface, 'y2', topY.toFixed(1));
        setA(surface, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || '1T1');
        setT(val, Number.isFinite(s.num) ? s.num.toFixed(1) : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 7 ? 7.5 : 8.5);
      };
    },

    flow_control_valve(root, ctx) {
      // Válvula reguladora de fluxo unidirecional ISO 1219-1.
      ln(root, 8, 50, 42, 50, { 'stroke-width': 2.2 });
      ln(root, 98, 50, 132, 50, { 'stroke-width': 2.2 });
      const body = h('rect', { x: 42, y: 26, width: 56, height: 48, rx: 2, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const arc1 = h('path', { d: 'M 62 30 Q 76 50 62 70', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const arc2 = h('path', { d: 'M 78 30 Q 64 50 78 70', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      ln(root, 54, 68, 86, 32, { 'stroke-width': 1.6 });
      arrowHead(root, 88, 30, -45, 5);
      // Bypass de retenção (bola + sede) abaixo do corpo.
      ln(root, 42, 84, 98, 84, { 'stroke-width': 1.8 });
      ln(root, 46, 74, 46, 84, { 'stroke-width': 1.8 });
      ln(root, 94, 74, 94, 84, { 'stroke-width': 1.8 });
      const ball = h('circle', { cx: 64, cy: 84, r: 4.2, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5 }, root);
      h('path', { d: 'M 71 78 L 78 84 L 71 90', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.5 }, root);
      const desig = txt(root, 70, 14, '1V2', 9, { 'font-weight': '700' });
      const st = txt(root, 70, 106, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 32, y: 22, width: 76, height: 72, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        const c = s.on ? s.color : 'currentColor';
        setA(body, 'stroke', c);
        setA(arc1, 'stroke', c);
        setA(arc2, 'stroke', c);
        setA(ball, 'stroke', c);
        setT(desig, shortTagDesignation(s.obj.designation) || '1V2');
        setT(st, s.on ? 'LIVRE' : 'BLOQUEADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    vacuum_generator(root, ctx) {
      // Gerador de vácuo venturi/ejetor ISO 1219-1.
      ln(root, 8, 52, 36, 52, { 'stroke-width': 2.2 });
      ln(root, 106, 52, 132, 52, { 'stroke-width': 2.2 });
      const nozzle = h('path', { d: 'M 36 38 L 64 48 L 64 56 L 36 66 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8, 'stroke-linejoin': 'round' }, root);
      const diffuser = h('path', { d: 'M 76 42 L 106 52 L 76 62 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8, 'stroke-linejoin': 'round' }, root);
      ln(root, 70, 52, 70, 86, { 'stroke-width': 1.8 });
      arrowHead(root, 70, 88, 90, 5);
      const desig = txt(root, 70, 14, '1G1', 9, { 'font-weight': '700' });
      const st = txt(root, 70, 98, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 26, y: 28, width: 88, height: 46, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        const c = s.on ? s.color : 'currentColor';
        setA(nozzle, 'stroke', c);
        setA(diffuser, 'stroke', c);
        setT(desig, shortTagDesignation(s.obj.designation) || '1G1');
        setT(st, s.on ? 'VÁCUO' : 'PARADO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    hyd_pump(root, ctx) {
      // Bomba hidráulica ISO 1219-1: círculo com triângulo cheio para fora.
      ln(root, 8, 58, 28, 58, { 'stroke-width': 2.2 });
      ln(root, 52, 34, 52, 12, { 'stroke-width': 2.2 });
      arrowHead(root, 52, 6, -90, 6);
      const glow = h('circle', { cx: 52, cy: 58, r: 28, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('circle', { cx: 52, cy: 58, r: 24, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const tri = h('path', { d: 'M 42 68 L 62 68 L 52 40 Z', fill: ctx.color, stroke: 'none' }, root);
      const desig = txt(root, 104, 24, 'HP-101', 9, { 'font-weight': '700' });
      const st = txt(root, 104, 44, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 12, y: 10, width: 112, height: 82, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(tri, 'fill', s.on ? s.color : 'currentColor');
        setA(tri, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'HP-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    hyd_motor(root, ctx) {
      // Motor hidráulico ISO 1219-1: círculo com triângulo cheio para dentro.
      ln(root, 8, 58, 28, 58, { 'stroke-width': 2.2 });
      ln(root, 76, 58, 100, 58, { 'stroke-width': 2.2 });
      const glow = h('circle', { cx: 52, cy: 58, r: 28, fill: ctx.color, opacity: 0, stroke: 'none' }, root);
      const body = h('circle', { cx: 52, cy: 58, r: 24, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const tri = h('path', { d: 'M 62 44 L 38 58 L 62 72 Z', fill: ctx.color, stroke: 'none' }, root);
      const desig = txt(root, 104, 24, 'HM-101', 9, { 'font-weight': '700' });
      const st = txt(root, 104, 44, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 12, y: 16, width: 112, height: 78, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(tri, 'fill', s.on ? s.color : 'currentColor');
        setA(tri, 'opacity', s.on ? 1 : 0.45);
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', s.on ? 0.16 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'HM-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    hyd_cylinder(root, ctx) {
      return BUILDERS.cylinder_da(root, ctx);
    },

    hyd_valve_4_3(root, ctx) {
      // Válvula direcional 4/3 vias ISO 1219-1 (P, T, A, B).
      const boxL = h('rect', { x: 34, y: 34, width: 44, height: 44, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const boxC = h('rect', { x: 78, y: 34, width: 44, height: 44, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const boxR = h('rect', { x: 122, y: 34, width: 44, height: 44, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      // Portas A/B (topo) e P/T (base).
      ln(root, 56, 16, 56, 34, { 'stroke-width': 2 });
      ln(root, 144, 16, 144, 34, { 'stroke-width': 2 });
      ln(root, 56, 78, 56, 96, { 'stroke-width': 2 });
      ln(root, 144, 78, 144, 96, { 'stroke-width': 2 });
      txt(root, 56, 8, 'A', 8.5, { 'font-weight': '700' });
      txt(root, 144, 8, 'B', 8.5, { 'font-weight': '700' });
      txt(root, 56, 106, 'P', 8.5, { 'font-weight': '700' });
      txt(root, 144, 106, 'T', 8.5, { 'font-weight': '700' });
      // Posição esquerda: fluxo; centro: bloqueado; direita: fluxo invertido.
      ln(root, 46, 70, 64, 42, { 'stroke-width': 1.6 });
      arrowHead(root, 66, 39, -58, 5);
      ln(root, 98, 42, 116, 70, { 'stroke-width': 1.6 });
      ln(root, 90, 56, 110, 56, { 'stroke-width': 1.6 });
      ln(root, 100, 45, 100, 67, { 'stroke-width': 1.6 });
      arrowHead(root, 134, 42, 58, 5);
      ln(root, 150, 70, 134, 42, { 'stroke-width': 1.6 });
      const desig = txt(root, 100, 8, 'HV-101', 9, { 'font-weight': '700' });
      const st = txt(root, 100, 92, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 30, y: 28, width: 140, height: 56, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(boxC, 'stroke', s.on ? 'currentColor' : s.color);
        setA(boxR, 'stroke', s.on ? s.color : 'currentColor');
        setT(desig, shortTagDesignation(s.obj.designation) || 'HV-101');
        setT(st, s.on ? 'POS B' : 'CENTRO');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
        void boxL;
      };
    },

    hyd_relief_valve(root, ctx) {
      // Válvula de alívio ISO 1219-1: caixa com seta e mola.
      ln(root, 8, 56, 32, 56, { 'stroke-width': 2.2 });
      ln(root, 55, 78, 55, 100, { 'stroke-width': 2.2 });
      const box = h('rect', { x: 32, y: 34, width: 46, height: 44, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      const arrLine = ln(root, 44, 68, 68, 44, { 'stroke-width': 1.8 });
      arrowHead(root, 70, 42, -45, 5);
      ln(root, 78, 56, 88, 56, { 'stroke-width': 1.5 });
      h('polyline', {
        points: '88,56 94,44 94,68 102,44 102,68 96,56',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4, 'stroke-linejoin': 'round',
      }, root);
      const desig = txt(root, 108, 22, 'HV-102', 9, { 'font-weight': '700' });
      const st = txt(root, 104, 98, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 24, y: 24, width: 104, height: 66, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(box, 'stroke', s.on ? s.color : 'currentColor');
        setA(arrLine, 'stroke', s.on ? s.color : 'currentColor');
        setT(desig, shortTagDesignation(s.obj.designation) || 'HV-102');
        setT(st, s.on ? 'ALIVIANDO' : 'FECHADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    hyd_accumulator(root, ctx) {
      // Acumulador hidráulico ISO 1219-1 com pressão analógica.
      const uid = `hydacc-clip-${uidSeq++}`;
      const defs = h('defs', {}, root);
      const cp = h('clipPath', { id: uid }, defs);
      h('circle', { cx: 58, cy: 58, r: 28 }, cp);
      h('circle', { cx: 58, cy: 58, r: 28, fill: 'var(--sym-bg)' }, root);
      const fillGroup = h('g', { 'clip-path': `url(#${uid})` }, root);
      const fill = h('rect', { x: 28, y: 70, width: 60, height: 18, fill: ctx.color, opacity: 0.4 }, fillGroup);
      const surface = ln(root, 28, 70, 88, 70, { 'stroke-width': 2, stroke: ctx.color });
      h('circle', { cx: 58, cy: 58, r: 28, fill: 'none', stroke: 'currentColor', 'stroke-width': 2 }, root);
      h('path', { d: 'M 38 58 H 78', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.2, 'stroke-dasharray': '3 3', opacity: 0.8 }, root);
      txt(root, 58, 42, 'N₂', 8.5, { opacity: 0.85 });
      ln(root, 58, 86, 58, 112, { 'stroke-width': 2 });
      const desig = txt(root, 110, 24, 'HA-101', 9, { 'font-weight': '700' });
      const val = txt(root, 110, 54, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 110, 70, '', 8.5, { opacity: 0.85 });
      return function update(s) {
        const topY = 80 - s.pos01 * 44;
        setA(fill, 'y', topY.toFixed(1));
        setA(fill, 'height', Math.max(0, 86 - topY).toFixed(1));
        setA(fill, 'fill', s.color);
        setA(surface, 'y1', topY.toFixed(1));
        setA(surface, 'y2', topY.toFixed(1));
        setA(surface, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || 'HA-101');
        setT(val, Number.isFinite(s.num) ? s.num.toFixed(1) : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 7 ? 7.5 : 8.5);
      };
    },

    hyd_filter(root, ctx) {
      // Filtro hidráulico ISO 1219-1 (losango com elemento tracejado).
      ln(root, 8, 56, 26, 56, { 'stroke-width': 2.2 });
      ln(root, 82, 56, 96, 56, { 'stroke-width': 2.2 });
      const diamond = h('path', {
        d: 'M 54 28 L 82 56 L 54 84 L 26 56 Z',
        fill: 'var(--sym-bg)', stroke: ctx.color, 'stroke-width': 1.8, 'stroke-linejoin': 'round',
      }, root);
      ln(root, 38, 56, 70, 56, { 'stroke-width': 1.4, 'stroke-dasharray': '3 3' });
      ln(root, 54, 40, 54, 72, { 'stroke-width': 1.4, 'stroke-dasharray': '3 3' });
      const desig = txt(root, 112, 24, 'HF-101', 9, { 'font-weight': '700' });
      const val = txt(root, 112, 52, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 112, 68, '', 8.5, { opacity: 0.85 });
      return function update(s) {
        setA(diamond, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || 'HF-101');
        setT(val, Number.isFinite(s.num) ? s.num.toFixed(0) : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 7 ? 7.5 : 8.5);
      };
    },

    bucket_elevator(root, ctx) {
      // Elevador de caçambas ISO 14617-6.
      ln(root, 88, 40, 120, 40, { 'stroke-width': 1.6 });
      arrowHead(root, 124, 40, 0, 5);
      const casing = h('rect', { x: 44, y: 28, width: 44, height: 96, rx: 14, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      h('circle', { cx: 66, cy: 44, r: 9, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.2 }, root);
      h('circle', { cx: 66, cy: 108, r: 9, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.2 }, root);
      const belt1 = h('path', { d: 'M 57 44 V 108', fill: 'none', stroke: ctx.color, 'stroke-width': 1.4, 'stroke-dasharray': '5 5' }, root);
      const belt2 = h('path', { d: 'M 75 44 V 108', fill: 'none', stroke: ctx.color, 'stroke-width': 1.4, 'stroke-dasharray': '5 5' }, root);
      const bucket1 = h('rect', { x: 70, y: 58, width: 10, height: 8, fill: ctx.color, stroke: 'none' }, root);
      const bucket2 = h('rect', { x: 70, y: 78, width: 10, height: 8, fill: ctx.color, stroke: 'none' }, root);
      const bucket3 = h('rect', { x: 70, y: 98, width: 10, height: 8, fill: ctx.color, stroke: 'none' }, root);
      const desig = txt(root, 114, 68, 'BE-101', 9, { 'font-weight': '700' });
      const st = txt(root, 114, 86, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 36, y: 20, width: 96, height: 112, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(casing, 'stroke', s.on ? s.color : 'currentColor');
        setA(belt1, 'stroke', s.on ? s.color : 'currentColor');
        setA(belt2, 'stroke', s.on ? s.color : 'currentColor');
        setA(belt1, 'class', s.on ? 'sym-belt-run' : '');
        setA(belt2, 'class', s.on ? 'sym-belt-run' : '');
        for (const b of [bucket1, bucket2, bucket3]) {
          setA(b, 'fill', s.on ? s.color : 'currentColor');
          setA(b, 'opacity', s.on ? 1 : 0.45);
        }
        setT(desig, shortTagDesignation(s.obj.designation) || 'BE-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    screw_conveyor(root, ctx) {
      // Rosca transportadora ISO 14617-6.
      h('rect', { x: 14, y: 40, width: 128, height: 32, rx: 4, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      ln(root, 36, 16, 36, 40, { 'stroke-width': 2 });
      ln(root, 128, 72, 128, 96, { 'stroke-width': 2 });
      ln(root, 20, 56, 136, 56, { 'stroke-width': 1.2, opacity: 0.35 });
      const helix = h('path', {
        d: 'M 24 56 Q 32 42 40 56 T 56 56 T 72 56 T 88 56 T 104 56 T 120 56 T 132 56',
        fill: 'none', stroke: ctx.color, 'stroke-width': 2, 'stroke-dasharray': '6 4',
      }, root);
      const desig = txt(root, 130, 22, 'SC-101', 9, { 'font-weight': '700' });
      const st = txt(root, 52, 90, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 10, y: 32, width: 136, height: 48, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(helix, 'stroke', s.on ? s.color : 'currentColor');
        setA(helix, 'class', s.on ? 'sym-belt-run' : '');
        setT(desig, shortTagDesignation(s.obj.designation) || 'SC-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    rotary_valve(root, ctx) {
      // Válvula rotativa / eclusa ISO 14617-6.
      h('path', { d: 'M 42 8 H 70 L 66 32 H 46 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.6, 'stroke-linejoin': 'round' }, root);
      const body = h('circle', { cx: 56, cy: 56, r: 24, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      h('circle', { cx: 56, cy: 56, r: 16, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.2, opacity: 0.75 }, root);
      const rotor = h('g', {}, root);
      for (let i = 0; i < 4; i++) {
        const a = (i * 90 * Math.PI) / 180;
        ln(rotor, 56, 56, 56 + Math.cos(a) * 16, 56 + Math.sin(a) * 16, { 'stroke-width': 2, stroke: ctx.color });
      }
      h('circle', { cx: 56, cy: 56, r: 3, fill: 'currentColor', stroke: 'none' }, root);
      ln(root, 56, 80, 56, 102, { 'stroke-width': 2 });
      arrowHead(root, 56, 106, 90, 5);
      const desig = txt(root, 106, 38, 'RV-101', 9, { 'font-weight': '700' });
      const st = txt(root, 106, 58, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 28, y: 28, width: 58, height: 58, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(body, 'stroke', s.on ? s.color : 'currentColor');
        setA(rotor, 'class', s.on ? 'sym-spin-ring' : '');
        setA(rotor, 'opacity', s.on ? 1 : 0.55);
        setT(desig, shortTagDesignation(s.obj.designation) || 'RV-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    screen(root, ctx) {
      // Gradeamento / peneira em canal aberto (ISO 14617-6).
      h('path', { d: 'M 18 26 V 88 H 132 V 26', fill: 'none', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linejoin': 'round' }, root);
      const water = h('path', { d: 'M 20 48 H 130', fill: 'none', stroke: ctx.color, 'stroke-width': 1.2, 'stroke-dasharray': '5 4', opacity: 0.75 }, root);
      const bars = h('g', {}, root);
      for (let i = 0; i < 6; i++) {
        ln(bars, 50 + i * 10, 30, 54 + i * 10, 86, { 'stroke-width': 1.8 });
      }
      const debris = h('g', { opacity: 0 }, root);
      h('circle', { cx: 58, cy: 78, r: 4, fill: '#ef4444', stroke: 'none' }, debris);
      h('circle', { cx: 76, cy: 82, r: 3.4, fill: '#ef4444', stroke: 'none' }, debris);
      h('circle', { cx: 90, cy: 76, r: 4.2, fill: '#ef4444', stroke: 'none' }, debris);
      const desig = txt(root, 118, 14, 'GR-101', 9, { 'font-weight': '700' });
      const st = txt(root, 75, 102, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 16, y: 20, width: 118, height: 72, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(water, 'stroke', s.on ? s.color : '#ef4444');
        setA(bars, 'stroke', s.on ? 'currentColor' : '#ef4444');
        setA(debris, 'opacity', s.on ? 0 : 1);
        setT(desig, shortTagDesignation(s.obj.designation) || 'GR-101');
        setT(st, s.on ? 'LIVRE' : 'OBSTRUÍDO');
        setA(st, 'fill', s.on ? s.color : '#ef4444');
      };
    },

    blower(root, ctx) {
      // Soprador / aerador de lóbulos (ISO 14617-6).
      ln(root, 8, 56, 30, 56, { 'stroke-width': 2.2 });
      ln(root, 94, 56, 128, 56, { 'stroke-width': 2.2 });
      arrowHead(root, 132, 56, 0, 6);
      const housing = h('rect', { x: 30, y: 34, width: 64, height: 44, rx: 20, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const rotors = h('g', {}, root);
      h('circle', { cx: 47, cy: 56, r: 10, fill: 'none', stroke: ctx.color, 'stroke-width': 1.6 }, rotors);
      h('circle', { cx: 77, cy: 56, r: 10, fill: 'none', stroke: ctx.color, 'stroke-width': 1.6 }, rotors);
      ln(rotors, 47, 56, 57, 56, { 'stroke-width': 1.6, stroke: ctx.color });
      ln(rotors, 77, 56, 67, 56, { 'stroke-width': 1.6, stroke: ctx.color });
      const desig = txt(root, 108, 24, 'BL-101', 9, { 'font-weight': '700' });
      const st = txt(root, 108, 80, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 24, y: 26, width: 108, height: 62, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(housing, 'stroke', s.on ? s.color : 'currentColor');
        setA(rotors, 'opacity', s.on ? 1 : 0.5);
        setT(desig, shortTagDesignation(s.obj.designation) || 'BL-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    clarifier(root, ctx) {
      // Decantador / sedimentador (ISO 14617-6) com nível de lodo.
      const uid = `clar-clip-${uidSeq++}`;
      const defs = h('defs', {}, root);
      const cp = h('clipPath', { id: uid }, defs);
      const shape = 'M 22 34 H 118 V 88 L 100 108 H 40 L 22 88 Z';
      h('path', { d: shape }, cp);
      ln(root, 70, 8, 70, 22, { 'stroke-width': 2 });
      h('rect', { x: 60, y: 22, width: 20, height: 26, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5 }, root);
      h('path', { d: shape, fill: 'var(--sym-bg)' }, root);
      const fillGroup = h('g', { 'clip-path': `url(#${uid})` }, root);
      const fill = h('rect', { x: 20, y: 80, width: 100, height: 30, fill: ctx.color, opacity: 0.38 }, fillGroup);
      const surface = ln(root, 20, 80, 120, 80, { 'stroke-width': 2, stroke: ctx.color });
      h('path', { d: shape, fill: 'none', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linejoin': 'round' }, root);
      ln(root, 24, 46, 116, 46, { 'stroke-width': 1.2 });
      const desig = txt(root, 120, 18, 'DC-101', 9, { 'font-weight': '700' });
      const val = txt(root, 70, 126, '', 10.5, { 'font-weight': '700' });
      const unit = txt(root, 70, 140, '', 8.5, { opacity: 0.85 });
      return function update(s) {
        const topY = 102 - s.pos01 * 66;
        setA(fill, 'y', topY.toFixed(1));
        setA(fill, 'height', Math.max(0, 108 - topY).toFixed(1));
        setA(fill, 'fill', s.color);
        setA(surface, 'y1', topY.toFixed(1));
        setA(surface, 'y2', topY.toFixed(1));
        setA(surface, 'stroke', s.color);
        setT(desig, shortTagDesignation(s.obj.designation) || 'DC-101');
        setT(val, Number.isFinite(s.num) ? s.num.toFixed(1) : '—');
        setA(val, 'fill', s.color);
        const u = unitOf(s);
        setT(unit, u);
        setA(unit, 'font-size', u.length > 8 ? 7.5 : 8.5);
      };
    },

    mixer(root, ctx) {
      // Misturador / agitador de tanque (ISO 14617-6).
      const tank = h('path', { d: 'M 32 40 H 108 V 88 Q 108 104 92 104 H 48 Q 32 104 32 88 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const motor = h('circle', { cx: 70, cy: 22, r: 12, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      txt(root, 70, 22, 'M', 10, { 'font-weight': '700' });
      ln(root, 70, 34, 70, 86, { 'stroke-width': 2 });
      const blades = h('g', {}, root);
      ln(blades, 52, 80, 88, 80, { 'stroke-width': 2.2, stroke: ctx.color });
      ln(blades, 56, 86, 52, 96, { 'stroke-width': 2, stroke: ctx.color });
      ln(blades, 84, 86, 88, 96, { 'stroke-width': 2, stroke: ctx.color });
      ln(root, 32, 62, 108, 62, { 'stroke-width': 1.2, opacity: 0.55 });
      const desig = txt(root, 114, 20, 'MX-101', 9, { 'font-weight': '700' });
      const st = txt(root, 70, 122, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 28, y: 10, width: 88, height: 98, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(tank, 'stroke', s.on ? s.color : 'currentColor');
        setA(motor, 'stroke', s.on ? s.color : 'currentColor');
        setA(blades, 'opacity', s.on ? 1 : 0.5);
        setT(desig, shortTagDesignation(s.obj.designation) || 'MX-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    conveyor(root, ctx) {
      // Esteira transportadora (ISO 14617-6).
      const belt = h('path', {
        d: 'M 34 52 H 122 A 12 12 0 0 1 122 76 H 34 A 12 12 0 0 1 34 52 Z',
        fill: 'none', stroke: 'currentColor', 'stroke-width': 2,
      }, root);
      h('circle', { cx: 34, cy: 64, r: 7, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      h('circle', { cx: 122, cy: 64, r: 7, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      const trail = h('path', { d: 'M 34 58 H 122', fill: 'none', stroke: ctx.color, 'stroke-width': 1.4, 'stroke-dasharray': '6 6' }, root);
      const boxes = h('g', {}, root);
      for (const x of [46, 74, 102]) {
        h('rect', { x, y: 36, width: 18, height: 12, rx: 1.5, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.3 }, boxes);
      }
      ln(root, 48, 76, 42, 96, { 'stroke-width': 1.8 });
      ln(root, 108, 76, 114, 96, { 'stroke-width': 1.8 });
      const desig = txt(root, 136, 24, 'CV-101', 9, { 'font-weight': '700' });
      const st = txt(root, 78, 98, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 16, y: 24, width: 124, height: 64, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(belt, 'stroke', s.on ? s.color : 'currentColor');
        setA(trail, 'stroke', s.on ? s.color : 'currentColor');
        setA(trail, 'class', s.on ? 'sym-belt-run' : '');
        setT(desig, shortTagDesignation(s.obj.designation) || 'CV-101');
        setT(st, s.on ? 'OPERANDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    filling_machine(root, ctx) {
      // Envasadora / dosadora (ISO 14617-6).
      h('path', { d: 'M 50 12 H 90 L 78 34 H 62 Z', fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8, 'stroke-linejoin': 'round' }, root);
      ln(root, 70, 34, 70, 44, { 'stroke-width': 2 });
      const bottle = h('path', {
        d: 'M 62 50 H 78 V 58 H 86 V 106 H 54 V 58 H 62 Z',
        fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8, 'stroke-linejoin': 'round',
      }, root);
      const liquid = h('rect', { x: 56, y: 86, width: 28, height: 18, fill: ctx.color, opacity: 0.35 }, root);
      const stream = h('path', { d: 'M 70 44 V 50', fill: 'none', stroke: ctx.color, 'stroke-width': 2, 'stroke-dasharray': '2 2' }, root);
      ln(root, 24, 112, 116, 112, { 'stroke-width': 1.8 });
      ln(root, 54, 106, 54, 112, { 'stroke-width': 1.2 });
      ln(root, 86, 106, 86, 112, { 'stroke-width': 1.2 });
      const desig = txt(root, 112, 20, 'FM-101', 9, { 'font-weight': '700' });
      const st = txt(root, 70, 122, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 46, y: 18, width: 52, height: 88, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(bottle, 'stroke', s.on ? s.color : 'currentColor');
        setA(liquid, 'opacity', s.on ? 0.75 : 0.28);
        setA(stream, 'opacity', s.on ? 1 : 0);
        setT(desig, shortTagDesignation(s.obj.designation) || 'FM-101');
        setT(st, s.on ? 'ENCHENDO' : 'PARADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    traffic_light(root, ctx) {
      // Semáforo veicular com três lâmpadas independentes (verde/amarelo/vermelho).
      h('rect', { x: 42, y: 14, width: 36, height: 92, rx: 9, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 2 }, root);
      const red = h('circle', { cx: 60, cy: 34, r: 10, fill: '#ef4444', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      const amber = h('circle', { cx: 60, cy: 60, r: 10, fill: '#f59e0b', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      const green = h('circle', { cx: 60, cy: 86, r: 10, fill: '#22c55e', stroke: 'currentColor', 'stroke-width': 1.4 }, root);
      ln(root, 60, 106, 60, 126, { 'stroke-width': 2 });
      ln(root, 44, 126, 76, 126, { 'stroke-width': 2 });
      const desig = txt(root, 60, 7, 'TL-101', 9, { 'font-weight': '700' });
      const st = txt(root, 98, 60, '', 8.5, { 'font-weight': '700' });
      return function update(s) {
        const fallbackOn = !!s.on;
        const lamps = s.lamps || { green: fallbackOn, yellow: false, red: !fallbackOn };
        setA(red, 'opacity', lamps.red ? 1 : 0.2);
        setA(amber, 'opacity', lamps.yellow ? 1 : 0.25);
        setA(green, 'opacity', lamps.green ? 1 : 0.2);
        setT(desig, shortTagDesignation(s.obj.designation) || 'TL-101');
        let label = 'APAGADO';
        let color = 'currentColor';
        if (lamps.green) { label = 'LIVRE'; color = '#22c55e'; }
        else if (lamps.yellow) { label = 'ATENÇÃO'; color = '#f59e0b'; }
        else if (lamps.red) { label = 'PARE'; color = '#ef4444'; }
        setT(st, label);
        setA(st, 'fill', color);
      };
    },

    barrier(root, ctx) {
      // Cancela automática (simbologia didática de automação viária).
      h('rect', { x: 18, y: 62, width: 16, height: 40, rx: 2, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, root);
      ln(root, 8, 102, 44, 102, { 'stroke-width': 2.2 });
      const arm = h('g', {}, root);
      const armRect = h('rect', { x: 26, y: 76, width: 86, height: 12, rx: 3, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, arm);
      h('rect', { x: 42, y: 76, width: 8, height: 12, fill: '#ef4444', stroke: 'none', opacity: 0.85 }, arm);
      h('rect', { x: 58, y: 76, width: 8, height: 12, fill: '#ef4444', stroke: 'none', opacity: 0.85 }, arm);
      h('rect', { x: 74, y: 76, width: 8, height: 12, fill: '#ef4444', stroke: 'none', opacity: 0.85 }, arm);
      h('rect', { x: 90, y: 76, width: 8, height: 12, fill: '#ef4444', stroke: 'none', opacity: 0.85 }, arm);
      h('circle', { cx: 26, cy: 82, r: 5, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.8 }, arm);
      const desig = txt(root, 124, 20, 'BG-101', 9, { 'font-weight': '700' });
      const st = txt(root, 124, 38, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 8, y: 22, width: 136, height: 82, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(arm, 'transform', `rotate(${s.on ? -60 : 0} 26 82)`);
        setA(armRect, 'stroke', s.on ? s.color : 'currentColor');
        setT(desig, shortTagDesignation(s.obj.designation) || 'BG-101');
        setT(st, s.on ? 'ABERTA' : 'FECHADA');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
      };
    },

    loop_detector(root, ctx) {
      // Detector de laço indutivo no pavimento.
      const asphalt = h('rect', { x: 14, y: 30, width: 112, height: 64, rx: 8, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.3, opacity: 0.65 }, root);
      const loop = h('rect', { x: 36, y: 41, width: 68, height: 30, rx: 15, fill: 'none', stroke: ctx.color, 'stroke-width': 2.2 }, root);
      const inner = h('rect', { x: 44, y: 49, width: 52, height: 14, rx: 7, fill: 'none', stroke: 'currentColor', 'stroke-width': 1, 'stroke-dasharray': '3 3', opacity: 0.7 }, root);
      h('path', { d: 'M 70 71 V 86 H 104', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6 }, root);
      h('rect', { x: 104, y: 76, width: 28, height: 20, rx: 3, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.5 }, root);
      const led = h('circle', { cx: 118, cy: 86, r: 3.5, fill: 'currentColor', stroke: 'none' }, root);
      const desig = txt(root, 70, 16, 'LD-101', 9, { 'font-weight': '700' });
      const st = txt(root, 70, 104, '', 8.5, { 'font-weight': '700' });
      h('rect', { 'data-act': 'toggle', x: 22, y: 30, width: 110, height: 64, fill: 'transparent', stroke: 'none', style: 'cursor:pointer' }, root);
      return function update(s) {
        setA(asphalt, 'stroke', s.on ? s.color : 'currentColor');
        setA(loop, 'stroke', s.on ? s.color : 'currentColor');
        setA(led, 'fill', s.on ? s.color : 'currentColor');
        setT(desig, shortTagDesignation(s.obj.designation) || 'LD-101');
        setT(st, s.on ? 'PRESENTE' : 'LIVRE');
        setA(st, 'fill', s.on ? s.color : 'currentColor');
        void inner;
      };
    },

    process_switch(root, ctx) {
      // Balão ISA 5.1 (LSH/LSL/...) com status elétrico da saída e referência de setpoint.
      const glow = h('circle', {
        cx: 60, cy: 42, r: 33, fill: ctx.color, opacity: 0, stroke: 'none',
      }, root);
      const bubble = isaBalloon(root, 60, 42, 30, 'field');
      // Linha de saída do contato para a direita com pequeno contato NA/estado.
      ln(root, 90, 42, 112, 42, { 'stroke-width': 1.6 });
      const led = h('circle', { cx: 110, cy: 42, r: 4, fill: 'var(--sym-bg)', stroke: 'currentColor', 'stroke-width': 1.2 }, root);

      const info = txt(root, 60, 86, '', 9.5, { 'font-weight': '700' });
      const sub = txt(root, 60, 100, '', 8, { opacity: 0.85 });
      const desig = txt(root, 60, 10, '', 8.5, { 'font-weight': '600' });

      return function update(s) {
        const out = s.on;
        const lm = s.obj.params ? s.obj.params.line_mode : 'field';
        bubble.update(s.letters || s.obj.params.switch_kind || 'LSH', s.loop || '101', lm);
        const swKind = s.obj.params ? s.obj.params.switch_kind : 'LSH';
        // Se designation estiver no padrão XXX-NNN, as letras do balão refletem o tipo selecionado.
        setA(led, 'fill', out ? s.color : 'var(--sym-bg)');
        setA(glow, 'fill', s.color);
        setA(glow, 'opacity', out ? 0.22 : 0);
        setT(info, out ? 'SAÍDA TRUE (1)' : 'SAÍDA FALSE (0)');
        setA(info, 'fill', out ? s.color : 'currentColor');
        const sp = s.obj.params ? s.obj.params.setpoint : 80;
        const hy = s.obj.params ? s.obj.params.histerese : 5;
        setT(sub, `${swKind} SP=${sp} H=${hy}`);
        setT(desig, shortTagDesignation(s.obj.designation || swKind));
      };
    },
  };

  function sFill(c) {
    return c || 'var(--sym-bg)';
  }
  function loopNumber(desig, fallback) {
    const m = String(desig || '').match(/\d+/);
    return m ? m[0] : fallback;
  }

  // Para símbolos que usam ctx.color inicial; garantimos fallback seguro.
  function create(kind, opts) {
    const meta = META[kind] || META.button;
    const builder = BUILDERS[kind] || BUILDERS.button;
    const svg = h('svg', {
      xmlns: NS,
      class: 'sym-svg',
      viewBox: defaultViewBox(kind),
      fill: 'none',
      stroke: 'currentColor',
      'stroke-width': 1.8,
      'stroke-linecap': 'round',
      'stroke-linejoin': 'round',
      role: 'img',
    });
    // Permite viewBox customizado por tipo.
    svg.setAttribute('viewBox', viewBoxFor(kind));
    const ctx = { color: (opts && opts.color) || meta.defaultColor, obj: {} };
    const rawUpdate = builder(svg, ctx);
    return {
      svg,
      update(s) {
        if (s) {
          const params = s.obj && s.obj.params;
          if (params && params.color_by_range) {
            const low = parseHexColor(params.range_color_low) ? params.range_color_low : (meta.rangeLow || '#38bdf8');
            const high = parseHexColor(params.range_color_high) ? params.range_color_high : (meta.rangeHigh || '#ef4444');
            const t = Number.isFinite(s.pos01) ? s.pos01 : 0;
            s = Object.assign({}, s, { color: mixHexColor(low, high, t) });
          }
          if (s.color) ctx.color = s.color;
        }
        rawUpdate(s);
      },
      viewBox: viewBoxFor(kind),
    };
  }

  function viewBoxFor(kind) {
    switch (kind) {
      case 'button': return '0 0 120 86';
      case 'botoeira': return '0 0 120 90';
      case 'button_nc': return '0 0 120 86';
      case 'emergency_stop': return '0 0 120 102';
      case 'switch': return '0 0 120 84';
      case 'breaker': return '0 0 120 84';
      case 'proximity_sensor': return '0 0 124 90';
      case 'potentiometer': return '0 0 120 98';
      case 'lamp': return '0 0 120 84';
      case 'sinaleira': return '0 0 132 112';
      case 'motor': return '0 0 132 104';
      case 'valve': return '0 0 130 112';
      case 'valve_3_2': return '0 0 200 102';
      case 'valve_5_2': return '-2 0 268 108';
      case 'cylinder_sa': return '0 0 150 92';
      case 'cylinder_da': return '0 0 154 96';
      case 'frl': return '0 0 130 114';
      case 'counter': return '0 0 120 112';
      case 'gauge': return '0 0 120 114';
      case 'manometer': return '0 0 120 110';
      case 'slider': return '0 0 120 108';
      case 'incrementer': return '0 0 120 98';
      case 'speedometer': return '0 0 120 114';
      case 'tank': return '0 0 134 130';
      case 'thermometer': return '0 0 130 116';
      case 'pump': return '0 0 132 106';
      case 'control_valve': return '0 0 132 114';
      case 'process_switch': return '0 0 128 110';
      case 'silo': return '0 0 140 146';
      case 'pump_suction': return '0 0 150 124';
      case 'pump_discharge': return '0 0 150 128';
      case 'well_pump': return '0 0 140 150';
      case 'coil': return '0 0 130 92';
      case 'motor_dc': return '0 0 132 108';
      case 'servo_motor': return '0 0 132 108';
      case 'fan': return '0 0 132 108';
      case 'limit_switch': return '0 0 130 96';
      case 'pressure_switch': return '0 0 132 108';
      case 'sinaleira_3': return '0 0 132 130';
      case 'buzzer': return '0 0 130 110';
      case 'compressor': return '0 0 140 120';
      case 'air_receiver': return '0 0 140 138';
      case 'flow_control_valve': return '0 0 140 116';
      case 'vacuum_generator': return '0 0 140 108';
      case 'hyd_pump': return '0 0 132 108';
      case 'hyd_motor': return '0 0 132 108';
      case 'hyd_cylinder': return '0 0 154 96';
      case 'hyd_valve_4_3': return '0 0 200 116';
      case 'hyd_relief_valve': return '0 0 140 116';
      case 'hyd_accumulator': return '0 0 140 120';
      case 'hyd_filter': return '0 0 140 110';
      case 'bucket_elevator': return '0 0 140 156';
      case 'screw_conveyor': return '0 0 156 104';
      case 'rotary_valve': return '0 0 130 114';
      case 'screen': return '0 0 150 108';
      case 'blower': return '0 0 140 112';
      case 'clarifier': return '0 0 140 148';
      case 'mixer': return '0 0 140 130';
      case 'conveyor': return '0 0 156 108';
      case 'filling_machine': return '0 0 140 130';
      case 'traffic_light': return '0 0 120 140';
      case 'barrier': return '0 0 150 112';
      case 'loop_detector': return '0 0 140 112';
      default: return '0 0 120 90';
    }
  }

  function defaultViewBox(kind) {
    return viewBoxFor(kind);
  }

  // Estado de demonstração para miniaturas da paleta (bonito e representativo).
  function sampleState(kind, designation) {
    const meta = META[kind] || {};
    const base = {
      obj: {
        kind,
        designation: designation || meta.defaultDesignation || '-X1',
        color: meta.defaultColor || '#5aaaff',
        min: meta.min !== undefined ? meta.min : 0,
        max: meta.max !== undefined ? meta.max : 100,
        text: '',
        tag_name: '',
        params: {
          switch_kind: 'LSH', setpoint: 80, histerese: 5, curso_mm: 100, passo: 1,
          line_mode: 'field', unit: '', color_by_range: false,
          range_color_low: '#38bdf8', range_color_high: '#ef4444',
        },
      },
      tag: null,
      num: 62,
      on: false,
      pos01: 0.62,
      letters: meta.defaultDesignation ? meta.defaultDesignation.split('-')[0].replace(/^-/, '') : 'PI',
      loop: (meta.defaultDesignation || '101').match(/\d+/) ? (meta.defaultDesignation || '101').match(/\d+/)[0] : '101',
      color: meta.defaultColor || '#5aaaff',
      pressed: false,
      latched: false,
      pos: 0.58,
      switchOut: false,
    };
    base.obj.params.line_mode = meta.hasLineMode ? 'panel' : 'field';
    base.obj.params.unit = meta.defaultUnit || '';
    base.obj.params.color_by_range = false;
    base.obj.params.range_color_low = meta.rangeLow || '#38bdf8';
    base.obj.params.range_color_high = meta.rangeHigh || '#ef4444';
    switch (kind) {
      case 'lamp':
      case 'sinaleira':
      case 'motor':
      case 'valve':
      case 'pump':
      case 'pump_suction':
      case 'pump_discharge':
      case 'well_pump':
        base.on = true;
        base.tag = { value: true, data_type: 'Bool' };
        break;
      case 'coil':
      case 'motor_dc':
      case 'servo_motor':
      case 'fan':
      case 'buzzer':
      case 'compressor':
      case 'flow_control_valve':
      case 'vacuum_generator':
      case 'hyd_pump':
      case 'hyd_motor':
      case 'hyd_cylinder':
      case 'hyd_valve_4_3':
      case 'hyd_relief_valve':
      case 'bucket_elevator':
      case 'screw_conveyor':
      case 'rotary_valve':
      case 'screen':
      case 'blower':
      case 'mixer':
      case 'conveyor':
      case 'filling_machine':
      case 'traffic_light':
      case 'barrier':
      case 'loop_detector':
        base.on = true;
        base.tag = { value: true, data_type: 'Bool' };
        break;
      case 'button':
      case 'botoeira':
        base.pressed = true;
        base.on = true;
        base.obj.text = kind === 'botoeira' ? 'LIGAR' : '';
        break;
      case 'switch':
      case 'breaker':
        base.switchOut = true;
        base.on = true;
        break;
      case 'limit_switch':
      case 'pressure_switch':
        base.switchOut = true;
        base.on = true;
        base.tag = { value: true, data_type: 'Bool' };
        break;
      case 'proximity_sensor':
        base.pressed = true;
        base.on = true;
        break;
      case 'button_nc':
        base.pressed = false;
        base.on = true;
        break;
      case 'emergency_stop':
        base.latched = false;
        base.on = true;
        break;
      case 'valve_3_2':
      case 'valve_5_2':
        base.on = true;
        break;
      case 'tank':
      case 'silo':
      case 'thermometer':
      case 'gauge':
      case 'manometer':
      case 'speedometer':
      case 'slider':
      case 'frl':
      case 'control_valve':
        base.tag = { value: base.num, data_type: 'Real' };
        break;
      case 'air_receiver':
        base.num = 6.2;
        base.tag = { value: 6.2, data_type: 'Real' };
        break;
      case 'hyd_accumulator':
      case 'hyd_filter':
      case 'clarifier':
        base.tag = { value: base.num, data_type: 'Real' };
        break;
      case 'counter':
        base.num = 128;
        base.tag = { value: 128, data_type: 'Int' };
        break;
      case 'incrementer':
        base.num = 10;
        base.tag = { value: 10, data_type: 'Int' };
        break;
      case 'process_switch':
        base.on = true;
        base.tag = { value: true, data_type: 'Bool' };
        break;
      default:
        break;
    }
    if (kind === 'process_switch') {
      const parts = (base.obj.designation || 'LSH-101').split('-');
      base.letters = parts[0] || 'LSH';
    } else if (kind === 'tank') {
      base.letters = 'TK';
    } else if (kind === 'silo') {
      base.letters = 'SL';
    } else if (kind === 'thermometer') {
      base.letters = 'TI';
    } else if (kind === 'speedometer') {
      base.letters = 'SI';
    }
    return base;
  }

  function thumbnail(kind) {
    const inst = create(kind, {});
    const st = sampleState(kind);
    inst.update(st);
    // Limpa ids de clipPath potencialmente repetidos nas miniaturas (usa sem clip duplicado).
    inst.svg.removeAttribute('width');
    inst.svg.removeAttribute('height');
    return inst.svg.outerHTML;
  }

  window.OpenLogicSymbols = {
    META,
    create,
    thumbnail,
    splitDesignation,
  };
})();
