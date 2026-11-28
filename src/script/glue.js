// The DOM surface a CoreFrame extension actually uses, written in JS on top of a
// handful of host functions. Keeping the glue here means the Rust side only moves
// integers and strings, and the shape of the API is visible in one file.

(function () {
  "use strict";

  function makeNode(id) {
    const node = {
      __id: id,
      get innerHTML() { return __innerHTML(id); },
      set innerHTML(value) {
        const error = __setInnerHTML(id, String(value));
        if (error) throw new Error(error);
      },
      get textContent() { return __text(id); },
      set textContent(value) { __setText(id, String(value)); },
      get className() { return __attr(id, "class") || ""; },
      set className(value) { __setAttr(id, "class", String(value)); },
      appendChild(child) { __append(id, child.__id); return child; },
      remove() { __remove(id); },
      getAttribute(name) { return __attr(id, name); },
      setAttribute(name, value) { __setAttr(id, name, String(value)); },
      get parentElement() { const p = __parent(id); return p < 0 ? null : makeNode(p); },
      get parentNode() { return this.parentElement; },
      get children() { return __children(id).map(makeNode); },
      get firstElementChild() { const kids = __children(id); return kids.length ? makeNode(kids[0]) : null; },
      get lastElementChild() { const kids = __children(id); return kids.length ? makeNode(kids[kids.length - 1]) : null; },
      get nextElementSibling() { const s = __sibling(id, 1); return s < 0 ? null : makeNode(s); },
      get previousElementSibling() { const s = __sibling(id, -1); return s < 0 ? null : makeNode(s); },
      get tagName() { return (__tag(id) || '').toUpperCase(); },
      matches(selector) { return __matches(id, selector); },
      closest(selector) {
        let current = id;
        while (current >= 0) {
          if (__matches(current, selector)) { return makeNode(current); }
          current = __parent(current);
        }
        return null;
      },
      getBoundingClientRect() {
        const rect = __rect(id);
        return { x: 0, y: 0, width: rect[0], height: rect[1], top: 0, left: 0, right: rect[0], bottom: rect[1] };
      },
      get offsetWidth() { return __rect(id)[0]; },
      get offsetHeight() { return __rect(id)[1]; },
      get clientWidth() { return __rect(id)[0]; },
      get clientHeight() { return __rect(id)[1]; },
      get outerHTML() { return __outerHTML(id); },
      append() {
        for (let i = 0; i < arguments.length; i++) {
          const child = arguments[i];
          if (child && typeof child.__id === 'number') { __append(id, child.__id); }
        }
      },
      appendChild(child) { __append(id, child.__id); return child; },
      removeChild(child) { __remove(child.__id); return child; },
      replaceChildren() {
        const kids = __children(id);
        for (let i = 0; i < kids.length; i++) { __remove(kids[i]); }
        for (let i = 0; i < arguments.length; i++) {
          const child = arguments[i];
          if (child && typeof child.__id === 'number') { __append(id, child.__id); }
        }
      },
      insertAdjacentHTML(position, html) {
        const where = String(position || 'beforeend');
        if (where === 'afterbegin') { __prependHTML(id, String(html)); }
        else if (where === 'beforebegin' || where === 'afterend') { __insertSiblingHTML(id, String(html), where === 'afterend'); }
        else { __insertHTML(id, String(html)); }
      },
      // A <template> exposes its content through .content; the page clones it to
      // build the crew list. The parser already keeps those children on the element.
      get content() {
        return this.firstElementChild || (this.children && this.children[0]) || null;
      },
      cloneNode() {
        const holder = document.createElement('div');
        holder.innerHTML = __outerHTML(id);
        return holder.firstElementChild;
      },
      getContext(type) {
        if (String(type) !== '2d') { return null; }
        return canvasContext(id);
      },
      get value() { return __attr(id, "value") || __text(id) || ""; },
      set value(text) { __setAttr(id, "value", String(text)); },
      get checked() { return __attr(id, "checked") !== null; },
      set checked(flag) { __setAttr(id, "checked", flag ? "" : ""); },
      get disabled() { return __attr(id, "disabled") !== null; },
      set disabled(flag) { if (flag) { __setAttr(id, "disabled", ""); } },
      get placeholder() { return __attr(id, "placeholder") || ""; },
      set placeholder(text) { __setAttr(id, "placeholder", String(text)); },
      get src() { return __attr(id, "src") || ""; },
      set src(text) { __setAttr(id, "src", String(text)); },
      get href() { return __attr(id, "href") || ""; },
      set href(text) { __setAttr(id, "href", String(text)); },
      get id() { return __attr(id, "id") || ""; },
      set id(text) { __setAttr(id, "id", String(text)); },
      get width() { return __rect(id)[0]; },
      set width(value) { __setAttr(id, 'width', String(value)); },
      get height() { return __rect(id)[1]; },
      set height(value) { __setAttr(id, 'height', String(value)); },
      click() { dispatch(id, 'click', null); },
      focus() {},
      blur() {},
      addEventListener(type, handler) { listen(id, type, handler); },
      removeEventListener(type, handler) { removeListener(id, type, handler); },
      dispatchEvent(type, detail) { return dispatch(id, type, detail); },
      querySelector(selector) {
        const found = __query(selector, id);
        return found < 0 ? null : makeNode(found);
      },
      querySelectorAll(selector) {
        return __queryAll(selector, id).map(makeNode);
      },
      classList: {
        add: function (name) { __classAdd(id, name); },
        remove: function (name) { __classRemove(id, name); },
        contains: function (name) { return __classContains(id, name); },
        toggle: function (name) {
          if (__classContains(id, name)) { __classRemove(id, name); return false; }
          __classAdd(id, name);
          return true;
        },
      },
      style: new Proxy(
        {
          setProperty: function (name, value) { __setStyle(id, name, String(value)); },
          removeProperty: function (name) { __setStyle(id, name, ""); },
          getPropertyValue: function () { return ""; },
          cssText: "",
        },
        {
          set: function (target, key, value) {
            if (typeof key === "string") {
              const css = key.replace(/[A-Z]/g, function (letter) { return "-" + letter.toLowerCase(); });
              __setStyle(id, css, String(value));
            }
            return true;
          },
          get: function (target, key) {
            return target[key] === undefined ? "" : target[key];
          },
        }
      ),
    };

    node.dataset = new Proxy({}, {
      get: function (_target, key) {
        const value = __attr(id, "data-" + String(key));
        return value === null ? undefined : value;
      },
      set: function (_target, key, value) {
        __setAttr(id, "data-" + String(key), String(value));
        return true;
      },
      has: function (_target, key) {
        return __attr(id, "data-" + String(key)) !== null;
      },
    });

    return node;
  }

  // ── events and timers ──────────────────────────────────────────────
  // Kept on this side on purpose: the host only needs a clock that advances, and
  // callbacks never cross the boundary, so the Rust side stays free of Persistent
  // handles and their lifetimes.

  const listeners = [];
  const timers = [];
  let timerId = 0;
  let clock = 0;

  function listen(id, type, handler) {
    if (typeof handler !== "function") { return; }
    listeners.push({ id: id, type: type, handler: handler });
  }

  function removeListener(id, type, handler) {
    const index = listeners.findIndex(function (entry) {
      return entry.id === id && entry.type === type && entry.handler === handler;
    });
    if (index >= 0) { listeners.splice(index, 1); }
  }

  function dispatch(id, type, detail) {
    let current = id;
    let handled = false;
    // Bubbling: the target first, then its ancestors, up to the document root.
    while (current >= 0) {
      const handlers = listeners.filter(function (entry) {
        return entry.id === current && entry.type === type;
      });
      for (let i = 0; i < handlers.length; i++) {
        handled = true;
        try {
          handlers[i].handler({ type: type, target: makeNode(id), currentTarget: makeNode(current), detail: detail });
        } catch (error) {
          __log("listener " + type + ": " + error);
        }
      }
      current = __parent(current);
    }
    return handled;
  }

  function schedule(fn, ms, repeat) {
    if (typeof fn !== "function") { return 0; }
    timerId += 1;
    timers.push({ id: timerId, fn: fn, due: clock + Math.max(0, Number(ms) || 0), interval: repeat ? Math.max(1, Number(ms) || 1) : null });
    return timerId;
  }

  function cancel(id) {
    const index = timers.findIndex(function (entry) { return entry.id === id; });
    if (index >= 0) { timers.splice(index, 1); }
  }

  // Run every timer due before `maxMs` of virtual time. Returns how many ran, so
  // the host can stop calling when nothing is left.
  globalThis.__pump = function (maxMs) {
    const limit = clock + Number(maxMs || 0);
    let ran = 0;
    while (ran < 500) {
      timers.sort(function (a, b) { return a.due - b.due; });
      const next = timers[0];
      if (!next || next.due > limit) { break; }
      clock = next.due;
      // A one-shot leaves the queue before it runs; an interval stays, rescheduled,
      // so a clearInterval inside its own callback still finds it.
      if (next.interval === null) {
        timers.shift();
      } else {
        next.due = clock + next.interval;
      }
      try {
        next.fn();
      } catch (error) {
        __log("timer: " + error);
      }
      ran += 1;
    }
    return ran;
  };

  globalThis.setTimeout = function (fn, ms) { return schedule(fn, ms, false); };
  globalThis.setInterval = function (fn, ms) { return schedule(fn, ms, true); };
  globalThis.clearTimeout = function (id) { cancel(id); };
  globalThis.clearInterval = function (id) { cancel(id); };
  globalThis.requestAnimationFrame = function (fn) {
    return schedule(function () { fn(clock); }, 16, false);
  };

  const root = makeNode(__rootId());

  globalThis.document = {
    body: root,
    get documentElement() {
      const found = __query("html", -1);
      return found < 0 ? root : makeNode(found);
    },
    get head() {
      const found = __query("head", -1);
      return found < 0 ? root : makeNode(found);
    },
    get readyState() { return "complete"; },
    get title() { return __text(root); },
    set title(value) { __setText(root, String(value)); },
    createTextNode: function (text) { return makeNode(__createText(String(text))); },
    getElementById: function (id) {
      const found = __query("#" + id, -1);
      return found < 0 ? null : makeNode(found);
    },
    querySelector: function (selector) {
      const found = __query(selector, -1);
      return found < 0 ? null : makeNode(found);
    },
    querySelectorAll: function (selector) {
      return __queryAll(selector, -1).map(makeNode);
    },
    createElement: function (tag) { return makeNode(__create(String(tag))); },
    addEventListener: function (type, handler) { listen(-1, type, handler); },
    removeEventListener: function (type, handler) { removeListener(-1, type, handler); },
    dispatchEvent: function (type, detail) { return dispatch(-1, type, detail); },
  };

  globalThis.window = globalThis;
  // The operator's system is in dark mode, which is what Chromium reports and what
  // the page reads to pick its theme.
  globalThis.matchMedia = function (query) {
    const text = String(query || "");
    const wantsDark = text.indexOf("prefers-color-scheme") >= 0 && text.indexOf("dark") >= 0;
    return {
      matches: wantsDark,
      media: text,
      onchange: null,
      addEventListener: function () {},
      removeEventListener: function () {},
      addListener: function () {},
      removeListener: function () {},
      dispatchEvent: function () { return false; },
    };
  };



  // ── canvas 2D ─────────────────────────────────────────────────────
  // A recorder, not a renderer: every drawing call becomes a line the host can
  // replay with tiny-skia once layout knows the canvas box.
  const canvasOps = {};

  function canvasContext(id) {
    const state = { fillStyle: "#000000", strokeStyle: "#000000", lineWidth: 1, globalAlpha: 1, font: "10px sans-serif" };
    const ops = [];
    const record = function (op, args) {
      ops.push({
        op: op,
        args: args,
        fill: String(state.fillStyle),
        stroke: String(state.strokeStyle),
        line: Number(state.lineWidth) || 1,
        alpha: state.globalAlpha === undefined ? 1 : Number(state.globalAlpha),
      });
    };

    const context = {
      get fillStyle() { return state.fillStyle; },
      set fillStyle(value) { state.fillStyle = value; },
      get strokeStyle() { return state.strokeStyle; },
      set strokeStyle(value) { state.strokeStyle = value; },
      get lineWidth() { return state.lineWidth; },
      set lineWidth(value) { state.lineWidth = value; },
      get globalAlpha() { return state.globalAlpha; },
      set globalAlpha(value) { state.globalAlpha = value; },
      get font() { return state.font; },
      set font(value) { state.font = value; },

      beginPath: function () { record("beginPath", []); },
      closePath: function () { record("closePath", []); },
      moveTo: function (x, y) { record("moveTo", [x, y]); },
      lineTo: function (x, y) { record("lineTo", [x, y]); },
      quadraticCurveTo: function (cx, cy, x, y) { record("quadraticCurveTo", [cx, cy, x, y]); },
      bezierCurveTo: function (c1x, c1y, c2x, c2y, x, y) { record("bezierCurveTo", [c1x, c1y, c2x, c2y, x, y]); },
      arc: function (x, y, r, start, end) { record("arc", [x, y, r, start, end]); },
      rect: function (x, y, w, h) { record("rect", [x, y, w, h]); },
      fill: function () { record("fill", []); },
      stroke: function () { record("stroke", []); },
      fillRect: function (x, y, w, h) { record("fillRect", [x, y, w, h]); },
      strokeRect: function (x, y, w, h) { record("strokeRect", [x, y, w, h]); },
      clearRect: function (x, y, w, h) { record("clearRect", [x, y, w, h]); },
      fillText: function (text, x, y) { record("fillText", [String(text), x, y]); },
      save: function () { record("save", []); },
      restore: function () { record("restore", []); },
      translate: function (x, y) { record("translate", [x, y]); },
      scale: function (x, y) { record("scale", [x, y]); },
      setTransform: function (a, b, c, d, e, f) { record("setTransform", [a, b, c, d, e, f]); },
      createLinearGradient: function (x0, y0, x1, y1) {
        const stops = [];
        return {
          addColorStop: function (offset, color) { stops.push([offset, String(color)]); },
          __gradient: stops,
          __from: [x0, y0, x1, y1],
        };
      },
      measureText: function (text) { return { width: String(text).length * 6 }; },
    };

    canvasOps[id] = ops;
    return context;
  }

  globalThis.__takeCanvasOps = function () {
    const out = [];
    for (const key of Object.keys(canvasOps)) {
      for (const entry of canvasOps[key]) {
        out.push([key, entry.op, entry.args.join(","), entry.fill, entry.stroke, entry.line, entry.alpha].join("\\u001f"));
      }
    }
    return out.join("\\u001e");
  };



  // A Promise-shaped fetch: the host answers synchronously, the API stays async so
  // extension code written against a browser does not need to change.
  globalThis.fetch = function (url, options) {
    const method = (options && options.method) || "GET";
    const body = options && options.body ? String(options.body) : "";
    return new Promise(function (resolve, reject) {
      let envelope;
      try {
        envelope = JSON.parse(__fetch(method, String(url), body));
      } catch (error) {
        reject(error);
        return;
      }
      if (!envelope.ok) {
        reject(new Error(envelope.error));
        return;
      }
      const text = envelope.text;
      resolve({
        ok: true,
        status: 200,
        text: function () { return Promise.resolve(text); },
        json: function () { return Promise.resolve(JSON.parse(text)); },
      });
    });
  };

  // The host calls this after the script: a browser fires these before anything
  // the page waited for.
  // QuickJS has no rejection tracker through this binding: wrap then() so a broken
  // extension shows up as a log line instead of disappearing.
  const originalThen = Promise.prototype.then;
  Promise.prototype.then = function (onFulfilled, onRejected) {
    return originalThen.call(this, onFulfilled, function (error) {
      __log('unhandled rejection: ' + (error && error.stack ? error.stack : error));
      if (typeof onRejected === 'function') { return onRejected(error); }
      throw error;
    });
  };

  globalThis.__boot = function () {
    document.dispatchEvent('DOMContentLoaded');
    if (typeof globalThis.onload === 'function') { globalThis.onload(); }
    document.dispatchEvent('load');
  };

  globalThis.console = {
    log: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
    warn: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
    error: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
  };
})();
