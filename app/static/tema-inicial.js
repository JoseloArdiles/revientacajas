/*
 * tema-inicial.js: pone el modo de color y los ajustes de aspecto ANTES de que se pinte nada.
 * Plan maestro 6.5.8, 3.12.13 y 4.14.2; canon K51, K52, K53, K54 y K105.
 *
 * Por qué existe: la interfaz (Svelte) tarda unos cientos de milisegundos en arrancar. Si esperase
 * a ella para leer los ajustes, quien juega de día con el sistema en oscuro vería un instante de
 * noche y luego un salto a día: el «destello». Este archivo va en el <head> de app.html, antes que
 * nada, y el navegador lo ejecuta (es síncrono) antes de pintar el primer fotograma.
 *
 * Por qué es un archivo aparte y no un <script> en línea: así la política de seguridad de
 * contenidos (CSP) no tiene que permitir scripts en línea.
 *
 * Qué hace: lee de localStorage («rc.ajustes.v1») el bloque de la partida activa (la de esta
 * pestaña, si ya ha abierto una), o el bloque «equipo» si no hay ninguna (3.12.13); resuelve
 * «Como el sistema» y «Según la hora», y pone en
 * <html> los atributos que usan tokens.css y base.css: data-tema, data-esmalte, data-movimiento,
 * data-contraste, data-daltonismo, data-foco, data-fondos, data-texturas, data-interlineado,
 * data-enlaces, data-lectura, data-paralaje y data-pilotos, y las variables --escala-texto, --escala-codigo, --medida y --zona-pulsable. Si
 * la clave no existe o está dañada, usa los valores por defecto y no falla.
 *
 * La interfaz reutiliza estas mismas funciones (window.rcTema) para aplicar los cambios: así solo
 * hay un sitio que decide qué atributo corresponde a cada ajuste.
 */
