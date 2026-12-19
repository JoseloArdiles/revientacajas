/* =============================================================================
   tema.js: lo mínimo común a todas las maquetas.
   1. Antes de pintar: resuelve tema, movimiento, contraste, fuente y escala
      (parámetro de la URL > ajustes guardados en localStorage > sistema).
   2. Al cargar: inyecta los iconos, conecta el conmutador de tema y ofrece
      Herrumbre.dial(), el dial compartido (portada, reto y ajustes).
   Parámetros útiles para capturas: ?tema=sistema|hora|noche|dia
   ?mov=completo|reducido|ninguno  ?contraste=alto  ?daltonismo=si  ?escala=0.9..2.0
   Modo de color (canon K54): «Como el sistema» (sistema), «Según la hora» (hora: día de
   8:00 a 20:00, los valores por defecto de d.14), «Noche» y «Día».
   ============================================================================= */
(function () {
  "use strict";
  const CLAVE = "rc.ajustes.v1";
  const raiz = document.documentElement;
  const params = new URLSearchParams(location.search);

  function leerAjustes() {
    try { return JSON.parse(localStorage.getItem(CLAVE)) || {}; } catch (e) { return {}; }
  }
  function guardarAjustes(cambios) {
    const a = Object.assign(leerAjustes(), cambios);
    try { localStorage.setItem(CLAVE, JSON.stringify(a)); } catch (e) { /* modo privado: se avisa en Ajustes */ }
    return a;
  }

  const sistemaOscuro = matchMedia("(prefers-color-scheme: dark)");
  const sistemaQuieto = matchMedia("(prefers-reduced-motion: reduce)");

  const DIA_EMPIEZA = 8, NOCHE_EMPIEZA = 20;
  function temaPedido(a) { return params.get("tema") || a.tema || "sistema"; }
  function temaEfectivo(a) {
    const pedido = temaPedido(a);
    if (pedido === "noche" || pedido === "dia") return pedido;
    if (pedido === "hora") {
      const h = new Date().getHours();
      return h >= DIA_EMPIEZA && h < NOCHE_EMPIEZA ? "dia" : "noche";
    }
    return sistemaOscuro.matches ? "noche" : "dia";
  }
  function movimientoEfectivo(a) {
    const pedido = params.get("mov") || a.movimiento || "sistema";
    if (["completo", "reducido", "ninguno"].includes(pedido)) return pedido;
    return sistemaQuieto.matches ? "reducido" : "completo";
  }

  function aplicar(a) {
    // Parámetros solo para revisar las maquetas (no se guardan): ?contraste=alto ?daltonismo=si ?escala=1.5
    if (params.get("contraste")) a = Object.assign({}, a, { contraste: params.get("contraste") });
    if (params.get("daltonismo")) a = Object.assign({}, a, { daltonismo: params.get("daltonismo") === "si" });
    if (params.get("escala")) a = Object.assign({}, a, { escala: Number(params.get("escala")) });
    raiz.dataset.tema = temaEfectivo(a);
    raiz.dataset.movimiento = movimientoEfectivo(a);
    raiz.dataset.contraste = a.contraste === "alto" ? "alto" : "normal";
    // Colores para daltonismo (K64): «No», «Rojo y verde» y, cuando exista su paleta, «Azul y amarillo».
    if (a.daltonismo && a.daltonismo !== "no") raiz.dataset.daltonismo = "si"; else delete raiz.dataset.daltonismo;
    if (a.fuente === "lectura-facil") raiz.dataset.fuente = "lectura-facil"; else delete raiz.dataset.fuente;
    raiz.style.setProperty("--escala-texto", String(a.escala || 1));
    // Las media queries no ven la escala del texto: con texto grande, las pantallas densas pasan a una columna.
    if ((a.escala || 1) >= 1.3) raiz.dataset.textoGrande = ""; else delete raiz.dataset.textoGrande;
  }
  aplicar(leerAjustes());

  // Con «Como el sistema», seguir al sistema en vivo; con «Según la hora», mirar el reloj al volver
  // a la pestaña (sin temporizadores: nada se mueve si la persona no hace nada).
  sistemaOscuro.addEventListener("change", () => { aplicar(leerAjustes()); sincronizarConmutadores(); });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden || temaPedido(leerAjustes()) !== "hora") return;
    const antes = raiz.dataset.tema;
    aplicar(leerAjustes());
    if (raiz.dataset.tema !== antes) { sincronizarConmutadores(); document.dispatchEvent(new CustomEvent("herrumbre:tema", { detail: raiz.dataset.tema })); }
  });
  sistemaQuieto.addEventListener("change", () => aplicar(leerAjustes()));

  function cambiarTema(nuevo, guardar = true) {
    raiz.classList.add("cambiando-tema");
    const a = guardar ? guardarAjustes({ tema: nuevo }) : Object.assign(leerAjustes(), { tema: nuevo });
    if (params.has("tema")) params.delete("tema");
    aplicar(a);
    setTimeout(() => raiz.classList.remove("cambiando-tema"), 450);
    sincronizarConmutadores();
    document.dispatchEvent(new CustomEvent("herrumbre:tema", { detail: raiz.dataset.tema }));
  }

  // Un conmutador con las cuatro teclas marca lo pedido («Como el sistema», «Según la hora»...);
  // uno con solo «Noche» y «Día» marca el modo que se ve. La tecla automática activa añade el
  // modo de ahora en un <span data-ahora>: «Como el sistema: ahora noche».
  function sincronizarConmutadores() {
    const pedido = temaPedido(leerAjustes());
    const ahora = raiz.dataset.tema === "dia" ? "día" : "noche";
    document.querySelectorAll("[data-conmutador-tema]").forEach((grupo) => {
      const entradas = [...grupo.querySelectorAll("input")];
      const marca = entradas.some((i) => i.value === pedido) ? pedido : raiz.dataset.tema;
      entradas.forEach((i) => {
        i.checked = i.value === marca;
        const span = i.parentElement.querySelector("[data-ahora]");
        if (span) span.textContent = i.checked && (i.value === "sistema" || i.value === "hora") ? `: ahora ${ahora}` : "";
      });
    });
    document.querySelectorAll("select[data-selector-tema]").forEach((sel) => {
      sel.value = pedido;
      [...sel.options].forEach((o) => {
        const base = o.dataset.base || (o.dataset.base = o.textContent);
        o.textContent = o.value === pedido && (pedido === "sistema" || pedido === "hora") ? `${base}: ahora ${ahora}` : base;
      });
    });
  }

  /* ---------------------------------------------------------------------------
     Iconos «grabados en latón» (§4.6): rejilla de 24 px, trazo 1,75.
     --------------------------------------------------------------------------- */
  const ICONOS = {
    luna: '<path d="M19.5 14.6A8 8 0 0 1 9.4 4.5a8 8 0 1 0 10.1 10.1Z"/>',
    sol: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2.8M12 18.7v2.8M2.5 12h2.8M18.7 12h2.8M5.3 5.3l2 2M16.7 16.7l2 2M5.3 18.7l2-2M16.7 7.3l2-2"/>',
    automatico: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5a8.5 8.5 0 0 0 0 17Z" fill="currentColor"/>',
    engranaje: '<circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="6.5"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1"/>',
    cuaderno: '<rect x="5" y="3" width="14" height="18" rx="1.5"/><path d="M9 3v18M12 8h4M12 11.5h4"/>',
    plano: '<path d="M3 6.2 9 4l6 2.2L21 4v13.8L15 20l-6-2.2L3 20Z"/><path d="M9 4v13.8M15 6.2V20"/>',
    llave: '<circle cx="7" cy="12" r="3.6"/><path d="M10.6 12H21M17.2 12v3.6M20 12v2.6"/>',
    ojo: '<path d="M2 12s3.6-6 10-6 10 6 10 6-3.6 6-10 6S2 12 2 12Z"/><circle cx="12" cy="12" r="2.6"/>',
    candado: '<rect x="5" y="10.5" width="14" height="10" rx="1.5"/><path d="M8 10.5v-3a4 4 0 0 1 8 0v3M12 14.5v2.6"/>',
    abierto: '<rect x="5" y="10.5" width="14" height="10" rx="1.5"/><path d="M8 10.5v-3a4 4 0 0 1 7.6-1.8M12 14.5v2.6"/>',
    exito: '<circle cx="12" cy="12" r="9"/><path d="M8 12.5l2.8 2.8 5.4-5.8"/>',
    error: '<path d="M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3Z"/><path d="M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6"/>',
    aviso: '<path d="M12 3.5 21.5 20h-19Z"/><path d="M12 9.8v4.6M12 16.4v1.6"/>',
    info: '<rect x="3.5" y="3.5" width="17" height="17" rx="4"/><path d="M12 10.8v6M12 7.2v1.6"/>',
    manivela: '<circle cx="6.5" cy="17.5" r="2.6"/><path d="M8.4 15.6 16.6 7.4"/><path d="M16.6 7.4 19.8 4.2" stroke-width="3.4" stroke-linecap="round"/>',
    atras: '<path d="M14.5 6 8.5 12l6 6"/>',
    adelante: '<path d="M9.5 6l6 6-6 6"/>',
    principio: '<path d="M16.5 6l-6 6 6 6M7.5 6v12"/>',
    final: '<path d="M7.5 6l6 6-6 6M16.5 6v12"/>',
    altavoz: '<path d="M4 9.5h4l5-4v13l-5-4H4Z"/><path d="M16.5 9a4.2 4.2 0 0 1 0 6M19 6.5a7.8 7.8 0 0 1 0 11"/>',
    casa: '<path d="M3.5 11 12 4l8.5 7M6 9.5V20h12V9.5"/><path d="M10 20v-5h4v5"/>',
    tranvia: '<rect x="5" y="6" width="14" height="11" rx="2"/><path d="M5 11.5h14M9 17l-2 3.5M15 17l2 3.5M12 3v3M9 3h6"/>',
    libro: '<path d="M12 6.6C10 5 7 4.6 3.5 5v13c3.5-.4 6.5.1 8.5 1.6 2-1.5 5-2 8.5-1.6V5C17 4.6 14 5 12 6.6Z"/><path d="M12 6.6v13"/>',
    estetoscopio: '<path d="M6 3v5a4 4 0 0 0 8 0V3M10 12v3a4 4 0 0 0 8 0v-2.2"/><circle cx="18" cy="10.6" r="2.1"/>',
    exportar: '<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19.5h14"/>',
    importar: '<path d="M12 15V4M7.5 8.5 12 4l4.5 4.5M5 19.5h14"/>',
    papelera: '<path d="M4 7h16M9.5 7V4.5h5V7M6.5 7l1 13h9l1-13M10 11v5.5M14 11v5.5"/>',
    insignia: '<circle cx="12" cy="9" r="5.6"/><path d="M8.6 13.4 7 21l5-2.6 5 2.6-1.6-7.6"/>',
    llavero: '<circle cx="8.5" cy="8.5" r="4.5"/><path d="M11.7 11.7l7 7M16.2 16.2l-1.9 1.9M18.7 18.7l-1.9 1.9"/>',
    reloj: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
    campana: '<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15ZM10 20.5h4"/>',
    ondas: '<path d="M3 9c3-3 6 3 9 0s6 3 9 0M3 15c3-3 6 3 9 0s6 3 9 0"/>',
    contraste: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17a8.5 8.5 0 0 0 0-17Z" fill="currentColor"/>',
    dial: '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="3"/><path d="M12 3.5V6M20.5 12H18M12 20.5V18M3.5 12H6"/>',
    archivo: '<rect x="3.5" y="4" width="17" height="5" rx="1"/><path d="M5 9v10.5h14V9M10 13h4"/>',
    lapiz: '<path d="M4 20l1-4.6L15.6 4.8a2.1 2.1 0 0 1 3 3L8 18.4Z"/><path d="M13.6 6.8l3 3"/>',
    lupa: '<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5.5 5.5"/>',
    texto: '<path d="M3.5 19 8 5h1.2l4.5 14M5.2 14h6.6M15 19v-6.2a2.6 2.6 0 0 1 5.2 0V19M15 15.6h5.2"/>',
    moneda: '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="5.4"/><path d="M12 9.6v4.8"/>',
    gancho: '<path d="M12 3v6a3.5 3.5 0 1 1-3.5 3.5"/><circle cx="12" cy="3" r="1"/>',
  };

  function insertarIconos() {
    const NS = "http://www.w3.org/2000/svg";
    const sprite = document.createElementNS(NS, "svg");
    sprite.setAttribute("aria-hidden", "true");
    sprite.style.cssText = "position:absolute;width:0;height:0;overflow:hidden";
    sprite.innerHTML = Object.entries(ICONOS)
      .map(([id, d]) => `<symbol id="i-${id}" viewBox="0 0 24 24">${d}</symbol>`).join("");
    document.body.prepend(sprite);
  }

  /* ---------------------------------------------------------------------------
     El dial (§4.9): esfera de marfil con 100 marcas, mando de latón con aguja.
     La lista de opciones es el control real; el dial es su eco visual.
     --------------------------------------------------------------------------- */
  function polar(r, grados) {
    const a = (grados - 90) * Math.PI / 180;
    return [r * Math.cos(a), r * Math.sin(a)];
  }

  function dial(svg, cfg = {}) {
    const id = cfg.id || ("d" + Math.random().toString(36).slice(2, 7));
    const posiciones = cfg.posiciones || [];   // [{angulo, rotulo}]
    const sectores = cfg.sectores || [];       // [{desde, hasta, texto}]
    const conSectores = sectores.length > 0;
    const R = conSectores ? 162 : 128;
    svg.setAttribute("viewBox", `${-R} ${-R} ${2 * R} ${2 * R}`);

    let marcas = "";
    for (let i = 0; i < 100; i++) {
      const largo = i % 10 === 0 ? 14 : i % 5 === 0 ? 10 : 6;
      const [x1, y1] = polar(97, i * 3.6), [x2, y2] = polar(97 - largo, i * 3.6);
      const grueso = i % 10 === 0 ? 2.2 : i % 5 === 0 ? 1.6 : 1.1;
      marcas += `<line x1="${x1.toFixed(2)}" y1="${y1.toFixed(2)}" x2="${x2.toFixed(2)}" y2="${y2.toFixed(2)}" stroke-width="${grueso}"/>`;
    }
    let numeros = "";
    for (let i = 0; i < 10; i++) {
      const [x, y] = polar(70, i * 36);
      numeros += `<text x="${x.toFixed(2)}" y="${y.toFixed(2)}" transform="rotate(${i * 36} ${x.toFixed(2)} ${y.toFixed(2)})">${i * 10}</text>`;
    }
    let rotulos = "";
    posiciones.forEach((p, n) => {
      const [x, y] = polar(112, p.angulo);
      rotulos += `<g class="dial__posicion" data-pos="${n}"><circle cx="${x.toFixed(2)}" cy="${y.toFixed(2)}" r="11"/><text x="${x.toFixed(2)}" y="${(y + 5.5).toFixed(2)}">${p.rotulo}</text></g>`;
    });
    let arcos = "";
    sectores.forEach((s, n) => {
      const r = 141;
      const [x1, y1] = polar(r, s.desde), [x2, y2] = polar(r, s.hasta);
      const barrido = s.hasta > s.desde ? 1 : 0;
      // En la mitad inferior el texto iría boca abajo; los sectores del reto están arriba.
      arcos += `<path id="${id}-arco${n}" d="M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${r} ${r} 0 0 ${barrido} ${x2.toFixed(2)} ${y2.toFixed(2)}" fill="none"/>`;
      const [a1, b1] = polar(128, s.desde + 4), [a2, b2] = polar(128, s.hasta - 4);
      arcos += `<path class="dial__sector-linea" d="M ${a1.toFixed(2)} ${b1.toFixed(2)} A 128 128 0 0 ${barrido} ${a2.toFixed(2)} ${b2.toFixed(2)}"/>`;
      arcos += `<text class="dial__sector"><textPath href="#${id}-arco${n}" startOffset="50%">${s.texto}</textPath></text>`;
    });

    svg.innerHTML = `
      <defs>
        <linearGradient id="${id}-bisel" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stop-color="#F6DE9C"/><stop offset=".28" stop-color="#E2BC5E"/>
          <stop offset=".5" stop-color="#B98E35"/><stop offset=".72" stop-color="#E9C870"/>
          <stop offset="1" stop-color="#9C7428"/>
        </linearGradient>
        <radialGradient id="${id}-cara" cx=".38" cy=".32" r=".8">
          <stop offset="0" stop-color="#FBF5E4"/><stop offset=".7" stop-color="#F1E8CF"/><stop offset="1" stop-color="#DCCFAE"/>
        </radialGradient>
        <linearGradient id="${id}-mando" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stop-color="#FFF0BE"/><stop offset=".35" stop-color="#E2BC5E"/>
          <stop offset=".75" stop-color="#B08433"/><stop offset="1" stop-color="#7E5C1C"/>
        </linearGradient>
      </defs>
      ${arcos}
      <circle class="dial__sombra" r="126" cx="0" cy="6"/>
      <circle r="124" fill="url(#${id}-bisel)"/>
      <circle r="124" fill="none" stroke="#6B4E14" stroke-width="1.5"/>
      <circle r="100.5" fill="none" stroke="#6B4E14" stroke-opacity=".55" stroke-width="2.5"/>
      ${rotulos}
      <circle r="99" fill="url(#${id}-cara)"/>
      <circle cx="4" cy="8" r="30" fill="#3A2C10" opacity=".22"/>
      <g class="dial__giratorio">
        <g class="dial__marcas" stroke="var(--tinta-esfera)">${marcas}</g>
        <g class="dial__numeros">${numeros}</g>
        <g class="dial__mando">
          <path d="M0 -94 L13 -26 A28 28 0 1 1 -13 -26 Z" fill="url(#${id}-mando)" stroke="#6B4E14" stroke-width="1.5" stroke-linejoin="round"/>
          <path d="M0 -88 L5 -30" stroke="#FFF6D6" stroke-opacity=".7" stroke-width="1.5" fill="none"/>
          <circle r="16" fill="none" stroke="#6B4E14" stroke-opacity=".5" stroke-width="1" stroke-dasharray="1.6 2.4"/>
          <circle r="7" fill="#7E5C1C"/><circle r="4" cx="-1.5" cy="-1.5" fill="#F4DB94"/>
        </g>
      </g>`;

    const giratorio = svg.querySelector(".dial__giratorio");
    let anguloActual = cfg.inicial || 0;
    giratorio.style.transform = `rotate(${anguloActual}deg)`;

    function girarA(angulo, saltos) {
      let delta = ((angulo - anguloActual) % 360 + 540) % 360 - 180; // camino corto
      const destino = anguloActual + delta;
      const dientes = Math.max(1, Math.round(Math.abs(delta) / 3.6)); // un diente por marca de la esfera
      const salto = parseFloat(getComputedStyle(raiz).getPropertyValue("--dur-salto-dial")) || 0;
      const duracion = salto * Math.max(1, saltos || Math.ceil(Math.abs(delta) / 45));
      giratorio.style.transition = duracion > 0 ? `transform ${duracion}ms steps(${dientes}, end)` : "none";
      giratorio.style.transform = `rotate(${destino}deg)`;
      anguloActual = destino;
    }
    function marcarPosicion(n) {
      svg.querySelectorAll(".dial__posicion").forEach((g) => g.classList.toggle("activa", Number(g.dataset.pos) === n));
    }
    return { girarA, marcarPosicion, get angulo() { return anguloActual; } };
  }

  window.Herrumbre = { leerAjustes, guardarAjustes, aplicar, cambiarTema, sincronizarConmutadores, temaPedido, dial, polar, params };

  document.addEventListener("DOMContentLoaded", () => {
    insertarIconos();
    sincronizarConmutadores();
    document.querySelectorAll("[data-conmutador-tema] input").forEach((i) => {
      i.addEventListener("change", () => cambiarTema(i.value));
    });
    document.querySelectorAll("select[data-selector-tema]").forEach((sel) => {
      sel.addEventListener("change", () => cambiarTema(sel.value));
    });
  });
})();
