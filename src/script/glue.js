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
      cloneNode() {
        const holder = document.createElement('div');
        holder.innerHTML = __outerHTML(id);
        return holder.firstElementChild;
      },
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
      style: {
        setProperty: function (name, value) { __setStyle(id, name, String(value)); },
        removeProperty: function (name) { __setStyle(id, name, ""); },
      },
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