(function () {
	'use strict';

	var CLAVE = 'rc.ajustes.v1';
	// Los 7 pasos del tamaño del texto (canon K53): del 90 % al 200 %.
	var ESCALAS = [0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];
	var raiz = document.documentElement;

	// El bloque de ajustes que manda ahora: el de la partida activa o, si no hay, el del equipo.
	function leer() {
		try {
			var todo = JSON.parse(localStorage.getItem(CLAVE) || 'null');
			if (!todo || typeof todo !== 'object') return {};
			var activa = sessionStorage.getItem('rc.partida') || todo.activa;
			var partida = activa && todo.partidas ? todo.partidas[activa] : null;
			return (partida && typeof partida === 'object' ? partida : todo.equipo) || {};
		} catch (e) {
			// JSON roto o localStorage bloqueado (modo privado estricto): valores por defecto.
			return {};
		}
	}

	// «08:00» -> minutos desde medianoche. Si no se entiende, el valor por defecto.
	function minutos(texto, defecto) {
		var partes = /^(\d{1,2}):(\d{2})$/.exec(texto || '');
		return partes ? Number(partes[1]) * 60 + Number(partes[2]) : defecto;
	}

	// Lo que pide el sistema operativo, tal como lo ve el navegador.
	function sistema() {
		return {
			oscuro: matchMedia('(prefers-color-scheme: dark)').matches,
			quieto: matchMedia('(prefers-reduced-motion: reduce)').matches,
			contraste: matchMedia('(prefers-contrast: more)').matches
		};
	}

	// Función pura: de los ajustes guardados, lo que pide el sistema y la hora (en minutos), saca
	// los valores que se ponen en <html>. Las pruebas la llaman con casos inventados.
	function resolver(bloque, sis, ahora) {
		var aspecto = bloque.aspecto || {};
		var lectura = bloque.lectura || {};
		var movimiento = bloque.movimiento || {};
		var acceso = bloque.acceso || {};

		// «Lectura fácil» manda sobre lo que elige por su cuenta: el aire, el ancho y los adornos (4.15.6).
		var facil = lectura.facil === true;

		var tema;
		if (aspecto.modo_color === 'noche' || aspecto.modo_color === 'dia') {
			tema = aspecto.modo_color;
		} else if (aspecto.modo_color === 'hora') {
			// Día de 8:00 a 20:00 si no se han cambiado las horas (canon d.14).
			var dia = minutos(aspecto.dia_desde, 8 * 60);
			var noche = minutos(aspecto.noche_desde, 20 * 60);
			tema = ahora >= dia && ahora < noche ? 'dia' : 'noche';
		} else {
			tema = sis.oscuro ? 'noche' : 'dia'; // «Como el sistema», el valor por defecto
		}

		var anim = movimiento.animaciones;
		var mov =
			anim === 'completo' || anim === 'reducido' || anim === 'ninguno'
				? anim
				: sis.quieto
					? 'reducido'
					: 'completo';

		var contraste =
			acceso.contraste === 'si' || (acceso.contraste !== 'no' && sis.contraste) ? 'alto' : 'normal';

		var esmalte =
			aspecto.esmalte === 'azul-telegrafo' || aspecto.esmalte === 'gris-acero'
				? aspecto.esmalte
				: 'serie';

		var daltonismo =
			acceso.daltonismo === 'rojo-verde' || acceso.daltonismo === 'azul-amarillo'
				? acceso.daltonismo
				: 'no';

		// Solo valen los 7 pasos; cualquier otro número va al paso más cercano.
		var pedido = Number(lectura.tamano) || 1;
		var escala = ESCALAS.reduce(function (mejor, paso) {
			return Math.abs(paso - pedido) < Math.abs(mejor - pedido) ? paso : mejor;
		}, 1);

		return {
			tema: tema,
			esmalte: esmalte,
			movimiento: mov,
			contraste: contraste,
			daltonismo: daltonismo,
			foco: acceso.foco === true ? 'visible' : 'normal',
			zonas: acceso.zonas === 56 ? 56 : 44,
			escala: escala,
			escalaCodigo: { mas: 1.15, menos: 0.9 }[lectura.tamano_codigo] || 1,
			medida: facil ? 56 : lectura.medida === 80 ? 80 : 64,
			interlineado: facil || lectura.interlineado === 'amplio' ? 'amplio' : 'normal',
			enlaces: lectura.subrayar_enlaces === false ? 'lisos' : 'subrayados',
			fondos: facil || aspecto.fondos === 'sencillos' ? 'sencillos' : 'completos',
			texturas: facil || aspecto.texturas === false ? 'no' : 'si',
			lectura: facil ? 'facil' : 'normal',
			// Con las animaciones reducidas, ni los fondos se mueven ni los pilotos laten, se diga lo que se diga (5.7.5).
			paralaje: mov === 'completo' && !facil && movimiento.paralaje !== false ? 'si' : 'no',
			pilotos: mov === 'completo' && movimiento.pilotos !== false ? 'laten' : 'fijos'
		};
	}

	// Pone los atributos en <html>. Sin argumento, lee lo guardado.
	function aplicar(bloque) {
		var ahora = new Date();
		var r = resolver(bloque || leer(), sistema(), ahora.getHours() * 60 + ahora.getMinutes());
		raiz.dataset.tema = r.tema;
		raiz.dataset.esmalte = r.esmalte;
		raiz.dataset.movimiento = r.movimiento;
		raiz.dataset.contraste = r.contraste;
		raiz.dataset.daltonismo = r.daltonismo;
		raiz.dataset.foco = r.foco;
		raiz.dataset.fondos = r.fondos;
		raiz.dataset.texturas = r.texturas;
		raiz.dataset.interlineado = r.interlineado;
		raiz.dataset.enlaces = r.enlaces;
		raiz.dataset.lectura = r.lectura;
		raiz.dataset.paralaje = r.paralaje;
		raiz.dataset.pilotos = r.pilotos;
		raiz.style.setProperty('--escala-texto', String(r.escala));
		raiz.style.setProperty('--escala-codigo', String(r.escalaCodigo));
		raiz.style.setProperty('--medida', r.medida + 'ch');
		raiz.style.setProperty('--zona-pulsable', r.zonas + 'px');
		return r;
	}

	aplicar();
	window.rcTema = { CLAVE: CLAVE, ESCALAS: ESCALAS, leer: leer, resolver: resolver, aplicar: aplicar };
})();
