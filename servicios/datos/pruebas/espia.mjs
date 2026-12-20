// servicios/datos/pruebas/espia.mjs
//
// SOLO PRUEBAS. Envuelve el Worker compilado (../build/index.js) sin tocar su código y anota:
//
// - qué cabeceras de la petición lee (y cómo: get, has, entries...), y si toca el objeto `cf`;
// - cada llamada a D1: las sentencias, y el `meta` que devuelve D1 (filas leídas y escritas,
//   `size_after`, duración).
//
// Lo devuelve en la cabecera `x-espia` de la respuesta. Además:
//
// - `x-prueba-recogida: cerrada` cambia la variable RECOGIDA solo para esa petición (el interruptor);
// - `POST /__pruebas/sql` ejecuta SQL en la D1 local (preparar y comprobar las pruebas).
//
// Las cabeceras `x-prueba-*` se quitan antes de pasar la petición al Worker. Este archivo no entra en
// ningún despliegue: deploy/cloudflare/datos/wrangler.jsonc apunta a build/index.js, y
// comprobar-datos.sh lo vigila.

import { WorkerEntrypoint } from 'cloudflare:workers';
import Trabajador from '../build/index.js';

function espiarCabeceras(cabeceras, anotadas) {
  return new Proxy(cabeceras, {
    get(objetivo, prop) {
      const valor = Reflect.get(objetivo, prop, objetivo);
      if (typeof valor !== 'function') return valor;
      return (...args) => {
        const nombre = typeof prop === 'symbol' ? prop.toString() : prop;
        anotadas.push(args.length > 0 && typeof args[0] === 'string' ? `${nombre}:${args[0].toLowerCase()}` : nombre);
        return valor.apply(objetivo, args);
      };
    },
  });
}

function espiarPeticion(peticion, registro) {
  const cabeceras = espiarCabeceras(peticion.headers, registro.cabeceras);
  const cf = peticion.cf
    ? new Proxy(peticion.cf, {
        get(objetivo, prop) {
          registro.cf.push(String(prop));
          return Reflect.get(objetivo, prop);
        },
        ownKeys(objetivo) {
          registro.cf.push('(claves)');
          return Reflect.ownKeys(objetivo);
        },
      })
    : peticion.cf;
  return new Proxy(peticion, {
    get(objetivo, prop) {
      registro.peticion.add(String(prop));
      if (prop === 'headers') return cabeceras;
      if (prop === 'cf') return cf;
      const valor = Reflect.get(objetivo, prop, objetivo);
      return typeof valor === 'function' && prop !== 'constructor' ? valor.bind(objetivo) : valor;
    },
  });
}

function espiarD1(base, llamadas) {
  const reales = new WeakMap();
  const textos = new WeakMap();
  const envolver = (sentencia, sql) => {
    const espia = new Proxy(sentencia, {
      get(objetivo, prop) {
        const valor = Reflect.get(objetivo, prop, objetivo);
        if (typeof valor !== 'function' || prop === 'constructor') return valor;
        if (prop === 'bind') {
          return (...args) => {
            const atada = envolver(valor.apply(objetivo, args), sql);
            textos.set(atada, { sql, parametros: args.length });
            return atada;
          };
        }
        if (['all', 'run', 'first', 'raw'].includes(prop)) {
          return async (...args) => {
            const resultado = await valor.apply(objetivo, args);
            llamadas.push({ metodo: prop, sentencias: [textos.get(espia) ?? { sql, parametros: 0 }], metas: [resultado?.meta ?? null] });
            return resultado;
          };
        }
        return valor.bind(objetivo);
      },
    });
    reales.set(espia, sentencia);
    return espia;
  };
  return new Proxy(base, {
    get(objetivo, prop) {
      const valor = Reflect.get(objetivo, prop, objetivo);
      if (prop === 'prepare') return (sql) => envolver(valor.call(objetivo, sql), sql);
      if (prop === 'batch') {
        return async (sentencias) => {
          const lista = Array.from(sentencias);
          const resultados = await valor.call(objetivo, lista.map((s) => reales.get(s) ?? s));
          llamadas.push({ metodo: 'batch', sentencias: lista.map((s) => textos.get(s)), metas: resultados.map((r) => r.meta) });
          return resultados;
        };
      }
      return typeof valor === 'function' && prop !== 'constructor' ? valor.bind(objetivo) : valor;
    },
  });
}

function sinCabecerasDePrueba(peticion) {
  const cabeceras = new Headers();
  for (const [nombre, valor] of peticion.headers) {
    if (!nombre.startsWith('x-prueba-')) cabeceras.append(nombre, valor);
  }
  return new Request(peticion, { headers: cabeceras });
}

export default class Espia extends WorkerEntrypoint {
  async fetch(peticion) {
    const url = new URL(peticion.url);
    if (url.pathname === '/__pruebas/sql') {
      const { sql, parametros = [] } = await peticion.json();
      const resultado = await this.env.DATOS.prepare(sql).bind(...parametros).all();
      return Response.json({ filas: resultado.results, meta: resultado.meta });
    }
    const registro = { cabeceras: [], cf: [], peticion: new Set(), d1: [] };
    const env = { ...this.env, DATOS: espiarD1(this.env.DATOS, registro.d1) };
    const recogida = peticion.headers.get('x-prueba-recogida');
    if (recogida) env.RECOGIDA = recogida;
    const espiada = espiarPeticion(sinCabecerasDePrueba(peticion), registro);
    const inicio = Date.now();
    const respuesta = await Trabajador.prototype.fetch.call({ env, ctx: this.ctx }, espiada);
    const anotado = { ...registro, peticion: [...registro.peticion], ms_reloj: Date.now() - inicio };
    const copia = new Response(respuesta.body, respuesta);
    copia.headers.set('x-espia', JSON.stringify(anotado));
    return copia;
  }

  async scheduled(controlador) {
    return Trabajador.prototype.scheduled.call({ env: this.env, ctx: this.ctx }, controlador);
  }
}
