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
      addEventListener(type, handler) { __listen(id, type, handler); },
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
    addEventListener: function (type, handler) { __listen(-1, type, handler); },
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

  globalThis.console = {
    log: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
    warn: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
    error: function () { __log(Array.prototype.slice.call(arguments).join(" ")); },
  };
})();
